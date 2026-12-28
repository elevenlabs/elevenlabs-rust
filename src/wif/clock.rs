//! Seconds on the WIF clock, or the test clock file when ELEVENLABS_TEST_CLOCK_PATH is set.
//!
//! Time since a baseline is the larger of the monotonic and wall-clock times since it: the
//! monotonic clock stops while the host is suspended, and the wall clock can be set back, so
//! either alone could make a token look younger. Measuring from a baseline, not from the last
//! reading, keeps the wall clock's rounding from adding up on frequent reads.

use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use super::error::WorkloadIdentityError;

pub(crate) const TEST_CLOCK_ENV: &str = "ELEVENLABS_TEST_CLOCK_PATH";
/// The clocks may disagree by this much before the baseline moves: a suspend, or the wall clock was set.
pub(crate) const RESYNC_SECONDS: f64 = 1.0;

static STATE: Mutex<Option<State>> = Mutex::new(None);

#[derive(Clone, Copy)]
struct State {
    base_monotonic: f64,
    base_wall: f64,
    base_value: f64,
    last_value: f64,
}

/// The clocks the WIF clock reads; tests replace them.
pub(crate) struct Sources {
    pub monotonic: fn() -> f64,
    pub wall: fn() -> f64,
}

static SOURCES: Mutex<Sources> = Mutex::new(Sources {
    monotonic: real_monotonic,
    wall: real_wall,
});

fn real_monotonic() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn real_wall() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub(crate) fn test_clock_active() -> bool {
    super::env::var(TEST_CLOCK_ENV).is_some()
}

pub(crate) fn now() -> Result<f64, WorkloadIdentityError> {
    let Some(path) = super::env::var(TEST_CLOCK_ENV) else {
        return Ok(suspend_aware_now());
    };
    let text = std::fs::read_to_string(&path).map_err(|e| {
        WorkloadIdentityError::config_invalid(format!("test clock {path} is unreadable ({e})"))
    })?;
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| {
            WorkloadIdentityError::config_invalid(format!("test clock {path} is not a number"))
        })
}

pub(crate) fn suspend_aware_now() -> f64 {
    // Sampled under the state lock: an older sample applied after a newer one would move the
    // baseline back and count a suspend twice.
    let mut guard = STATE.lock().unwrap_or_else(|p| p.into_inner());
    let (monotonic, wall) = {
        let sources = SOURCES.lock().unwrap_or_else(|p| p.into_inner());
        ((sources.monotonic)(), (sources.wall)())
    };
    let Some(st) = guard.as_mut() else {
        *guard = Some(State {
            base_monotonic: monotonic,
            base_wall: wall,
            base_value: monotonic,
            last_value: monotonic,
        });
        return monotonic;
    };
    let since_monotonic = monotonic - st.base_monotonic;
    let since_wall = wall - st.base_wall;
    let value = (st.base_value + since_monotonic.max(since_wall).max(0.0)).max(st.last_value);
    if (since_wall - since_monotonic).abs() > RESYNC_SECONDS {
        st.base_monotonic = monotonic;
        st.base_wall = wall;
        st.base_value = value;
    }
    st.last_value = value;
    value
}

/// Swaps the clock sources and forgets the last reading; tests only.
#[cfg(test)]
pub(crate) fn set_sources(monotonic: fn() -> f64, wall: fn() -> f64) {
    *SOURCES.lock().unwrap_or_else(|p| p.into_inner()) = Sources { monotonic, wall };
    *STATE.lock().unwrap_or_else(|p| p.into_inner()) = None;
}

/// Whether a reading is in progress; tests only.
#[cfg(test)]
pub(crate) fn state_locked() -> bool {
    STATE.try_lock().is_err()
}

#[cfg(test)]
pub(crate) fn reset_sources() {
    set_sources(real_monotonic, real_wall);
}
