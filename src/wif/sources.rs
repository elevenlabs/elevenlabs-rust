//! Token sources: each fetch returns one fresh source ID token (a compact JWS).

use std::fmt;
use std::future::Future;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use reqwest::Url;

use super::error::{describe_http_error, WorkloadIdentityError};
use super::urls::is_https_or_loopback;

pub(crate) const MAX_SOURCE_TOKEN_BYTES: usize = 16 * 1024;
pub(crate) const MAX_SOURCE_ANSWER_BYTES: usize = 64 * 1024;
const SOURCE_REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

type BoxError = Box<dyn std::error::Error + Send + Sync>;
type CallbackFuture = Pin<Box<dyn Future<Output = Result<String, BoxError>> + Send>>;
type Callback = Arc<dyn Fn() -> CallbackFuture + Send + Sync>;

/// Where the workload's own ID token comes from; the SDK exchanges it for an ElevenLabs access token.
///
/// A built-in identity source (GitHub Actions, GCP, Azure, AWS) created without an audience uses
/// the credentials' pool.
#[derive(Clone)]
pub struct TokenSource(pub(crate) Kind);

#[derive(Clone)]
pub(crate) enum Kind {
    File {
        path: PathBuf,
        json_field: Option<String>,
    },
    Env {
        name: String,
    },
    GitHubActions {
        audience: Option<String>,
    },
    Gcp {
        audience: Option<String>,
    },
    Azure {
        audience: Option<String>,
        client_id: Option<String>,
    },
    Aws {
        audience: Option<String>,
    },
    Callback(Callback),
}

impl TokenSource {
    /// How long a callback source may take before the attempt counts as failed.
    pub const CALLBACK_TIMEOUT: Duration = Duration::from_secs(10);

    /// Reads the token from a file on every exchange, such as a projected Kubernetes service account token.
    pub fn file(path: impl Into<PathBuf>) -> Self {
        Self(Kind::File {
            path: path.into(),
            json_field: None,
        })
    }

    /// Reads the token from the string field `json_field` of a JSON file, on every exchange.
    pub fn json_file(path: impl Into<PathBuf>, json_field: impl Into<String>) -> Self {
        Self(Kind::File {
            path: path.into(),
            json_field: Some(json_field.into()),
        })
    }

    /// Reads the token from an environment variable on every exchange.
    pub fn env(name: impl Into<String>) -> Self {
        Self(Kind::Env { name: name.into() })
    }

    /// A GitHub Actions OIDC token; the job needs the `id-token: write` permission.
    pub fn github_actions() -> Self {
        Self(Kind::GitHubActions { audience: None })
    }

    /// An ID token for the attached service account, from the GCE metadata server.
    pub fn gcp() -> Self {
        Self(Kind::Gcp { audience: None })
    }

    /// A managed identity token from Azure VM IMDS (VMs and scale sets).
    pub fn azure() -> Self {
        Self(Kind::Azure {
            audience: None,
            client_id: None,
        })
    }

    /// A web identity token from STS GetWebIdentityToken, signed with the workload's AWS
    /// credentials (env keys, ECS or EKS Pod Identity container credentials, or EC2 instance metadata).
    pub fn aws() -> Self {
        Self(Kind::Aws { audience: None })
    }

    /// Calls `fetch` for each token, for platforms the built-in sources do not cover. It gets
    /// [`TokenSource::CALLBACK_TIMEOUT`] per call.
    pub fn callback<F, Fut>(fetch: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, BoxError>> + Send + 'static,
    {
        Self(Kind::Callback(Arc::new(move || Box::pin(fetch()))))
    }

    /// The audience of a built-in identity source; other sources ignore it.
    pub fn audience(mut self, audience: impl Into<String>) -> Self {
        let value = Some(audience.into()).filter(|a| !a.is_empty());
        match &mut self.0 {
            Kind::GitHubActions { audience }
            | Kind::Gcp { audience }
            | Kind::Azure { audience, .. }
            | Kind::Aws { audience } => *audience = value,
            _ => {}
        }
        self
    }

    /// Selects a user-assigned Azure managed identity; other sources ignore it.
    pub fn client_id(mut self, id: impl Into<String>) -> Self {
        if let Kind::Azure { client_id, .. } = &mut self.0 {
            *client_id = Some(id.into()).filter(|c| !c.is_empty());
        }
        self
    }

    /// A copy whose built-in audience defaults to `pool`.
    pub(crate) fn with_default_audience(mut self, pool: &str) -> Self {
        match &mut self.0 {
            Kind::GitHubActions { audience }
            | Kind::Gcp { audience }
            | Kind::Azure { audience, .. }
            | Kind::Aws { audience }
                if audience.is_none() =>
            {
                *audience = Some(pool.to_string());
            }
            _ => {}
        }
        self
    }

    pub(crate) fn describe(&self) -> String {
        match &self.0 {
            Kind::File { path, .. } => format!("file source {}", path.display()),
            Kind::Env { name } => format!("env source {name}"),
            Kind::GitHubActions { .. } => "github_actions source".into(),
            Kind::Gcp { .. } => "gcp source".into(),
            Kind::Azure { .. } => "azure source".into(),
            Kind::Aws { .. } => "aws source".into(),
            Kind::Callback(_) => "callback source".into(),
        }
    }

    /// One checked source token.
    pub(crate) async fn fetch(
        &self,
        http: &SourceHttp,
        callback_timeout: Duration,
    ) -> Result<String, WorkloadIdentityError> {
        let where_ = self.describe();
        let raw = match &self.0 {
            Kind::File { path, json_field } => read_file(&where_, path, json_field.as_deref())?,
            Kind::Env { name } => super::env::var(name).ok_or_else(|| {
                WorkloadIdentityError::source_misconfigured(format!("{name} is unset or empty"))
            })?,
            Kind::GitHubActions { audience } => github(http, &where_, aud(audience)).await?,
            Kind::Gcp { audience } => gcp(http, &where_, aud(audience)).await?,
            Kind::Azure {
                audience,
                client_id,
            } => azure(http, &where_, aud(audience), client_id.as_deref()).await?,
            Kind::Aws { audience } => super::aws::fetch(http, aud(audience)).await?,
            Kind::Callback(fetch) => {
                let secs = callback_timeout.as_secs_f64();
                match tokio::time::timeout(callback_timeout, fetch()).await {
                    Err(_) => {
                        return Err(WorkloadIdentityError::source_unavailable(format!(
                            "{where_} did not answer within {secs} s"
                        )))
                    }
                    Ok(Err(e)) => {
                        return Err(match e.downcast::<WorkloadIdentityError>() {
                            Ok(wif) => *wif,
                            Err(_) => WorkloadIdentityError::source_unavailable(format!(
                                "{where_} returned an error"
                            )),
                        })
                    }
                    Ok(Ok(token)) => token,
                }
            }
        };
        check_jws(&where_, &raw)
    }
}

fn aud(audience: &Option<String>) -> &str {
    audience.as_deref().unwrap_or_default()
}

impl fmt::Debug for TokenSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TokenSource({})", self.describe())
    }
}

/// The clients a source uses: `internet` for GitHub and STS, `metadata` (never proxied) for
/// metadata and container credential endpoints. Neither follows redirects.
pub(crate) struct SourceHttp {
    pub internet: reqwest::Client,
    pub metadata: reqwest::Client,
}

impl SourceHttp {
    pub(crate) fn new() -> Result<Self, WorkloadIdentityError> {
        let builder = || {
            reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(SOURCE_REQUEST_TIMEOUT)
                .user_agent(crate::core::HttpClient::DEFAULT_USER_AGENT)
        };
        let build = |b: reqwest::ClientBuilder| {
            b.build().map_err(|e| {
                WorkloadIdentityError::source_unavailable(format!(
                    "cannot build HTTP client: {}",
                    describe_http_error(&e)
                ))
            })
        };
        Ok(Self {
            internet: build(builder())?,
            metadata: build(builder().no_proxy())?,
        })
    }
}

fn io_reason(e: &std::io::Error) -> &'static str {
    match e.kind() {
        std::io::ErrorKind::NotFound => "no such file or directory",
        std::io::ErrorKind::PermissionDenied => "permission denied",
        _ => "unreadable",
    }
}

/// At most `limit + 1` bytes of a file, so the caller can tell it went over.
pub(crate) fn read_at_most(path: &Path, limit: usize) -> std::io::Result<Vec<u8>> {
    let mut data = Vec::new();
    std::fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut data)?;
    Ok(data)
}

fn read_file(
    where_: &str,
    path: &Path,
    json_field: Option<&str>,
) -> Result<String, WorkloadIdentityError> {
    let fail =
        |cause: String| WorkloadIdentityError::source_unavailable(format!("{where_}{cause}"));
    let meta = std::fs::metadata(path).map_err(|e| fail(format!(": {}", io_reason(&e))))?;
    if !meta.is_file() {
        return Err(fail(" is not a regular file".into()));
    }
    let data = read_at_most(path, MAX_SOURCE_TOKEN_BYTES)
        .map_err(|e| fail(format!(": {}", io_reason(&e))))?;
    if data.len() > MAX_SOURCE_TOKEN_BYTES {
        return Err(fail(" is over 16 KB".into()));
    }
    match json_field {
        None => Ok(String::from_utf8_lossy(&data).into_owned()),
        Some(field) => {
            json_string(&data, field).ok_or_else(|| fail(format!(" has no string field {field}")))
        }
    }
}

async fn github(
    http: &SourceHttp,
    where_: &str,
    audience: &str,
) -> Result<String, WorkloadIdentityError> {
    const URL_ENV: &str = "ACTIONS_ID_TOKEN_REQUEST_URL";
    const TOKEN_ENV: &str = "ACTIONS_ID_TOKEN_REQUEST_TOKEN";
    let (url, token) = match (super::env::var(URL_ENV), super::env::var(TOKEN_ENV)) {
        (Some(u), Some(t)) => (u, t),
        (u, _) => {
            let missing = match (u.is_none(), super::env::var(TOKEN_ENV).is_none()) {
                (true, true) => format!("{URL_ENV} and {TOKEN_ENV}"),
                (true, false) => URL_ENV.to_string(),
                _ => TOKEN_ENV.to_string(),
            };
            return Err(WorkloadIdentityError::source_misconfigured(format!(
                "{missing} not set"
            )));
        }
    };
    // The request token is a bearer credential: never sent over plain http off loopback.
    let mut url = Url::parse(&url)
        .ok()
        .filter(|u| u.host_str().is_some() && is_https_or_loopback(u))
        .ok_or_else(|| {
            WorkloadIdentityError::source_misconfigured(format!(
                "{URL_ENV} must be https (plain http only on loopback)"
            ))
        })?;
    let pairs: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(k, _)| k != "audience")
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    url.query_pairs_mut()
        .clear()
        .extend_pairs(pairs)
        .append_pair("audience", audience);
    let body = send(http.internet.get(url).bearer_auth(token), where_, where_).await?;
    json_string(&body, "value").ok_or_else(|| {
        WorkloadIdentityError::source_unavailable(format!("{where_} response has no value"))
    })
}

fn is_host_and_port(value: &str) -> bool {
    let (host, port) = if let Some(rest) = value.strip_prefix('[') {
        match rest.split_once(']') {
            Some((inner, tail)) => {
                if inner.is_empty()
                    || !inner
                        .bytes()
                        .all(|c| c.is_ascii_hexdigit() || c == b':' || c == b'.')
                {
                    return false;
                }
                (None, tail)
            }
            None => return false,
        }
    } else {
        let (h, tail) = match value.find(':') {
            Some(i) => (&value[..i], &value[i..]),
            None => (value, ""),
        };
        (Some(h), tail)
    };
    if let Some(h) = host {
        if h.is_empty()
            || !h
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-')
        {
            return false;
        }
    }
    match port {
        "" => true,
        p => p.strip_prefix(':').is_some_and(|digits| {
            (1..=5).contains(&digits.len()) && digits.bytes().all(|c| c.is_ascii_digit())
        }),
    }
}

async fn gcp(
    http: &SourceHttp,
    where_: &str,
    audience: &str,
) -> Result<String, WorkloadIdentityError> {
    const HOST_ENV: &str = "GCE_METADATA_HOST";
    let host = super::env::var_or(HOST_ENV, "metadata.google.internal");
    // A value with a path, user info or other URL parts would move the request elsewhere.
    let mut url = Some(&host)
        .filter(|h| is_host_and_port(h))
        .and_then(|h| Url::parse(&format!("http://{h}/")).ok())
        .ok_or_else(|| {
            WorkloadIdentityError::source_misconfigured(format!("{HOST_ENV} is not a host"))
        })?;
    url.set_path("/computeMetadata/v1/instance/service-accounts/default/identity");
    url.query_pairs_mut()
        .append_pair("audience", audience)
        .append_pair("format", "full");
    let body = send(
        http.metadata.get(url).header("Metadata-Flavor", "Google"),
        where_,
        where_,
    )
    .await?;
    Ok(String::from_utf8_lossy(&body).into_owned())
}

async fn azure(
    http: &SourceHttp,
    where_: &str,
    audience: &str,
    client_id: Option<&str>,
) -> Result<String, WorkloadIdentityError> {
    const IMDS_ENV: &str = "AZURE_POD_IDENTITY_AUTHORITY_HOST";
    const APP_IDENTITY_ENV: &str = "IDENTITY_ENDPOINT";
    let configured = super::env::var(IMDS_ENV);
    // App Service, Functions and Container Apps have no VM IMDS: without this, the fetch would time out.
    if configured.is_none() && super::env::var(APP_IDENTITY_ENV).is_some() {
        return Err(WorkloadIdentityError::source_misconfigured(format!(
            "{APP_IDENTITY_ENV} is set: App Service, Functions and Container Apps are not supported by the azure source; use a callback source"
        )));
    }
    let base = configured.unwrap_or_else(|| "http://169.254.169.254".into());
    let mut url = Url::parse(&format!(
        "{}/metadata/identity/oauth2/token",
        base.trim_end_matches('/')
    ))
    .ok()
    .filter(|u| u.host_str().is_some_and(|h| !h.is_empty()))
    .ok_or_else(|| {
        WorkloadIdentityError::source_misconfigured(format!("{IMDS_ENV} is not a URL"))
    })?;
    url.set_query(None);
    url.query_pairs_mut()
        .append_pair("api-version", "2018-02-01")
        .append_pair("resource", audience);
    if let Some(id) = client_id {
        url.query_pairs_mut().append_pair("client_id", id);
    }
    let body = send(
        http.metadata.get(url).header("Metadata", "true"),
        where_,
        where_,
    )
    .await?;
    json_string(&body, "access_token").ok_or_else(|| {
        WorkloadIdentityError::source_unavailable(format!("{where_} response has no access_token"))
    })
}

/// The string field of a JSON object, or `None`.
pub(crate) fn json_string(body: &[u8], field: &str) -> Option<String> {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()?
        .get(field)?
        .as_str()
        .map(str::to_owned)
}

/// The body of a 200, cut off at 64 KB; `what` names the endpoint in errors.
pub(crate) async fn send(
    request: reqwest::RequestBuilder,
    where_: &str,
    what: &str,
) -> Result<Vec<u8>, WorkloadIdentityError> {
    let failed = |e: reqwest::Error| {
        WorkloadIdentityError::source_unavailable(format!("{where_}: {}", describe_http_error(&e)))
    };
    let mut response = request.send().await.map_err(failed)?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(WorkloadIdentityError::source_unavailable(format!(
            "{what} answered HTTP {status}"
        )));
    }
    let mut body = Vec::new();
    while body.len() < MAX_SOURCE_ANSWER_BYTES {
        match response.chunk().await.map_err(failed)? {
            Some(chunk) => body.extend_from_slice(&chunk),
            None => break,
        }
    }
    body.truncate(MAX_SOURCE_ANSWER_BYTES);
    Ok(body)
}

/// Trims and checks the value is one compact JWS under 16 KB, without quoting it on failure.
pub(crate) fn check_jws(where_: &str, value: &str) -> Result<String, WorkloadIdentityError> {
    let token = value.trim();
    if token.len() > MAX_SOURCE_TOKEN_BYTES {
        return Err(WorkloadIdentityError::source_unavailable(format!(
            "{where_} returned a token over 16 KB"
        )));
    }
    let parts: Vec<&str> = token.split('.').collect();
    let base64url = |p: &&str| {
        !p.is_empty()
            && p.bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
            && base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(p)
                .is_ok()
    };
    if parts.len() != 3 || !parts.iter().all(base64url) {
        return Err(WorkloadIdentityError::source_unavailable(format!(
            "{where_} did not return a single JWS"
        )));
    }
    Ok(token.to_string())
}
