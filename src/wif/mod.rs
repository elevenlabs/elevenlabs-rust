//! Workload identity federation: the client exchanges the workload's own ID token for a
//! short-lived ElevenLabs access token and sends that instead of an API key.
//!
//! Pass [`WorkloadIdentityCredentials`] to [`crate::ApiClientBuilder::workload_identity`], or set
//! `ELEVENLABS_WIF_CONFIG` to a WIF config file and leave the API key unset.

mod aws;
mod clock;
mod credentials;
mod env;
mod error;
mod exchange;
mod sources;
mod token;
mod urls;

#[cfg(test)]
mod conformance_tests;
#[cfg(test)]
mod tests;

pub use credentials::{WorkloadIdentityCredentials, WorkloadIdentityCredentialsBuilder};
pub use error::{Category, WorkloadIdentityError};
pub use sources::TokenSource;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock, Weak};

use reqwest::Url;

use crate::config::ClientConfig;
pub(crate) use token::TokenManager;

const API_KEY_ENV: &str = "ELEVENLABS_API_KEY";
const INVALID_WIF_TOKEN: &str = "invalid_wif_token";
const MAX_UNAUTHORIZED_PEEK: usize = 64 * 1024;
#[cfg(feature = "websocket")]
const MAX_WATCHED_MESSAGE: usize = 4 * 1024;

/// Carries a client's WIF state through `ClientConfig::custom_headers` to the transports that
/// copy the config; it is removed before anything is sent.
pub(crate) const MARKER_HEADER: &str = "x-elevenlabs-wif-ref";

static REGISTRY: Mutex<Option<HashMap<String, Weak<WifAuth>>>> = Mutex::new(None);

/// A base URL whose origin gets the token, and that base URL's own token cache.
struct Binding {
    base_url: Url,
    manager: Arc<TokenManager>,
}

/// One client's WIF state: every base URL it was bound to, the current one first.
pub(crate) struct WifAuth {
    id: String,
    credentials: WorkloadIdentityCredentials,
    /// The caller's own HTTP client, if any; the exchange goes through it.
    transport: Option<reqwest::Client>,
    bindings: RwLock<Vec<Arc<Binding>>>,
}

impl WifAuth {
    fn bind(
        credentials: WorkloadIdentityCredentials,
        transport: Option<reqwest::Client>,
        base_url: &str,
    ) -> Result<Arc<Self>, WorkloadIdentityError> {
        let base = urls::require_https_or_loopback(base_url, "the client base URL")?;
        log::debug!(
            "ElevenLabs credentials: {} (pool {})",
            credentials.origin(),
            credentials.pool()
        );
        let id = format!("{:032x}", rand::random::<u128>());
        let auth = Arc::new(Self {
            id: id.clone(),
            bindings: RwLock::new(Vec::new()),
            credentials,
            transport,
        });
        auth.push(base);
        REGISTRY
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get_or_insert_with(HashMap::new)
            .insert(id, Arc::downgrade(&auth));
        Ok(auth)
    }

    fn push(&self, base_url: Url) {
        let mut bindings = self.bindings.write().unwrap_or_else(|p| p.into_inner());
        let known = bindings.iter().position(|b| b.base_url == base_url);
        let binding = match known {
            Some(i) => bindings.remove(i),
            None => Arc::new(Binding {
                manager: Arc::new(TokenManager::new(exchange::Exchanger::new(
                    &base_url,
                    &self.credentials,
                    self.transport.clone(),
                ))),
                base_url,
            }),
        };
        bindings.insert(0, binding);
    }

    /// Moves WIF to a new base URL: its exchange goes to that host, with its own token cache, so a
    /// token from one host never goes to another. Fails, changing nothing, unless the URL is https
    /// (plain http only on loopback).
    pub(crate) fn rebind(&self, base_url: &str) -> Result<(), WorkloadIdentityError> {
        let base = urls::require_https_or_loopback(base_url, "the client base URL")?;
        self.push(base);
        Ok(())
    }

    /// The token cache for requests to `url`'s origin; the current base URL wins when several match.
    pub(crate) fn manager_for(&self, url: &Url) -> Option<Arc<TokenManager>> {
        let origin = urls::origin(url)?;
        self.bindings
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .find(|b| urls::origin(&b.base_url).as_ref() == Some(&origin))
            .map(|b| Arc::clone(&b.manager))
    }

    /// Like [`Self::manager_for`], for a transport whose base URL is `base_url`: a request to that
    /// base URL's origin binds it first if nothing did yet, since a transport's or config's own
    /// `set_base_url` can't. Fails if that base URL isn't https (plain http only on loopback).
    pub(crate) fn manager_for_base(
        &self,
        base_url: &str,
        url: &Url,
    ) -> Result<Option<Arc<TokenManager>>, WorkloadIdentityError> {
        if let Some(manager) = self.manager_for(url) {
            return Ok(Some(manager));
        }
        let same_origin = Url::parse(base_url).ok().is_some_and(|base| {
            urls::origin(&base).is_some() && urls::origin(&base) == urls::origin(url)
        });
        if !same_origin {
            return Ok(None);
        }
        self.rebind(base_url)?;
        Ok(self.manager_for(url))
    }
}

impl Drop for WifAuth {
    fn drop(&mut self) {
        if let Some(map) = REGISTRY.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
            map.remove(&self.id);
        }
    }
}

/// The client's WIF state named by a marker header, if the headers carry one. A marker whose
/// client is gone is an error, so nothing is sent without its credentials.
pub(crate) fn lookup<'a>(
    mut headers: impl Iterator<Item = (&'a String, &'a String)>,
) -> Result<Option<Arc<WifAuth>>, WorkloadIdentityError> {
    let Some((_, id)) = headers.find(|(k, _)| k.eq_ignore_ascii_case(MARKER_HEADER)) else {
        return Ok(None);
    };
    REGISTRY
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .as_ref()
        .and_then(|map| map.get(id))
        .and_then(Weak::upgrade)
        .map(Some)
        .ok_or_else(|| {
            WorkloadIdentityError::config_invalid("the client's workload identity state is gone")
        })
}

/// Applies the credential precedence to a new client's config: an API key or WIF credentials
/// passed in code, then ELEVENLABS_API_KEY, then the file ELEVENLABS_WIF_CONFIG names. Under WIF
/// the config carries the marker and no API key; the returned state must outlive building the client.
pub(crate) fn resolve(
    mut config: ClientConfig,
    api_key_passed: bool,
    credentials: Option<WorkloadIdentityCredentials>,
) -> Result<(ClientConfig, Option<Arc<WifAuth>>), WorkloadIdentityError> {
    if config
        .custom_headers
        .keys()
        .any(|k| k.eq_ignore_ascii_case(MARKER_HEADER))
    {
        if credentials.is_some() {
            return Err(WorkloadIdentityError::config_invalid(
                "the config already carries workload identity credentials",
            ));
        }
        return Ok((config, None));
    }
    let credentials = match credentials {
        Some(_) if api_key_passed => {
            return Err(WorkloadIdentityError::config_invalid(
                "pass either an API key or workload identity credentials, not both",
            ));
        }
        Some(c) => Some(c),
        None if api_key_passed => {
            log::debug!("ElevenLabs credentials: argument");
            None
        }
        None => match env::var(API_KEY_ENV) {
            Some(key) => {
                log::debug!("ElevenLabs credentials: env {API_KEY_ENV}");
                if env::var(credentials::CONFIG_ENV).is_some() {
                    log::warn!(
                        "{API_KEY_ENV} is set, so {} is ignored",
                        credentials::CONFIG_ENV
                    );
                }
                config.api_key = Some(key);
                None
            }
            None => WorkloadIdentityCredentials::from_env()?,
        },
    };
    let Some(credentials) = credentials else {
        return Ok((config, None));
    };
    let auth = WifAuth::bind(credentials, config.reqwest_client.clone(), &config.base_url)?;
    config.api_key = None;
    config
        .custom_headers
        .retain(|k, _| !k.eq_ignore_ascii_case("xi-api-key"));
    config
        .custom_headers
        .insert(MARKER_HEADER.to_string(), auth.id.clone());
    Ok((config, Some(auth)))
}

/// A token as a header value, marked sensitive so it stays out of debug output.
fn bearer(token: &str) -> Result<reqwest::header::HeaderValue, WorkloadIdentityError> {
    let mut value = reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
        .map_err(|_| WorkloadIdentityError::exchange_unavailable("malformed 200 response"))?;
    value.set_sensitive(true);
    Ok(value)
}

/// Why an attempt failed: the transport, which the caller may retry, or WIF, which it must not.
pub(crate) enum SendError {
    Network(reqwest::Error),
    Wif(WorkloadIdentityError),
}

impl From<reqwest::Error> for SendError {
    fn from(e: reqwest::Error) -> Self {
        SendError::Network(e)
    }
}

impl From<SendError> for crate::ApiError {
    fn from(e: SendError) -> Self {
        match e {
            SendError::Network(e) => crate::ApiError::Network(e),
            SendError::Wif(e) => e.into(),
        }
    }
}

impl From<WorkloadIdentityError> for SendError {
    fn from(e: WorkloadIdentityError) -> Self {
        SendError::Wif(e)
    }
}

fn with_token(
    mut request: reqwest::Request,
    token: &str,
) -> Result<reqwest::Request, WorkloadIdentityError> {
    let headers = request.headers_mut();
    headers.remove("xi-api-key");
    headers.insert(reqwest::header::AUTHORIZATION, bearer(token)?);
    Ok(request)
}

/// Sends one attempt with the token, never xi-api-key, and retries once with a fresh token on a
/// 401 invalid_wif_token. reqwest drops Authorization on a redirect to another host.
pub(crate) async fn send(
    client: &reqwest::Client,
    request: reqwest::Request,
    manager: &Arc<TokenManager>,
) -> Result<reqwest::Response, SendError> {
    // Checked on every request, not only the base URL: the token must never go out in cleartext.
    if !urls::is_https_or_loopback(request.url()) {
        return Err(WorkloadIdentityError::config_invalid(
            "the request URL must be https (plain http only on loopback)",
        )
        .into());
    }
    let replay = request.try_clone();
    let token = manager.get().await?;
    let response = client.execute(with_token(request, &token)?).await?;
    let (rejected, response) = peek_invalid_wif_token(response).await?;
    if !rejected {
        return Ok(response);
    }
    manager.invalidate(&token);
    let Some(replay) = replay else {
        return Err(WorkloadIdentityError::token_rejected(
            "the token expired and the request body cannot be replayed",
        )
        .into());
    };
    let token = manager.get().await?;
    let response = client.execute(with_token(replay, &token)?).await?;
    let (rejected, response) = peek_invalid_wif_token(response).await?;
    if rejected {
        manager.invalidate(&token); // so the next request exchanges again instead of sending it
        return Err(WorkloadIdentityError::token_rejected("the API rejected a fresh token").into());
    }
    Ok(response)
}

/// Reads a bounded prefix of a 401's body only, and hands back a response that still has all of it.
async fn peek_invalid_wif_token(
    mut response: reqwest::Response,
) -> Result<(bool, reqwest::Response), reqwest::Error> {
    if response.status().as_u16() != 401 {
        return Ok((false, response));
    }
    let status = response.status();
    let version = response.version();
    let headers = std::mem::take(response.headers_mut());
    let mut prefix = Vec::new();
    let mut complete = false;
    while prefix.len() < MAX_UNAUTHORIZED_PEEK {
        match response.chunk().await? {
            Some(chunk) => prefix.extend_from_slice(&chunk),
            None => {
                complete = true;
                break;
            }
        }
    }
    let rejected = serde_json::from_slice::<serde_json::Value>(&prefix)
        .ok()
        .and_then(|v| Some(v.get("detail")?.get("status")?.as_str()? == INVALID_WIF_TOKEN))
        .unwrap_or(false);
    let body = if complete {
        reqwest::Body::from(prefix)
    } else {
        use futures::StreamExt;
        let head = futures::stream::once(async move { Ok(bytes::Bytes::from(prefix)) });
        reqwest::Body::wrap_stream(head.chain(response.bytes_stream()))
    };
    let mut rebuilt = http::Response::new(body);
    *rebuilt.status_mut() = status;
    *rebuilt.version_mut() = version;
    *rebuilt.headers_mut() = headers;
    Ok((rejected, reqwest::Response::from(rebuilt)))
}

#[cfg(feature = "websocket")]
/// The token a WebSocket handshake carried, so an auth_error answer can drop it.
pub(crate) struct Handshake {
    manager: Arc<TokenManager>,
    token: String,
}

#[cfg(feature = "websocket")]
impl Handshake {
    /// Drops the token when `text` is an auth_error message; true when it did.
    pub(crate) fn watch(&self, text: &str) -> bool {
        if text.len() > MAX_WATCHED_MESSAGE || !text.contains("auth_error") {
            return false;
        }
        let auth_error = serde_json::from_str::<serde_json::Value>(text)
            .ok()
            .and_then(|v| Some(v.get("message_type")?.as_str()? == "auth_error"))
            .unwrap_or(false);
        if auth_error {
            self.manager.invalidate(&self.token);
        }
        auth_error
    }
}

#[cfg(feature = "websocket")]
/// Adds the token to a WebSocket handshake for a bound origin; other origins pass unchanged.
pub(crate) async fn authorize_handshake(
    auth: &WifAuth,
    url: &str,
    headers: &mut HashMap<String, String>,
) -> Result<Option<Handshake>, WorkloadIdentityError> {
    let parsed = Url::parse(url).map_err(|_| {
        WorkloadIdentityError::config_invalid(
            "the request URL must be https (plain http only on loopback)",
        )
    })?;
    // The URL comes from the client's config, so an origin nobody bound means the config's base URL
    // was moved past ApiClient::set_base_url; connecting without a credential would only fail later.
    let Some(manager) = auth.manager_for(&parsed) else {
        return Err(WorkloadIdentityError::config_invalid(
            "the WebSocket URL is not on a base URL the client was bound to; change it with ApiClient::set_base_url",
        ));
    };
    if !urls::is_https_or_loopback(&parsed) {
        return Err(WorkloadIdentityError::config_invalid(
            "the request URL must be https (plain http only on loopback)",
        ));
    }
    let token = manager.get().await?;
    headers.retain(|k, _| {
        !k.eq_ignore_ascii_case("xi-api-key") && !k.eq_ignore_ascii_case("authorization")
    });
    headers.insert("Authorization".into(), format!("Bearer {token}"));
    Ok(Some(Handshake { manager, token }))
}
