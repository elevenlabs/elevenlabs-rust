//! The RFC 8693 exchange at POST /v1/oidc/token, with the spec's retries.

use std::time::Duration;

use base64::Engine;
use reqwest::Url;

use super::credentials::WorkloadIdentityCredentials;
use super::error::{describe_http_error, WorkloadIdentityError};
use super::sources::{SourceHttp, TokenSource};

const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:token-exchange";
const SUBJECT_TOKEN_TYPE: &str = "urn:ietf:params:oauth:token-type:jwt";
const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_EXCHANGE_BODY: usize = 1 << 20;
const TRANSIENT_WAITS: [f64; 2] = [0.5, 1.0];
const RATE_LIMIT_WAITS: [f64; 3] = [1.0, 2.0, 4.0];
const MAX_RETRY_AFTER_SECONDS: f64 = 10.0;
const JITTER: f64 = 0.2;

pub(crate) struct ExchangeResult {
    pub access_token: String,
    pub expires_in: f64,
    pub scope: String,
    /// The WIF clock when the successful request was sent; expiry counts from here.
    pub sent_at: f64,
}

pub(crate) struct Exchanger {
    url: Url,
    pool: String,
    resource: String,
    scope: Option<String>,
    source: TokenSource,
    /// The caller's own client, if it passed one: it carries their proxy and TLS settings.
    transport: Option<reqwest::Client>,
    /// How long a callback source may take; tests shorten it.
    pub(crate) callback_timeout: Duration,
    /// Scales every backoff wait; tests set it to zero.
    pub(crate) wait_scale: f64,
}

enum Failure {
    /// Retried twice: network errors, timeouts, 5xx and source failures that a retry might fix.
    Transient(WorkloadIdentityError),
    RateLimited(Option<f64>),
    Final(WorkloadIdentityError),
}

impl Exchanger {
    pub(crate) fn new(
        base_url: &Url,
        credentials: &WorkloadIdentityCredentials,
        transport: Option<reqwest::Client>,
    ) -> Self {
        let mut url = base_url.clone();
        url.set_query(None);
        url.set_fragment(None);
        let path = format!("{}/v1/oidc/token", url.path().trim_end_matches('/'));
        url.set_path(&path);
        Self {
            url,
            pool: credentials.pool().to_string(),
            resource: credentials.resource().to_string(),
            scope: credentials.scope().map(str::to_owned),
            source: credentials.token_source().clone(),
            transport,
            callback_timeout: TokenSource::CALLBACK_TIMEOUT,
            wait_scale: 1.0,
        }
    }

    pub(crate) async fn exchange(&self) -> Result<ExchangeResult, WorkloadIdentityError> {
        // The caller's client, for its proxy and TLS settings; reqwest can't turn off its redirects,
        // so a followed redirect is refused after the fact. Without one, a client that never follows them.
        let client = match &self.transport {
            Some(client) => client.clone(),
            None => reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .user_agent(crate::core::HttpClient::DEFAULT_USER_AGENT)
                .build()
                .map_err(|e| {
                    WorkloadIdentityError::exchange_unavailable(format!(
                        "cannot build HTTP client: {}",
                        describe_http_error(&e)
                    ))
                })?,
        };
        let source_http = SourceHttp::new()?;
        let (mut transient, mut rate_limited) = (0, 0);
        loop {
            let wait = match self.attempt(&client, &source_http).await {
                Ok(result) => return Ok(result),
                Err(Failure::Final(e)) => return Err(e),
                Err(Failure::RateLimited(retry_after)) => {
                    let Some(base) = RATE_LIMIT_WAITS.get(rate_limited) else {
                        return Err(WorkloadIdentityError::exchange_unavailable(
                            "rate limited (HTTP 429)",
                        ));
                    };
                    rate_limited += 1;
                    retry_after.unwrap_or_else(|| jitter(*base))
                }
                Err(Failure::Transient(e)) => {
                    let Some(base) = TRANSIENT_WAITS.get(transient) else {
                        return Err(e);
                    };
                    transient += 1;
                    jitter(*base)
                }
            };
            tokio::time::sleep(Duration::from_secs_f64(wait * self.wait_scale)).await;
        }
    }

    async fn attempt(
        &self,
        client: &reqwest::Client,
        source_http: &SourceHttp,
    ) -> Result<ExchangeResult, Failure> {
        let subject_token = self
            .source
            .fetch(source_http, self.callback_timeout)
            .await
            .map_err(|e| {
                if e.is_permanent() {
                    Failure::Final(e)
                } else {
                    Failure::Transient(e)
                }
            })?;
        let mut form = vec![
            ("grant_type", GRANT_TYPE),
            ("subject_token", subject_token.as_str()),
            ("subject_token_type", SUBJECT_TOKEN_TYPE),
            ("audience", self.pool.as_str()),
            ("resource", self.resource.as_str()),
        ];
        if let Some(scope) = &self.scope {
            form.push(("scope", scope.as_str()));
        }
        let sent_at = super::clock::now().map_err(Failure::Final)?;
        let unavailable = |e: reqwest::Error| {
            Failure::Transient(WorkloadIdentityError::exchange_unavailable(
                describe_http_error(&e),
            ))
        };
        let mut response = client
            .post(self.url.clone())
            .timeout(EXCHANGE_TIMEOUT)
            .form(&form)
            .send()
            .await
            .map_err(unavailable)?;
        if response.url() != &self.url {
            return Err(Failure::Final(WorkloadIdentityError::exchange_unavailable(
                "the exchange was redirected",
            )));
        }
        let status = response.status().as_u16();
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| retry_after_seconds(v.to_str().ok()?));
        let mut body = Vec::new();
        while body.len() < MAX_EXCHANGE_BODY {
            match response.chunk().await.map_err(unavailable)? {
                Some(chunk) => body.extend_from_slice(&chunk),
                None => break,
            }
        }
        body.truncate(MAX_EXCHANGE_BODY);
        match status {
            200 => parse_success(&body, sent_at).map_err(Failure::Final),
            400 => Err(Failure::Final(rejected(&body, &subject_token))),
            429 => Err(Failure::RateLimited(retry_after)),
            s if s >= 500 => Err(Failure::Transient(
                WorkloadIdentityError::exchange_unavailable(format!("HTTP {s}")),
            )),
            s => Err(Failure::Final(WorkloadIdentityError::exchange_unavailable(
                format!("HTTP {s}"),
            ))),
        }
    }
}

fn jitter(seconds: f64) -> f64 {
    seconds * (1.0 - JITTER + 2.0 * JITTER * rand::random::<f64>())
}

pub(crate) fn retry_after_seconds(header: &str) -> Option<f64> {
    header
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| !v.is_nan())
        .map(|v| v.clamp(0.0, MAX_RETRY_AFTER_SECONDS))
}

pub(crate) fn parse_success(
    body: &[u8],
    sent_at: f64,
) -> Result<ExchangeResult, WorkloadIdentityError> {
    let malformed = || WorkloadIdentityError::exchange_unavailable("malformed 200 response");
    let v: serde_json::Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let obj = v.as_object().ok_or_else(malformed)?;
    let text = |k: &str| {
        obj.get(k)
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
    };
    let token = text("access_token").ok_or_else(malformed)?;
    let expires_in = obj
        .get("expires_in")
        .and_then(|x| x.as_f64())
        .filter(|e| *e > 0.0 && e.is_finite())
        .ok_or_else(malformed)?;
    if text("issued_token_type").is_none() || text("token_type").is_none() {
        return Err(malformed());
    }
    // Optional in RFC 8693 when it matches the request, and only logged.
    let scope = match obj.get("scope") {
        None | Some(serde_json::Value::Null) => String::new(),
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    };
    Ok(ExchangeResult {
        access_token: token.to_string(),
        expires_in,
        scope,
        sent_at,
    })
}

fn rejected(body: &[u8], subject_token: &str) -> WorkloadIdentityError {
    let v: Option<serde_json::Value> = serde_json::from_slice(body).ok();
    let field = |k: &str| {
        v.as_ref()?
            .as_object()?
            .get(k)?
            .as_str()
            .map(|s| s.replace(subject_token, "[redacted]"))
    };
    let (error, description) = (field("error"), field("error_description"));
    let shown = |s: &Option<String>| s.clone().unwrap_or_else(|| "None".into());
    let mut message = format!(
        "ElevenLabs WIF token exchange rejected ({}): {}",
        shown(&error),
        shown(&description)
    );
    if let Some(claims) = unverified_claims(subject_token) {
        let claim = |k: &str| match claims.get(k) {
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
            None => "None".into(),
        };
        message.push_str(&format!(
            " Source token: iss={} aud={} sub={}",
            claim("iss"),
            claim("aud"),
            claim("sub")
        ));
    }
    WorkloadIdentityError::exchange_rejected(message, error, description)
}

/// The source token's payload, decoded without verification, for error messages only.
fn unverified_claims(token: &str) -> Option<serde_json::Map<String, serde_json::Value>> {
    let payload = token.split('.').nth(1)?.trim_end_matches('=');
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .ok()?;
    match serde_json::from_slice(&bytes).ok()? {
        serde_json::Value::Object(map) => Some(map),
        _ => None,
    }
}
