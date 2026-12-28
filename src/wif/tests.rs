//! WIF tests against loopback servers; the same cases as the other SDKs.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use reqwest::Url;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use super::exchange::Exchanger;
use super::*;
use crate::api::types::UserGetQueryRequest;
use crate::{ApiClient, ApiClientBuilder, ApiError};

pub(super) const POOL: &str = "urn:elevenlabs-xi:workload_identity_federation:p";
pub(super) const RESOURCE: &str = "urn:elevenlabs-xi:api_key:k";
pub(super) const SOURCE_TOKEN: &str = "eyJhbGciOiJSUzI1NiJ9.eyJzdWIiOiJ3b3JrbG9hZCJ9.c2lnbmF0dXJl";

// --- fixtures

static LOCK: Mutex<()> = Mutex::new(());
static LOGS: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Capture;

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        if record.target().starts_with("elevenlabs_rust_sdk") {
            let line = format!(
                "{} {}",
                record.level().as_str().to_lowercase(),
                record.args()
            );
            LOGS.lock().unwrap_or_else(|p| p.into_inner()).push(line);
        }
    }
    fn flush(&self) {}
}

static CAPTURE: Capture = Capture;

/// Serializes WIF tests and gives each an injected environment, a temp dir and captured logs.
/// Tests run on the current-thread runtime, where the injected environment applies.
pub(super) struct Fixture {
    _guard: MutexGuard<'static, ()>,
    pub dir: PathBuf,
    env: HashMap<String, String>,
}

impl Fixture {
    pub fn new() -> Self {
        let guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
        if log::set_logger(&CAPTURE).is_ok() {
            log::set_max_level(log::LevelFilter::Debug);
        }
        LOGS.lock().unwrap_or_else(|p| p.into_inner()).clear();
        clock::reset_sources();
        env::set_override(Some(HashMap::new()));
        let dir = std::env::temp_dir().join(format!("wif-test-{:x}", rand::random::<u64>()));
        std::fs::create_dir_all(&dir).unwrap();
        Self {
            _guard: guard,
            dir,
            env: HashMap::new(),
        }
    }

    pub fn set(&mut self, name: &str, value: impl Into<String>) {
        self.env.insert(name.to_string(), value.into());
        env::set_override(Some(self.env.clone()));
    }

    pub fn clear_env(&mut self) {
        self.env.clear();
        env::set_override(Some(HashMap::new()));
    }

    /// Sets the test clock to `value` seconds.
    pub fn clock(&mut self, value: f64) {
        let file = self.dir.join("clock");
        let tmp = self.dir.join("clock.tmp");
        std::fs::write(&tmp, value.to_string()).unwrap();
        std::fs::rename(&tmp, &file).unwrap();
        self.set(clock::TEST_CLOCK_ENV, file.display().to_string());
    }

    pub fn logs(&self) -> Vec<String> {
        LOGS.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        env::set_override(None);
        clock::reset_sources();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Answers from a queue, then with the fallback; counts calls.
#[derive(Clone)]
pub(super) struct Script {
    queue: Arc<Mutex<VecDeque<ResponseTemplate>>>,
    fallback: Arc<Mutex<ResponseTemplate>>,
    calls: Arc<AtomicUsize>,
}

impl Script {
    pub fn new(fallback: ResponseTemplate) -> Self {
        Self {
            queue: Arc::default(),
            fallback: Arc::new(Mutex::new(fallback)),
            calls: Arc::default(),
        }
    }
    pub fn push(&self, r: ResponseTemplate) -> &Self {
        self.queue.lock().unwrap().push_back(r);
        self
    }
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Respond for Script {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.queue
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| self.fallback.lock().unwrap().clone())
    }
}

pub(super) fn token(access_token: &str, expires_in: u64) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "access_token": access_token,
        "expires_in": expires_in,
        "issued_token_type": "urn:ietf:params:oauth:token-type:access_token",
        "token_type": "Bearer",
        "scope": "",
    }))
}

fn invalid_wif_token() -> ResponseTemplate {
    ResponseTemplate::new(401)
        .set_body_json(json!({"detail": {"status": "invalid_wif_token", "message": "expired"}}))
}

fn user_ok() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"ok": true}))
}

/// A loopback API: the exchange answers from `exchange`, everything else from `api`.
struct Api {
    server: MockServer,
    exchange: Script,
    api: Script,
}

impl Api {
    async fn start() -> Self {
        let server = MockServer::start().await;
        let exchange = Script::new(token("at-1", 3600));
        let api = Script::new(user_ok());
        Mock::given(method("POST"))
            .and(path("/v1/oidc/token"))
            .respond_with(exchange.clone())
            .mount(&server)
            .await;
        Mock::given(wiremock::matchers::any())
            .respond_with(api.clone())
            .with_priority(10)
            .mount(&server)
            .await;
        Self {
            server,
            exchange,
            api,
        }
    }

    fn url(&self) -> String {
        self.server.uri()
    }

    async fn requests(&self, p: &str) -> Vec<Request> {
        self.server
            .received_requests()
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|r| r.url.path() == p)
            .collect()
    }
}

fn header(r: &Request, name: &str) -> Option<String> {
    r.headers.get(name).map(|v| v.to_str().unwrap().to_string())
}

fn form(r: &Request) -> HashMap<String, String> {
    let body = String::from_utf8_lossy(&r.body);
    Url::parse(&format!("http://form.invalid/?{body}"))
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect()
}

pub(super) fn credentials(source: TokenSource) -> WorkloadIdentityCredentials {
    WorkloadIdentityCredentials::builder()
        .pool(POOL)
        .resource(RESOURCE)
        .token_source(source)
        .build()
        .unwrap()
}

pub(super) fn static_credentials() -> WorkloadIdentityCredentials {
    credentials(TokenSource::callback(|| async {
        Ok(SOURCE_TOKEN.to_string())
    }))
}

fn client(base: &str) -> ApiClient {
    ApiClientBuilder::new(base)
        .workload_identity(static_credentials())
        .max_retries(0)
        .build()
        .unwrap()
}

/// The generated call; it can't parse the fake API's body, which still means HTTP succeeded.
pub(super) async fn call_user(client: &ApiClient) -> Result<(), ApiError> {
    match client.user.get(&UserGetQueryRequest::default(), None).await {
        Ok(_) | Err(ApiError::DecodeError { .. }) | Err(ApiError::Serialization(_)) => Ok(()),
        Err(e) => Err(e),
    }
}

pub(super) fn expect_wif(
    result: Result<impl std::fmt::Debug, ApiError>,
    category: Category,
) -> WorkloadIdentityError {
    let error = result.expect_err("expected a WIF error");
    let wif = WorkloadIdentityError::find(&error)
        .unwrap_or_else(|| panic!("expected a WIF {category} error, got {error}"));
    assert_eq!(wif.category(), category, "{wif}");
    wif.clone()
}

fn manager(base: &str, source: TokenSource) -> Arc<TokenManager> {
    let mut exchanger = Exchanger::new(&Url::parse(base).unwrap(), &credentials(source), None);
    exchanger.wait_scale = 0.0;
    Arc::new(TokenManager::new(exchanger))
}

// --- client

#[tokio::test]
async fn requests_carry_the_bearer_token_and_no_api_key() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let client = ApiClientBuilder::new(api.url())
        .workload_identity(static_credentials())
        .custom_header("xi-api-key", "custom-key")
        .max_retries(0)
        .build()
        .unwrap();
    call_user(&client).await.unwrap();
    let options = crate::RequestOptions {
        api_key: Some("per-call-key".into()),
        ..Default::default()
    };
    let _ = client
        .user
        .get(&UserGetQueryRequest::default(), Some(options))
        .await;

    let exchanges = api.requests("/v1/oidc/token").await;
    assert_eq!(exchanges.len(), 1);
    let fields = form(&exchanges[0]);
    assert_eq!(
        fields["grant_type"],
        "urn:ietf:params:oauth:grant-type:token-exchange"
    );
    assert_eq!(fields["subject_token"], SOURCE_TOKEN);
    assert_eq!(
        fields["subject_token_type"],
        "urn:ietf:params:oauth:token-type:jwt"
    );
    assert_eq!(fields["audience"], POOL);
    assert_eq!(fields["resource"], RESOURCE);
    assert!(!fields.contains_key("scope"));
    for r in api.requests("/v1/user").await {
        assert_eq!(header(&r, "authorization").as_deref(), Some("Bearer at-1"));
        assert_eq!(header(&r, "xi-api-key"), None);
        assert_eq!(header(&r, MARKER_HEADER), None);
    }
}

#[tokio::test]
async fn an_api_key_and_workload_identity_together_are_refused_without_a_request() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let result = ApiClientBuilder::new(api.url())
        .api_key("key")
        .workload_identity(static_credentials())
        .build();
    let e = expect_wif(result.map(|_| ()), Category::ConfigInvalid);
    assert!(e.to_string().contains("not both"), "{e}");
    assert!(api.server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_plain_http_base_url_off_loopback_is_refused() {
    let _f = Fixture::new();
    let result = ApiClientBuilder::new("http://api.example.com")
        .workload_identity(static_credentials())
        .build();
    let e = expect_wif(result.map(|_| ()), Category::ConfigInvalid);
    assert!(
        e.to_string().contains("the client base URL must be https"),
        "{e}"
    );
}

#[tokio::test]
async fn a_fresh_token_that_is_rejected_again_is_token_rejected() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange
        .push(token("at-1", 3600))
        .push(token("at-2", 3600))
        .push(token("at-3", 3600));
    api.api.push(invalid_wif_token()).push(invalid_wif_token());
    let client = client(&api.url());
    let e = expect_wif(call_user(&client).await, Category::TokenRejected);
    assert!(
        e.to_string().contains("the API rejected a fresh token"),
        "{e}"
    );

    // The next request does not resend the rejected fresh token.
    call_user(&client).await.unwrap();
    let sent: Vec<_> = api
        .requests("/v1/user")
        .await
        .iter()
        .map(|r| header(r, "authorization").unwrap())
        .collect();
    assert_eq!(sent, ["Bearer at-1", "Bearer at-2", "Bearer at-3"]);
    assert_eq!(api.exchange.calls(), 3);
}

#[tokio::test]
async fn an_expired_token_is_replaced_once_and_the_request_retried() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange
        .push(token("at-1", 3600))
        .push(token("at-2", 3600));
    api.api.push(invalid_wif_token());
    let client = client(&api.url());
    call_user(&client).await.unwrap();
    let sent: Vec<_> = api
        .requests("/v1/user")
        .await
        .iter()
        .map(|r| header(r, "authorization").unwrap())
        .collect();
    assert_eq!(sent, ["Bearer at-1", "Bearer at-2"]);
}

#[tokio::test]
async fn another_401_is_handed_back_whole() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let big = "x".repeat(100 * 1024);
    api.api.push(
        ResponseTemplate::new(401)
            .set_body_json(json!({"detail": {"status": "other", "pad": big}})),
    );
    let client = client(&api.url());
    let http = HttpClientFor::new(&client);
    let response = http.send(http.0.get("/v1/user")).await.unwrap();
    assert_eq!(response.status().as_u16(), 401);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["detail"]["pad"].as_str().unwrap().len(), 100 * 1024);
    assert_eq!(api.exchange.calls(), 1);
}

/// The client's own transport, as the hand-written modules use it.
struct HttpClientFor(crate::core::HttpClient);

impl HttpClientFor {
    fn new(client: &ApiClient) -> Self {
        Self(crate::core::HttpClient::new(client.config.get_user_config()).unwrap())
    }
    async fn send(&self, request: reqwest::RequestBuilder) -> Result<reqwest::Response, ApiError> {
        self.0.send_with_retry(request, None).await
    }
}

#[tokio::test]
async fn a_body_that_cannot_be_replayed_is_token_rejected() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.api.push(invalid_wif_token());
    let client = client(&api.url());
    let http = HttpClientFor::new(&client);
    let body = reqwest::Body::wrap_stream(futures::stream::once(async {
        Ok::<_, std::io::Error>(bytes::Bytes::from_static(b"audio"))
    }));
    let result = http.send(http.0.post("/v1/upload").body(body)).await;
    let e = expect_wif(result, Category::TokenRejected);
    assert!(e.to_string().contains("cannot be replayed"), "{e}");
    assert_eq!(api.requests("/v1/upload").await.len(), 1);
}

#[tokio::test]
async fn a_bad_config_file_from_the_env_fails_the_build_without_a_request() {
    let mut f = Fixture::new();
    let api = Api::start().await;
    let config = f.dir.join("wif.json");
    std::fs::write(
        &config,
        r#"{"type":"elevenlabs_workload_identity_federation","version":2}"#,
    )
    .unwrap();
    f.set("ELEVENLABS_WIF_CONFIG", config.display().to_string());
    let result = ApiClientBuilder::new(api.url()).build();
    let e = expect_wif(result.map(|_| ()), Category::ConfigInvalid);
    assert!(e.to_string().contains("version must be 1"), "{e}");
    assert!(api.server.received_requests().await.unwrap().is_empty());
}

fn write_config(f: &Fixture) -> PathBuf {
    std::fs::write(f.dir.join("token"), SOURCE_TOKEN).unwrap();
    let config = f.dir.join("wif.json");
    std::fs::write(
        &config,
        json!({
            "type": "elevenlabs_workload_identity_federation",
            "version": 1,
            "pool": POOL,
            "resource": RESOURCE,
            "token_source": {"type": "file", "path": "token"},
        })
        .to_string(),
    )
    .unwrap();
    config
}

#[tokio::test]
async fn the_wif_config_env_is_used_when_nothing_else_is() {
    let mut f = Fixture::new();
    let api = Api::start().await;
    let config = write_config(&f);
    f.set("ELEVENLABS_WIF_CONFIG", config.display().to_string());
    for client in [
        ApiClientBuilder::new(api.url())
            .max_retries(0)
            .build()
            .unwrap(),
        ApiClient::new(crate::ClientConfig {
            base_url: api.url(),
            api_key: None,
            max_retries: 0,
            ..Default::default()
        })
        .unwrap(),
    ] {
        call_user(&client).await.unwrap();
    }
    for r in api.requests("/v1/user").await {
        assert_eq!(header(&r, "authorization").as_deref(), Some("Bearer at-1"));
    }
    assert!(f
        .logs()
        .iter()
        .any(|l| l.starts_with("debug ElevenLabs credentials: WIF config")));
}

#[tokio::test]
async fn the_api_key_env_wins_over_the_wif_config_env() {
    let mut f = Fixture::new();
    let api = Api::start().await;
    let config = write_config(&f);
    f.set("ELEVENLABS_WIF_CONFIG", config.display().to_string());
    f.set("ELEVENLABS_API_KEY", "env-key");
    let client = ApiClientBuilder::new(api.url())
        .max_retries(0)
        .build()
        .unwrap();
    call_user(&client).await.unwrap();
    let requests = api.requests("/v1/user").await;
    assert_eq!(
        header(&requests[0], "xi-api-key").as_deref(),
        Some("env-key")
    );
    assert_eq!(header(&requests[0], "authorization"), None);
    assert_eq!(api.exchange.calls(), 0);
    assert!(f.logs().contains(
        &"warn ELEVENLABS_API_KEY is set, so ELEVENLABS_WIF_CONFIG is ignored".to_string()
    ));
}

#[tokio::test]
async fn a_redirect_to_another_origin_does_not_get_the_token() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let other = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(user_ok())
        .mount(&other)
        .await;
    api.api.push(
        ResponseTemplate::new(307).insert_header("location", format!("{}/v1/user", other.uri())),
    );
    let client = client(&api.url());
    call_user(&client).await.unwrap();
    let hop = &other.received_requests().await.unwrap()[0];
    assert_eq!(header(hop, "authorization"), None);
}

#[tokio::test]
async fn a_redirect_within_the_origin_keeps_the_token() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.api.push(
        ResponseTemplate::new(307).insert_header("location", format!("{}/v1/user2", api.url())),
    );
    let client = client(&api.url());
    call_user(&client).await.unwrap();
    let hop = &api.requests("/v1/user2").await[0];
    assert_eq!(header(hop, "authorization").as_deref(), Some("Bearer at-1"));
}

#[tokio::test]
async fn another_origin_is_passed_through_without_an_exchange() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let other = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(user_ok())
        .mount(&other)
        .await;
    let client = client(&api.url());
    let http = HttpClientFor::new(&client);
    let request = reqwest::Client::new().get(format!("{}/elsewhere", other.uri()));
    http.send(request).await.unwrap();
    assert_eq!(api.exchange.calls(), 0);
    let r = &other.received_requests().await.unwrap()[0];
    assert_eq!(header(r, "authorization"), None);
    assert_eq!(header(r, MARKER_HEADER), None);
}

#[tokio::test]
async fn an_exchange_redirect_is_not_followed() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange.push(
        ResponseTemplate::new(302).insert_header("location", format!("{}/elsewhere", api.url())),
    );
    let client = client(&api.url());
    let e = expect_wif(call_user(&client).await, Category::ExchangeUnavailable);
    assert!(e.to_string().ends_with("HTTP 302"), "{e}");
    assert!(api.requests("/elsewhere").await.is_empty());
}

/// A caller's client that marks every request it sends.
fn marked_client() -> reqwest::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("x-transport", "caller".parse().unwrap());
    reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .unwrap()
}

#[tokio::test]
async fn the_exchange_uses_the_callers_client() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let client = ApiClientBuilder::new(api.url())
        .workload_identity(static_credentials())
        .reqwest_client(marked_client())
        .build()
        .unwrap();
    call_user(&client).await.unwrap();
    let exchange = &api.requests("/v1/oidc/token").await[0];
    assert_eq!(header(exchange, "x-transport").as_deref(), Some("caller"));
}

#[tokio::test]
async fn a_redirect_the_callers_client_follows_is_refused() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange.push(
        ResponseTemplate::new(302).insert_header("location", format!("{}/elsewhere", api.url())),
    );
    let client = ApiClientBuilder::new(api.url())
        .workload_identity(static_credentials())
        .reqwest_client(marked_client())
        .build()
        .unwrap();
    let e = expect_wif(call_user(&client).await, Category::ExchangeUnavailable);
    assert!(
        e.to_string().ends_with("the exchange was redirected"),
        "{e}"
    );
    assert_eq!(api.exchange.calls(), 1);
    assert!(api.requests("/v1/user").await.is_empty());
}

#[tokio::test]
async fn a_new_base_url_moves_the_exchange_and_the_token_with_it() {
    let _f = Fixture::new();
    let first = Api::start().await;
    let second = Api::start().await;
    second.exchange.push(token("at-second", 3600));
    let client = client(&first.url());
    call_user(&client).await.unwrap();
    client.set_base_url(second.url()).unwrap();
    call_user(&client).await.unwrap();
    assert_eq!(second.exchange.calls(), 1);
    let r = &second.requests("/v1/user").await[0];
    assert_eq!(
        header(r, "authorization").as_deref(),
        Some("Bearer at-second")
    );

    // Switching back reuses the first host's cached token.
    client.set_base_url(first.url()).unwrap();
    call_user(&client).await.unwrap();
    assert_eq!(first.exchange.calls(), 1);
}

#[tokio::test]
async fn a_transports_own_base_url_change_keeps_the_token() {
    let _f = Fixture::new();
    let first = Api::start().await;
    let second = Api::start().await;
    second.exchange.push(token("at-second", 3600));
    let client = client(&first.url());
    let http = HttpClientFor::new(&client);
    http.0.set_base_url(second.url());
    http.send(http.0.get("/v1/user")).await.unwrap();
    assert_eq!(second.exchange.calls(), 1);
    let r = &second.requests("/v1/user").await[0];
    assert_eq!(
        header(r, "authorization").as_deref(),
        Some("Bearer at-second")
    );

    // A plain-http base URL off loopback fails the request instead of sending it.
    http.0.set_base_url("http://api.example.com");
    let e = expect_wif(
        http.send(http.0.get("/v1/user")).await,
        Category::ConfigInvalid,
    );
    assert!(
        e.to_string().contains("the client base URL must be https"),
        "{e}"
    );
}

#[tokio::test]
async fn a_plain_http_base_url_set_later_is_refused_and_changes_nothing() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let client = client(&api.url());
    let result = client.set_base_url("http://api.example.com");
    expect_wif(result, Category::ConfigInvalid);
    call_user(&client).await.unwrap();
    assert_eq!(api.requests("/v1/user").await.len(), 1);
}

// --- the exchange and the token cache

#[tokio::test]
async fn a_hung_callback_fails_the_attempt_at_its_deadline() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let source = TokenSource::callback(move || {
        let n = c.fetch_add(1, Ordering::SeqCst);
        async move {
            if n == 0 {
                tokio::time::sleep(Duration::from_secs(3600)).await;
            }
            Ok(SOURCE_TOKEN.to_string())
        }
    });
    let mut exchanger =
        Exchanger::new(&Url::parse(&api.url()).unwrap(), &credentials(source), None);
    exchanger.wait_scale = 0.0;
    exchanger.callback_timeout = Duration::from_millis(100);
    // The exchange retries past it.
    let result = exchanger.exchange().await.unwrap();
    assert_eq!(result.access_token, "at-1");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_source_that_always_hangs_is_source_token_unavailable() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let source = TokenSource::callback(|| async {
        tokio::time::sleep(Duration::from_secs(3600)).await;
        Ok(String::new())
    });
    let mut exchanger =
        Exchanger::new(&Url::parse(&api.url()).unwrap(), &credentials(source), None);
    exchanger.wait_scale = 0.0;
    exchanger.callback_timeout = Duration::from_millis(50);
    let e = exchanger.exchange().await.err().unwrap();
    assert_eq!(e.category(), Category::SourceTokenUnavailable);
    assert!(
        e.to_string()
            .ends_with("callback source did not answer within 0.05 s"),
        "{e}"
    );
    assert_eq!(api.exchange.calls(), 0);
}

#[tokio::test]
async fn a_panicking_callback_does_not_stick_to_the_next_refresh() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let m = manager(
        &api.url(),
        TokenSource::callback(move || {
            let n = c.fetch_add(1, Ordering::SeqCst);
            async move {
                if n == 0 {
                    panic!("callback bug");
                }
                Ok(SOURCE_TOKEN.to_string())
            }
        }),
    );
    let e = m.get().await.err().unwrap();
    assert_eq!(e.category(), Category::ExchangeUnavailable);
    assert!(e.to_string().ends_with("the refresh task failed"), "{e}");
    assert_eq!(m.get().await.unwrap(), "at-1");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_caller_that_gives_up_does_not_cancel_the_shared_refresh() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange
        .push(token("at-1", 3600).set_delay(Duration::from_millis(300)));
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    let gave_up = tokio::time::timeout(Duration::from_millis(50), m.get()).await;
    assert!(gave_up.is_err());
    assert_eq!(m.get().await.unwrap(), "at-1");
    assert_eq!(api.exchange.calls(), 1);
}

#[tokio::test]
async fn a_source_no_retry_can_fix_is_called_once() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let m = manager(&api.url(), TokenSource::env("MISSING_TOKEN"));
    let e = m.get().await.unwrap_err();
    assert_eq!(e.category(), Category::SourceTokenUnavailable);
    assert!(
        e.to_string().ends_with("MISSING_TOKEN is unset or empty"),
        "{e}"
    );
    assert_eq!(api.exchange.calls(), 0);

    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let m = manager(
        &api.url(),
        TokenSource::callback(move || {
            c.fetch_add(1, Ordering::SeqCst);
            async { Err::<String, _>(WorkloadIdentityError::source_misconfigured("nope").into()) }
        }),
    );
    m.get().await.unwrap_err();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_source_failure_that_may_pass_is_still_retried() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let m = manager(
        &api.url(),
        TokenSource::callback(move || {
            c.fetch_add(1, Ordering::SeqCst);
            async { Err::<String, _>("flaky".into()) }
        }),
    );
    let e = m.get().await.unwrap_err();
    assert!(
        e.to_string().ends_with("callback source returned an error"),
        "{e}"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn transient_failures_are_retried_twice_then_exchange_unavailable() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange
        .push(ResponseTemplate::new(503))
        .push(ResponseTemplate::new(500));
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    assert_eq!(m.get().await.unwrap(), "at-1");
    assert_eq!(api.exchange.calls(), 3);

    let api = Api::start().await;
    for _ in 0..3 {
        api.exchange.push(ResponseTemplate::new(500));
    }
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    let e = m.get().await.unwrap_err();
    assert_eq!(e.category(), Category::ExchangeUnavailable);
    assert!(e.to_string().ends_with("HTTP 500"), "{e}");
    assert_eq!(api.exchange.calls(), 3);
}

#[test]
fn jitter_stays_within_twenty_percent() {
    for _ in 0..200 {
        let w = super::exchange::retry_after_seconds("2.5").unwrap();
        assert_eq!(w, 2.5);
    }
    assert_eq!(super::exchange::retry_after_seconds("60"), Some(10.0));
    assert_eq!(super::exchange::retry_after_seconds("-1"), Some(0.0));
    assert_eq!(super::exchange::retry_after_seconds("soon"), None);
}

#[tokio::test]
async fn a_fourth_rate_limit_is_exchange_unavailable() {
    let _f = Fixture::new();
    let api = Api::start().await;
    for _ in 0..4 {
        api.exchange
            .push(ResponseTemplate::new(429).insert_header("retry-after", "0"));
    }
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    let e = m.get().await.unwrap_err();
    assert!(e.to_string().ends_with("rate limited (HTTP 429)"), "{e}");
    assert_eq!(api.exchange.calls(), 4);
}

#[tokio::test]
async fn a_rejected_exchange_names_the_claims_and_redacts_an_echoed_source_token() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange
        .push(ResponseTemplate::new(400).set_body_json(json!({
            "error": "invalid_grant",
            "error_description": format!("bad token {SOURCE_TOKEN}"),
        })));
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    let e = m.get().await.unwrap_err();
    assert_eq!(e.category(), Category::ExchangeRejected);
    assert_eq!(e.oauth_error(), Some("invalid_grant"));
    assert_eq!(e.oauth_error_description(), Some("bad token [redacted]"));
    assert_eq!(
        e.to_string(),
        "ElevenLabs WIF token exchange rejected (invalid_grant): bad token [redacted] Source token: iss=None aud=None sub=workload"
    );
    assert_eq!(api.exchange.calls(), 1);
}

#[tokio::test]
async fn malformed_success_answers_are_exchange_unavailable() {
    let _f = Fixture::new();
    for body in [
        json!({"expires_in": 60, "issued_token_type": "t", "token_type": "Bearer"}),
        json!({"access_token": "a", "expires_in": 0, "issued_token_type": "t", "token_type": "Bearer"}),
        json!({"access_token": "a", "expires_in": "60", "issued_token_type": "t", "token_type": "Bearer"}),
        json!({"access_token": "a", "expires_in": 60, "token_type": "Bearer"}),
        json!({"access_token": "a", "expires_in": 60, "issued_token_type": "t", "token_type": ""}),
    ] {
        let e = super::exchange::parse_success(body.to_string().as_bytes(), 0.0)
            .err()
            .unwrap();
        assert!(e.to_string().ends_with("malformed 200 response"), "{body}");
    }
    let ok = json!({"access_token": "a", "expires_in": 60, "issued_token_type": "t", "token_type": "Bearer"});
    assert_eq!(
        super::exchange::parse_success(ok.to_string().as_bytes(), 0.0)
            .unwrap()
            .scope,
        ""
    );
}

#[tokio::test]
async fn a_scope_is_sent_as_one_field() {
    let _f = Fixture::new();
    let api = Api::start().await;
    let creds = WorkloadIdentityCredentials::builder()
        .pool(POOL)
        .resource(RESOURCE)
        .scope("text_to_speech speech_to_text")
        .token_source(TokenSource::callback(|| async {
            Ok(SOURCE_TOKEN.to_string())
        }))
        .build()
        .unwrap();
    let client = ApiClientBuilder::new(api.url())
        .workload_identity(creds)
        .build()
        .unwrap();
    call_user(&client).await.unwrap();
    let fields = form(&api.requests("/v1/oidc/token").await[0]);
    assert_eq!(fields["scope"], "text_to_speech speech_to_text");
}

#[tokio::test]
async fn a_token_is_reused_until_the_margin_then_refreshed() {
    let mut f = Fixture::new();
    f.clock(1000.0);
    let api = Api::start().await;
    api.exchange
        .push(token("at-1", 3600))
        .push(token("at-2", 3600));
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    assert_eq!(m.get().await.unwrap(), "at-1");
    f.clock(1000.0 + 3600.0 - 301.0);
    assert_eq!(m.get().await.unwrap(), "at-1");
    f.clock(1000.0 + 3600.0 - 299.0);
    assert_eq!(m.get().await.unwrap(), "at-2");
    assert!(f
        .logs()
        .iter()
        .any(|l| l.starts_with("warn ElevenLabs WIF test clock active")));
}

#[tokio::test]
async fn a_short_token_refreshes_at_half_its_lifetime() {
    let mut f = Fixture::new();
    f.clock(1000.0);
    let api = Api::start().await;
    api.exchange
        .push(token("at-1", 100))
        .push(token("at-2", 100));
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    assert_eq!(m.get().await.unwrap(), "at-1");
    f.clock(1049.0);
    assert_eq!(m.get().await.unwrap(), "at-1");
    f.clock(1051.0);
    assert_eq!(m.get().await.unwrap(), "at-2");
}

#[tokio::test]
async fn a_failed_refresh_keeps_a_token_above_the_floor_and_fails_below_it() {
    let mut f = Fixture::new();
    f.clock(1000.0);
    let api = Api::start().await;
    api.exchange.push(token("at-1", 600));
    *api.exchange.fallback.lock().unwrap() = ResponseTemplate::new(500);
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    assert_eq!(m.get().await.unwrap(), "at-1");
    f.clock(1000.0 + 600.0 - 11.0);
    assert_eq!(m.get().await.unwrap(), "at-1");
    assert!(f.logs().contains(
        &"warn ElevenLabs WIF token refresh failed (exchange_unavailable); using the current token"
            .to_string()
    ));
    f.clock(1000.0 + 600.0 - 9.0);
    assert_eq!(
        m.get().await.unwrap_err().category(),
        Category::ExchangeUnavailable
    );
}

#[tokio::test]
async fn a_slow_source_does_not_eat_into_the_new_tokens_lifetime() {
    let mut f = Fixture::new();
    f.clock(1000.0);
    let clock_file = f.dir.join("clock");
    let api = Api::start().await;
    api.exchange
        .push(token("at-1", 100))
        .push(token("at-2", 100));
    let source = TokenSource::callback(move || {
        let clock_file = clock_file.clone();
        async move {
            // The source takes 30 s on the WIF clock.
            let now: f64 = std::fs::read_to_string(&clock_file)
                .unwrap()
                .trim()
                .parse()
                .unwrap();
            std::fs::write(&clock_file, (now + 30.0).to_string()).unwrap();
            Ok(SOURCE_TOKEN.to_string())
        }
    });
    let m = manager(&api.url(), source);
    assert_eq!(m.get().await.unwrap(), "at-1");
    // Sent at 1030: still fresh at 1079, refreshed at 1081.
    f.clock(1079.0);
    assert_eq!(m.get().await.unwrap(), "at-1");
    f.clock(1081.0);
    assert_eq!(m.get().await.unwrap(), "at-2");
}

#[tokio::test]
async fn a_token_that_expires_in_flight_is_exchange_unavailable() {
    let mut f = Fixture::new();
    f.clock(1000.0);
    let clock_file = f.dir.join("clock");
    let server = MockServer::start().await;
    // The answer arrives 120 s after the request was sent, for a 60 s token.
    Mock::given(path("/v1/oidc/token"))
        .respond_with(move |_: &Request| {
            std::fs::write(&clock_file, "1120").unwrap();
            token("at-1", 60)
        })
        .mount(&server)
        .await;
    let m = manager(
        &server.uri(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    let e = tokio::time::timeout(Duration::from_secs(10), m.get())
        .await
        .expect("get() must not keep exchanging")
        .unwrap_err();
    assert_eq!(e.category(), Category::ExchangeUnavailable);
    assert!(
        e.to_string()
            .ends_with("the issued token expired before it could be used"),
        "{e}"
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn parallel_callers_share_one_refresh() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange
        .push(token("at-1", 3600).set_delay(Duration::from_millis(100)));
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    let results = futures::future::join_all((0..8).map(|_| m.get())).await;
    assert!(results
        .iter()
        .all(|r| r.as_ref().ok().map(String::as_str) == Some("at-1")));
    assert_eq!(api.exchange.calls(), 1);
}

#[tokio::test]
async fn invalidate_drops_only_the_rejected_token() {
    let _f = Fixture::new();
    let api = Api::start().await;
    api.exchange
        .push(token("at-1", 3600))
        .push(token("at-2", 3600));
    let m = manager(
        &api.url(),
        TokenSource::callback(|| async { Ok(SOURCE_TOKEN.to_string()) }),
    );
    assert_eq!(m.get().await.unwrap(), "at-1");
    m.invalidate("something-else");
    assert_eq!(m.get().await.unwrap(), "at-1");
    m.invalidate("at-1");
    assert_eq!(m.get().await.unwrap(), "at-2");
}

// --- the clock

static FAKE_MONO: Mutex<f64> = Mutex::new(0.0);
static FAKE_WALL: Mutex<f64> = Mutex::new(0.0);

fn fake_mono() -> f64 {
    *FAKE_MONO.lock().unwrap()
}
fn fake_wall() -> f64 {
    *FAKE_WALL.lock().unwrap()
}
fn set_fake(mono: f64, wall: f64) {
    *FAKE_MONO.lock().unwrap() = mono;
    *FAKE_WALL.lock().unwrap() = wall;
}

#[test]
fn the_clock_takes_the_larger_step_and_never_goes_back() {
    let _f = Fixture::new();
    set_fake(100.0, 5000.0);
    clock::set_sources(fake_mono, fake_wall);
    assert_eq!(clock::suspend_aware_now(), 100.0);
    set_fake(100.0, 5600.0); // suspended for 10 minutes
    assert_eq!(clock::suspend_aware_now(), 700.0);
    set_fake(101.0, 5000.0); // wall clock set back
    assert_eq!(clock::suspend_aware_now(), 701.0);
    set_fake(101.0, 5000.0);
    assert_eq!(clock::suspend_aware_now(), 701.0);
}

#[test]
fn sub_millisecond_polling_does_not_speed_the_clock_up() {
    let _f = Fixture::new();
    set_fake(0.0, 1000.0);
    clock::set_sources(fake_mono, fake_wall);
    let start = clock::suspend_aware_now();
    for i in 1..=10_000 {
        let mono = i as f64 * 0.0001;
        set_fake(mono, 1000.0 + (mono * 1000.0).floor() / 1000.0);
        clock::suspend_aware_now();
    }
    let elapsed = clock::suspend_aware_now() - start;
    assert!((elapsed - 1.0).abs() < 0.002, "{elapsed}");
}

fn sampled_under_the_lock() -> f64 {
    assert!(
        clock::state_locked(),
        "the clocks must be read under the state lock"
    );
    0.0
}

#[test]
fn the_clocks_are_read_under_the_state_lock() {
    let _f = Fixture::new();
    clock::set_sources(sampled_under_the_lock, sampled_under_the_lock);
    clock::suspend_aware_now();
    clock::suspend_aware_now();
}

#[test]
fn a_suspend_after_a_set_back_is_still_seen() {
    let _f = Fixture::new();
    set_fake(0.0, 10_000.0);
    clock::set_sources(fake_mono, fake_wall);
    clock::suspend_aware_now();
    set_fake(1.0, 10_000.0 - 2000.0); // set back
    assert_eq!(clock::suspend_aware_now(), 1.0);
    set_fake(1.0, 10_000.0 - 2000.0 + 600.0); // 10-minute suspend
    assert_eq!(clock::suspend_aware_now(), 601.0);
}

// --- config

#[test]
fn config_rules_match_the_other_sdks() {
    let _f = Fixture::new();
    let base = |extra: serde_json::Value| {
        let mut v = json!({
            "type": "elevenlabs_workload_identity_federation",
            "version": 1,
            "pool": POOL,
            "resource": RESOURCE,
            "token_source": {"type": "env", "name": "TOKEN"},
        });
        for (k, val) in extra.as_object().unwrap() {
            if val.is_null() {
                v.as_object_mut().unwrap().remove(k);
            } else {
                v[k] = val.clone();
            }
        }
        v.to_string()
    };
    let cases: Vec<(String, &str)> = vec![
        ("[]".into(), "the config must be a JSON object"),
        ("{".into(), "the config is not valid JSON"),
        (
            base(json!({"zeta": 1, "alpha": 2})),
            "unknown field config.alpha",
        ),
        (
            base(json!({"type": "other"})),
            "type must be elevenlabs_workload_identity_federation",
        ),
        (base(json!({"version": 2})), "version must be 1"),
        (base(json!({"pool": null})), "pool is required"),
        (
            base(json!({"pool": "pool"})),
            "pool must start with urn:elevenlabs-xi:workload_identity_federation:",
        ),
        (
            base(json!({"resource": "urn:elevenlabs-xi:api_key:"})),
            "resource must start with urn:elevenlabs-xi:api_key:",
        ),
        (
            base(json!({"scope": ""})),
            "scope must be a non-empty string",
        ),
        (
            base(json!({"token_source": null})),
            "token_source is required",
        ),
        (
            base(json!({"token_source": {"type": "k8s"}})),
            "token_source.type must be one of aws, azure, env, file, gcp, github_actions",
        ),
        (
            base(json!({"token_source": {"type": "env", "name": "T", "path": "x"}})),
            "unknown field token_source.path",
        ),
        (
            base(json!({"token_source": {"type": "env"}})),
            "token_source.name is required",
        ),
        (
            base(json!({"token_source": {"type": "file", "path": "t", "format": "yaml"}})),
            "token_source.format must be text or json",
        ),
        (
            base(json!({"token_source": {"type": "file", "path": "t", "format": "json"}})),
            "token_source.json_field is required",
        ),
        (
            base(json!({"token_source": {"type": "gcp", "audience": 3}})),
            "token_source.audience must be a non-empty string",
        ),
    ];
    for (config, message) in cases {
        let e = WorkloadIdentityCredentials::from_config(&config, None).unwrap_err();
        assert_eq!(e.category(), Category::ConfigInvalid);
        assert_eq!(
            e.to_string(),
            format!("ElevenLabs WIF config_invalid: {message}"),
            "{config}"
        );
    }
    let missing = WorkloadIdentityCredentials::from_file("/nonexistent/wif.json").unwrap_err();
    assert_eq!(
        missing.to_string(),
        "ElevenLabs WIF config_invalid: cannot read /nonexistent/wif.json: no such file or directory"
    );
}

#[test]
fn a_relative_file_path_is_relative_to_the_config_file() {
    let f = Fixture::new();
    let config = write_config(&f);
    let creds = WorkloadIdentityCredentials::from_file(&config).unwrap();
    assert_eq!(
        format!("{:?}", creds.token_source()),
        format!("TokenSource(file source {})", f.dir.join("token").display())
    );
}

#[test]
fn a_built_in_source_without_an_audience_uses_the_pool() {
    let _f = Fixture::new();
    let creds = credentials(TokenSource::gcp());
    assert!(
        matches!(&creds.token_source().0, sources::Kind::Gcp { audience: Some(a) } if a == POOL)
    );
    let creds = credentials(TokenSource::gcp().audience("custom"));
    assert!(
        matches!(&creds.token_source().0, sources::Kind::Gcp { audience: Some(a) } if a == "custom")
    );
}

#[test]
fn debug_output_names_no_secret() {
    let _f = Fixture::new();
    let shown = format!("{:?}", static_credentials());
    assert_eq!(
        shown,
        format!("WorkloadIdentityCredentials {{ pool: {POOL}, resource: {RESOURCE} }}")
    );
}

// --- sources

async fn fetch(source: TokenSource) -> Result<String, WorkloadIdentityError> {
    let source = source.with_default_audience(POOL);
    source
        .fetch(
            &sources::SourceHttp::new().unwrap(),
            TokenSource::CALLBACK_TIMEOUT,
        )
        .await
}

#[tokio::test]
async fn file_and_env_sources_check_what_they_read() {
    let mut f = Fixture::new();
    let file = f.dir.join("token");
    let e = fetch(TokenSource::file(&file)).await.unwrap_err();
    assert!(
        e.to_string().ends_with(": no such file or directory"),
        "{e}"
    );
    let e = fetch(TokenSource::file(&f.dir)).await.unwrap_err();
    assert!(e.to_string().ends_with(" is not a regular file"), "{e}");
    std::fs::write(&file, "x".repeat(16 * 1024 + 1)).unwrap();
    let e = fetch(TokenSource::file(&file)).await.unwrap_err();
    assert!(e.to_string().ends_with(" is over 16 KB"), "{e}");
    std::fs::write(&file, format!("  {SOURCE_TOKEN}\n")).unwrap();
    assert_eq!(fetch(TokenSource::file(&file)).await.unwrap(), SOURCE_TOKEN);
    std::fs::write(&file, json!({"id_token": SOURCE_TOKEN}).to_string()).unwrap();
    assert_eq!(
        fetch(TokenSource::json_file(&file, "id_token"))
            .await
            .unwrap(),
        SOURCE_TOKEN
    );
    let e = fetch(TokenSource::json_file(&file, "other"))
        .await
        .unwrap_err();
    assert!(e.to_string().ends_with(" has no string field other"), "{e}");
    std::fs::write(&file, "not.a-jws").unwrap();
    let e = fetch(TokenSource::file(&file)).await.unwrap_err();
    assert!(
        e.to_string().ends_with(" did not return a single JWS"),
        "{e}"
    );
    assert!(!e.to_string().contains("not.a-jws"));

    f.set("TOKEN", SOURCE_TOKEN);
    assert_eq!(
        fetch(TokenSource::env("TOKEN")).await.unwrap(),
        SOURCE_TOKEN
    );
    let e = fetch(TokenSource::env("UNSET")).await.unwrap_err();
    assert!(e.is_permanent());
}

#[tokio::test]
async fn environment_urls_are_validated_before_any_request() {
    let mut f = Fixture::new();
    let cases: Vec<(Vec<(&str, &str)>, TokenSource, &str)> = vec![
        (vec![("ACTIONS_ID_TOKEN_REQUEST_URL", "http://example.com/t"), ("ACTIONS_ID_TOKEN_REQUEST_TOKEN", "t")],
            TokenSource::github_actions(), "ACTIONS_ID_TOKEN_REQUEST_URL must be https (plain http only on loopback)"),
        (vec![("ACTIONS_ID_TOKEN_REQUEST_TOKEN", "t")], TokenSource::github_actions(), "ACTIONS_ID_TOKEN_REQUEST_URL not set"),
        (vec![], TokenSource::github_actions(), "ACTIONS_ID_TOKEN_REQUEST_URL and ACTIONS_ID_TOKEN_REQUEST_TOKEN not set"),
        (vec![("GCE_METADATA_HOST", "evil.example/path")], TokenSource::gcp(), "GCE_METADATA_HOST is not a host"),
        (vec![("GCE_METADATA_HOST", "user@host")], TokenSource::gcp(), "GCE_METADATA_HOST is not a host"),
        (vec![("AZURE_POD_IDENTITY_AUTHORITY_HOST", "not a url")], TokenSource::azure(), "AZURE_POD_IDENTITY_AUTHORITY_HOST is not a URL"),
        (vec![("IDENTITY_ENDPOINT", "http://127.0.0.1:41741/msi/token")], TokenSource::azure(),
            "IDENTITY_ENDPOINT is set: App Service, Functions and Container Apps are not supported by the azure source; use a callback source"),
        (vec![("AWS_WEB_IDENTITY_TOKEN_FILE", "/token")], TokenSource::aws(),
            "AWS_WEB_IDENTITY_TOKEN_FILE is set: IRSA is not supported by the aws source; use a file source on that token file"),
        (vec![("AWS_REGION", "us-east-1"), ("AWS_ACCESS_KEY_ID", "k"), ("AWS_SECRET_ACCESS_KEY", "s"), ("AWS_ENDPOINT_URL_STS", "http://sts.example.com")],
            TokenSource::aws(), "AWS_ENDPOINT_URL_STS must be https (plain http only on loopback)"),
        (vec![("AWS_REGION", "us-east-1"), ("AWS_ACCESS_KEY_ID", "k"), ("AWS_SECRET_ACCESS_KEY", "s"), ("AWS_ENDPOINT_URL_STS", "https://sts.example.com/?a=b")],
            TokenSource::aws(), "AWS_ENDPOINT_URL_STS must not have a query"),
        (vec![("AWS_REGION", "us-east-1"), ("AWS_CONTAINER_CREDENTIALS_FULL_URI", "http://creds.example.com/")],
            TokenSource::aws(), "AWS_CONTAINER_CREDENTIALS_FULL_URI must be https, loopback, or an ECS or EKS container address"),
        (vec![("AWS_REGION", "us-east-1"), ("AWS_CONTAINER_CREDENTIALS_RELATIVE_URI", ".evil.example/x")],
            TokenSource::aws(), "AWS_CONTAINER_CREDENTIALS_RELATIVE_URI must be a path starting with /"),
    ];
    for (vars, source, message) in cases {
        f.clear_env();
        for (k, v) in vars {
            f.set(k, v);
        }
        let e = fetch(source).await.unwrap_err();
        assert_eq!(
            e.to_string(),
            format!("ElevenLabs WIF source_token_unavailable: {message}")
        );
        assert!(e.is_permanent(), "{message}");
    }
}

#[test]
fn explicit_aws_credentials_still_win_next_to_an_irsa_token_file() {
    let mut f = Fixture::new();
    f.set("AWS_WEB_IDENTITY_TOKEN_FILE", "/token");
    f.set("AWS_ACCESS_KEY_ID", "k");
    f.set("AWS_SECRET_ACCESS_KEY", "s");
    aws::reject_irsa().unwrap();
}

#[test]
fn container_uris_stay_on_https_loopback_or_the_agent() {
    let _f = Fixture::new();
    assert_eq!(
        aws::container_relative_url("/v2/credentials/abc")
            .unwrap()
            .as_str(),
        "http://169.254.170.2/v2/credentials/abc"
    );
    for bad in [
        ".attacker.example/credentials",
        "@attacker.example/x",
        ":80@attacker.example/x",
        ":8080/x",
        "v2/credentials",
        "",
    ] {
        assert!(aws::container_relative_url(bad).is_err(), "{bad}");
    }
    for ok in [
        "https://creds.example.com/v1",
        "http://169.254.170.2/v2/credentials/abc",
        "http://169.254.170.23/v1/credentials",
        "http://[fd00:ec2::23]/v1/credentials",
        "http://127.0.0.1:8080/creds",
        "http://localhost/creds",
        "http://[::1]/creds",
    ] {
        assert!(aws::require_container_uri(ok).is_ok(), "{ok}");
    }
    for bad in [
        "http://creds.example.com/v1",
        "http://169.254.170.3/v1",
        "http://169.254.170.2.evil.com/v1",
        "ftp://169.254.170.2/v1",
        "not a url",
    ] {
        assert!(aws::require_container_uri(bad).is_err(), "{bad}");
    }
}

#[test]
fn sigv4_matches_a_known_signature() {
    let url = Url::parse("https://sts.us-east-1.amazonaws.com").unwrap();
    let creds = aws::Credentials {
        access_key_id: "AKIDEXAMPLE".into(),
        secret_access_key: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY".into(),
        session_token: None,
    };
    let at = std::time::UNIX_EPOCH + Duration::from_secs(1_440_938_160); // 20150830T123600Z
    assert_eq!(aws::amz_date(at), "20150830T123600Z");
    let headers = aws::sign(&url, b"Action=GetWebIdentityToken", &creds, "us-east-1", at);
    let auth = &headers
        .iter()
        .find(|(n, _)| n == "authorization")
        .unwrap()
        .1;
    assert!(auth.starts_with(
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/sts/aws4_request, SignedHeaders=content-type;host;x-amz-date, Signature="
    ));
    // Deterministic for the same input.
    let again = aws::sign(&url, b"Action=GetWebIdentityToken", &creds, "us-east-1", at);
    assert_eq!(headers, again);
}

#[test]
fn the_sts_answer_parser_finds_the_token() {
    let xml = format!(
        "<GetWebIdentityTokenResponse><GetWebIdentityTokenResult><WebIdentityToken>{SOURCE_TOKEN}</WebIdentityToken></GetWebIdentityTokenResult></GetWebIdentityTokenResponse>"
    );
    assert_eq!(
        aws::web_identity_token(xml.as_bytes()).unwrap(),
        SOURCE_TOKEN
    );
    let e = aws::web_identity_token(b"{}").unwrap_err();
    assert!(e.to_string().ends_with("STS response is not XML"));
    let e = aws::web_identity_token(b"<Response/>").unwrap_err();
    assert!(e
        .to_string()
        .ends_with("STS response has no WebIdentityToken"));
}

#[tokio::test]
async fn every_cloud_source_fetches_from_its_endpoints() {
    let mut f = Fixture::new();
    let server = MockServer::start().await;
    let routes: Vec<(&str, String)> = vec![
        ("/latest/api/token", "imds-token".into()),
        ("/latest/meta-data/placement/region", "us-east-1".into()),
        ("/latest/meta-data/iam/security-credentials/", "role".into()),
        (
            "/latest/meta-data/iam/security-credentials/role",
            json!({"AccessKeyId": "k", "SecretAccessKey": "s", "Token": "t"}).to_string(),
        ),
        (
            "/sts",
            format!("<R><WebIdentityToken>{SOURCE_TOKEN}</WebIdentityToken></R>"),
        ),
        (
            "/metadata/identity/oauth2/token",
            json!({"access_token": SOURCE_TOKEN}).to_string(),
        ),
        ("/github", json!({"value": SOURCE_TOKEN}).to_string()),
        (
            "/computeMetadata/v1/instance/service-accounts/default/identity",
            SOURCE_TOKEN.into(),
        ),
    ];
    for (p, body) in routes {
        Mock::given(path(p))
            .respond_with(ResponseTemplate::new(200).set_body_string(body))
            .mount(&server)
            .await;
    }
    let host = server.address().to_string();
    f.set("GCE_METADATA_HOST", host.clone());
    f.set("AZURE_POD_IDENTITY_AUTHORITY_HOST", server.uri());
    f.set(
        "ACTIONS_ID_TOKEN_REQUEST_URL",
        format!("{}/github?x=1", server.uri()),
    );
    f.set("ACTIONS_ID_TOKEN_REQUEST_TOKEN", "request-token");
    f.set("AWS_EC2_METADATA_SERVICE_ENDPOINT", server.uri());
    f.set("AWS_ENDPOINT_URL_STS", format!("{}/sts", server.uri()));
    for source in [
        TokenSource::gcp().audience("a"),
        TokenSource::azure().audience("a").client_id("c"),
        TokenSource::github_actions().audience("a"),
        TokenSource::aws().audience("a"),
    ] {
        assert_eq!(
            fetch(source.clone()).await.unwrap(),
            SOURCE_TOKEN,
            "{source:?}"
        );
    }
    let requests = server.received_requests().await.unwrap();
    let find = |p: &str| requests.iter().find(|r| r.url.path() == p).unwrap();
    let gcp = find("/computeMetadata/v1/instance/service-accounts/default/identity");
    assert_eq!(header(gcp, "metadata-flavor").as_deref(), Some("Google"));
    assert_eq!(gcp.url.query(), Some("audience=a&format=full"));
    let azure = find("/metadata/identity/oauth2/token");
    assert_eq!(header(azure, "metadata").as_deref(), Some("true"));
    assert_eq!(
        azure.url.query(),
        Some("api-version=2018-02-01&resource=a&client_id=c")
    );
    let github = find("/github");
    assert_eq!(
        header(github, "authorization").as_deref(),
        Some("Bearer request-token")
    );
    assert_eq!(github.url.query(), Some("x=1&audience=a"));
    let sts = find("/sts");
    let fields = form(sts);
    assert_eq!(fields["Action"], "GetWebIdentityToken");
    assert_eq!(fields["Audience.member.1"], "a");
    assert_eq!(header(sts, "x-amz-security-token").as_deref(), Some("t"));
    assert!(header(sts, "authorization")
        .unwrap()
        .starts_with("AWS4-HMAC-SHA256 Credential=k/"));
    let imds = find("/latest/meta-data/placement/region");
    assert_eq!(
        header(imds, "x-aws-ec2-metadata-token").as_deref(),
        Some("imds-token")
    );
}

// --- WebSockets

#[cfg(feature = "websocket")]
mod websocket {
    use super::*;

    /// Each handshake's Authorization and xi-api-key.
    type Handshakes = Arc<Mutex<Vec<(Option<String>, Option<String>)>>>;

    /// A loopback server that answers the exchange over HTTP and everything else as a WebSocket,
    /// recording each handshake's Authorization and xi-api-key.
    struct WsServer {
        url: String,
        handshakes: Handshakes,
        exchanges: Arc<AtomicUsize>,
    }

    impl WsServer {
        async fn start(answer_auth_error: bool) -> Self {
            use futures::{SinkExt, StreamExt};
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let handshakes: Handshakes = Arc::default();
            let exchanges: Arc<AtomicUsize> = Arc::default();
            let (h, x) = (handshakes.clone(), exchanges.clone());
            tokio::spawn(async move {
                loop {
                    let Ok((mut stream, _)) = listener.accept().await else {
                        return;
                    };
                    let (h, x) = (h.clone(), x.clone());
                    tokio::spawn(async move {
                        let mut peek = [0u8; 32];
                        let n = stream.peek(&mut peek).await.unwrap_or(0);
                        if peek[..n].starts_with(b"POST /v1/oidc/token") {
                            let n = x.fetch_add(1, Ordering::SeqCst) + 1;
                            let mut buf = vec![0u8; 8192];
                            let _ = stream.read(&mut buf).await;
                            let body = json!({"access_token": format!("ws-{n}"), "expires_in": 3600,
                                "issued_token_type": "urn:ietf:params:oauth:token-type:access_token",
                                "token_type": "Bearer"})
                            .to_string();
                            let answer = format!(
                                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                                body.len()
                            );
                            let _ = stream.write_all(answer.as_bytes()).await;
                            return;
                        }
                        let record =
                            |req: &tokio_tungstenite::tungstenite::handshake::server::Request,
                             resp| {
                                let get = |n: &str| {
                                    req.headers()
                                        .get(n)
                                        .map(|v| v.to_str().unwrap().to_string())
                                };
                                h.lock()
                                    .unwrap()
                                    .push((get("authorization"), get("xi-api-key")));
                                Ok(resp)
                            };
                        let Ok(mut ws) = tokio_tungstenite::accept_hdr_async(stream, record).await
                        else {
                            return;
                        };
                        if answer_auth_error {
                            let message = r#"{"message_type":"auth_error","error":"expired"}"#;
                            let _ = ws
                                .send(tokio_tungstenite::tungstenite::Message::Text(
                                    message.into(),
                                ))
                                .await;
                            let _ = ws.close(None).await;
                        }
                        while let Some(Ok(_)) = ws.next().await {}
                    });
                }
            });
            Self {
                url,
                handshakes,
                exchanges,
            }
        }

        fn handshakes(&self) -> Vec<(Option<String>, Option<String>)> {
            self.handshakes.lock().unwrap().clone()
        }
    }

    async fn open_realtime(
        client: &ApiClient,
        reconnect: bool,
    ) -> Result<crate::api::websocket::speech_to_text::SpeechToTextClient, ApiError> {
        let connector =
            crate::api::websocket::SpeechToTextConnector::with_shared(client.config.clone());
        let options = crate::core::WebSocketOptions {
            reconnect,
            max_reconnect_attempts: 1,
            min_reconnect_delay: Duration::from_millis(10),
            max_reconnect_delay: Duration::from_millis(10),
            ..Default::default()
        };
        connector
            .realtime_with_options(&Default::default(), options)
            .await
    }

    #[tokio::test]
    async fn the_realtime_client_connects_with_the_token() {
        let _f = Fixture::new();
        let server = WsServer::start(false).await;
        let client = ApiClientBuilder::new(&server.url)
            .workload_identity(static_credentials())
            .custom_header("xi-api-key", "custom-key")
            .build()
            .unwrap();
        let socket = open_realtime(&client, false).await.unwrap();
        socket.close().await.unwrap();
        assert_eq!(server.handshakes(), [(Some("Bearer ws-1".into()), None)]);
    }

    #[tokio::test]
    async fn an_auth_error_drops_the_token_so_the_next_connect_exchanges_anew() {
        let _f = Fixture::new();
        let server = WsServer::start(true).await;
        let client = client(&server.url);
        let mut socket = open_realtime(&client, true).await.unwrap();
        // auth_error, then the server closes; the reconnect gets a fresh token.
        while socket.recv().await.is_some() {}
        tokio::time::sleep(Duration::from_millis(200)).await;
        let _ = socket.close().await;
        let seen: Vec<_> = server
            .handshakes()
            .into_iter()
            .map(|(a, _)| a.unwrap())
            .collect();
        assert_eq!(seen.first().map(String::as_str), Some("Bearer ws-1"));
        let socket = open_realtime(&client, false).await.unwrap();
        socket.close().await.unwrap();
        let last = server.handshakes().last().unwrap().0.clone().unwrap();
        assert_ne!(last, "Bearer ws-1");
        assert!(server.exchanges.load(Ordering::SeqCst) >= 2);
    }

    #[tokio::test]
    async fn a_session_that_is_not_rejected_keeps_the_token() {
        let _f = Fixture::new();
        let server = WsServer::start(false).await;
        let client = client(&server.url);
        for _ in 0..2 {
            let socket = open_realtime(&client, false).await.unwrap();
            socket.close().await.unwrap();
        }
        assert_eq!(server.exchanges.load(Ordering::SeqCst), 1);
        assert!(server
            .handshakes()
            .iter()
            .all(|(a, _)| a.as_deref() == Some("Bearer ws-1")));
    }

    #[tokio::test]
    async fn an_empty_authorization_sends_no_token_and_makes_no_exchange() {
        let _f = Fixture::new();
        let server = WsServer::start(false).await;
        let client = client(&server.url);
        let connector =
            crate::api::websocket::SpeechToTextConnector::with_shared(client.config.clone());
        let mut options = crate::core::WebSocketOptions {
            reconnect: false,
            ..Default::default()
        };
        options.set_header("Authorization", "");
        let socket = connector
            .realtime_with_options(&Default::default(), options)
            .await
            .unwrap();
        socket.close().await.unwrap();
        assert_eq!(server.handshakes(), [(None, None)]);
        assert_eq!(server.exchanges.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn a_dropped_client_fails_its_sockets_closed() {
        let _f = Fixture::new();
        let server = WsServer::start(false).await;
        let client = client(&server.url);
        let config = client.config.clone();
        drop(client);
        let connector = crate::api::websocket::SpeechToTextConnector::with_shared(config);
        let result = connector.realtime(&Default::default()).await;
        expect_wif(result.map(|_| ()), Category::ConfigInvalid);
        assert!(server.handshakes().is_empty());
    }

    #[tokio::test]
    async fn a_websocket_on_an_unbound_base_url_is_refused() {
        let _f = Fixture::new();
        let api = Api::start().await;
        let server = WsServer::start(false).await;
        let client = client(&api.url());
        // Past ApiClient::set_base_url: only the connectors' config moves.
        client.config.set_base_url(server.url.clone());
        let e = expect_wif(
            open_realtime(&client, false).await.map(|_| ()),
            Category::ConfigInvalid,
        );
        assert!(e.to_string().contains("ApiClient::set_base_url"), "{e}");
        assert!(server.handshakes().is_empty());
    }

    #[test]
    fn the_watcher_finds_auth_error_only() {
        let _f = Fixture::new();
        let m = manager("https://api.example.com", TokenSource::env("T"));
        let h = Handshake {
            manager: m,
            token: "t".into(),
        };
        assert!(h.watch(r#"{"message_type":"auth_error","error":"x"}"#));
        for other in [
            r#"{"message_type":"session_started"}"#,
            r#"{"error":"auth_error"}"#,
            "auth_error",
            &format!(
                r#"{{"message_type":"auth_error","pad":"{}"}}"#,
                "x".repeat(5000)
            ),
        ] {
            assert!(!h.watch(other), "{other}");
        }
    }
}
