//! One base URL's access token, held in memory and refreshed lazily. Safe for concurrent use.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use futures::future::{BoxFuture, FutureExt, Shared};

use super::clock;
use super::error::WorkloadIdentityError;
use super::exchange::Exchanger;

pub(crate) const MAX_REFRESH_MARGIN: f64 = 300.0;
pub(crate) const HARD_FLOOR: f64 = 10.0;

type Flight = Shared<BoxFuture<'static, Option<WorkloadIdentityError>>>;

#[derive(Default)]
struct State {
    token: Option<String>,
    expires_at: f64,
    lifetime: f64,
    /// The refresh every caller that needs a token waits on; resolves to its error, if any.
    flight: Option<Flight>,
}

impl State {
    fn current(&self, now: f64) -> Option<(String, f64)> {
        self.token.clone().map(|t| (t, self.expires_at - now))
    }
}

pub(crate) struct TokenManager {
    pub(crate) exchanger: Exchanger,
    state: Mutex<State>,
    test_clock_warned: AtomicBool,
}

impl TokenManager {
    pub(crate) fn new(exchanger: Exchanger) -> Self {
        Self {
            exchanger,
            state: Mutex::new(State::default()),
            test_clock_warned: AtomicBool::new(false),
        }
    }

    fn now(&self) -> Result<f64, WorkloadIdentityError> {
        if clock::test_clock_active() && !self.test_clock_warned.swap(true, Ordering::Relaxed) {
            log::warn!(
                "ElevenLabs WIF test clock active: token expiry follows {}, not real time",
                clock::TEST_CLOCK_ENV
            );
        }
        clock::now()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// A token, refreshed inside the refresh margin. The refresh runs in its own task, so a caller
    /// that is dropped never cancels the refresh the others share.
    pub(crate) async fn get(self: &Arc<Self>) -> Result<String, WorkloadIdentityError> {
        loop {
            let flight = {
                let now = self.now()?;
                let mut st = self.lock();
                let margin = MAX_REFRESH_MARGIN.min(st.lifetime / 2.0).max(HARD_FLOOR);
                if let Some((token, left)) = st.current(now) {
                    if left >= margin {
                        return Ok(token);
                    }
                }
                st.flight
                    .get_or_insert_with(|| {
                        let manager = Arc::clone(self);
                        let task = tokio::spawn(async move { manager.refresh().await });
                        async move {
                            task.await.unwrap_or_else(|_| {
                                Some(WorkloadIdentityError::exchange_unavailable(
                                    "the refresh task failed",
                                ))
                            })
                        }
                        .boxed()
                        .shared()
                    })
                    .clone()
            };
            let error = flight.await;
            let now = self.now()?;
            let current = self.lock().current(now);
            match (error, current) {
                // Any unexpired token right after a refresh, even one shorter than the margin; it is
                // gone only if another call dropped it after a 401 meanwhile, and then we go again.
                (None, Some((token, left))) if left > 0.0 => return Ok(token),
                (None, _) => continue,
                // Soft failure: the old token is still good for a while.
                (Some(_), Some((token, left))) if left > HARD_FLOOR => return Ok(token),
                (Some(e), _) => return Err(e),
            }
        }
    }

    /// Drops the cached token, but only if it is still the one that was rejected.
    pub(crate) fn invalidate(&self, rejected: &str) {
        let mut st = self.lock();
        if st.token.as_deref() == Some(rejected) {
            st.token = None;
        }
    }

    async fn refresh(&self) -> Option<WorkloadIdentityError> {
        /// Ends the shared refresh however this one ends, a panicking callback included.
        struct EndFlight<'a>(&'a TokenManager);
        impl Drop for EndFlight<'_> {
            fn drop(&mut self) {
                self.0.lock().flight = None;
            }
        }
        let _end = EndFlight(self);
        let issued = self.exchanger.exchange().await.and_then(|r| {
            // A token that lapsed while its answer was in flight would only start another exchange,
            // and the next would likely fare no better.
            if r.sent_at + r.expires_in <= self.now()? {
                return Err(WorkloadIdentityError::exchange_unavailable(
                    "the issued token expired before it could be used",
                ));
            }
            Ok(r)
        });
        let error = match issued {
            Ok(result) => {
                log::debug!(
                    "ElevenLabs WIF exchange succeeded: scope={} expires_in={}",
                    result.scope,
                    result.expires_in as u64
                );
                let mut st = self.lock();
                st.token = Some(result.access_token);
                st.expires_at = result.sent_at + result.expires_in;
                st.lifetime = result.expires_in;
                None
            }
            Err(e) => {
                if let Ok(now) = self.now() {
                    if self
                        .lock()
                        .current(now)
                        .is_some_and(|(_, left)| left > HARD_FLOOR)
                    {
                        log::warn!(
                            "ElevenLabs WIF token refresh failed ({}); using the current token",
                            e.category()
                        );
                    }
                }
                Some(e)
            }
        };
        error
    }
}
