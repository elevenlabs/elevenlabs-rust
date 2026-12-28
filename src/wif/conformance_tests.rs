//! Runs the shared WIF conformance scenarios against the real client.
//!
//! Needs the conformance repo: WIF_CONFORMANCE_DIR (default ~/elevenlabs/wif-conformance or
//! ../wif-conformance) with Go installed, or WIF_CONFORMANCE_URL pointing at an already running
//! fake server plus WIF_CONFORMANCE_DIR for the scenarios. Skipped, with a note, when neither is there.

use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use serde_json::{json, Value};

use super::tests::{call_user, Fixture};
use super::*;
use crate::{ApiClientBuilder, ApiError};

const CLOCK_START: f64 = 1000.0;

fn conformance_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("WIF_CONFORMANCE_DIR") {
        if !dir.is_empty() {
            return Some(PathBuf::from(dir));
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    [
        PathBuf::from("../wif-conformance"),
        PathBuf::from("../../wif-conformance"),
        Path::new(&home).join("elevenlabs/wif-conformance"),
    ]
    .into_iter()
    .find(|d| d.join("go.mod").exists())
}

struct Server {
    url: String,
    child: Option<Child>,
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn start_server(dir: &Path, tmp: &Path) -> Option<Server> {
    if let Ok(url) = std::env::var("WIF_CONFORMANCE_URL") {
        if !url.is_empty() {
            return Some(Server { url, child: None });
        }
    }
    let binary = tmp.join("wif-fake-server");
    let build = match Command::new("go")
        .args(["build", "-o"])
        .arg(&binary)
        .arg("./cmd/wif-fake-server")
        .current_dir(dir)
        .output()
    {
        Ok(output) => output,
        Err(_) => {
            eprintln!("skipping WIF conformance: go is not installed");
            return None;
        }
    };
    assert!(
        build.status.success(),
        "building the fake server:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let mut child = Command::new(&binary)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    let mut line = String::new();
    std::io::BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let listening: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
    let url = listening["listening"]
        .as_str()
        .unwrap_or_else(|| panic!("fake server printed {line}"))
        .to_string();
    Some(Server {
        url,
        child: Some(child),
    })
}

#[tokio::test]
async fn conformance() {
    let Some(root) = conformance_dir() else {
        eprintln!("skipping WIF conformance: conformance repo not found");
        return;
    };
    let mut paths: Vec<PathBuf> = std::fs::read_dir(root.join("scenarios"))
        .map(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect()
        })
        .unwrap_or_default();
    if paths.is_empty() {
        eprintln!(
            "skipping WIF conformance: no scenarios at {}",
            root.display()
        );
        return;
    }
    paths.sort();
    let tmp = std::env::temp_dir().join(format!("wif-conformance-{:x}", rand::random::<u64>()));
    std::fs::create_dir_all(&tmp).unwrap();
    let Some(server) = start_server(&root, &tmp) else {
        return;
    };
    let mut failed = Vec::new();
    for p in &paths {
        let scenario: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
        let id = scenario["id"].as_str().unwrap_or_default().to_string();
        if let Err(message) = run_scenario(&server.url, &scenario).await {
            failed.push(format!("{id}: {message}"));
        } else {
            eprintln!("WIF conformance {id}: ok");
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(
        failed.is_empty(),
        "conformance failures:\n{}",
        failed.join("\n")
    );
    eprintln!("WIF conformance: {} scenarios passed", paths.len());
}

async fn run_scenario(server_url: &str, scenario: &Value) -> Result<(), String> {
    let uses_websocket = scenario["driver"]["steps"]
        .as_array()
        .is_some_and(|steps| steps.iter().any(|step| step.get("websocket").is_some()));
    if uses_websocket && !cfg!(feature = "websocket") {
        eprintln!("skipping {}: the websocket feature is off", scenario["id"]);
        return Ok(());
    }
    let mut f = Fixture::new();
    let mut messages: Vec<String> = Vec::new();
    let driver = &scenario["driver"];
    let setup = reset(server_url, scenario).await?;
    for source in [&setup["env"], &driver["env"]] {
        if let Some(vars) = source.as_object() {
            for (k, v) in vars {
                f.set(
                    k,
                    v.as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| v.to_string()),
                );
            }
        }
    }
    let mut now = CLOCK_START;
    f.clock(now);
    let config_path = f.dir.join("wif.json");
    let config = config(
        scenario,
        &f.dir,
        setup["source_token"].as_str().unwrap_or_default(),
    );
    std::fs::write(&config_path, config.to_string()).unwrap();
    let env_config = driver["env_config"].as_bool().unwrap_or(false);
    if env_config {
        f.set("ELEVENLABS_WIF_CONFIG", config_path.display().to_string());
    }
    let base_url = setup["base_url"].as_str().unwrap_or_default();
    let mut builder = ApiClientBuilder::new(base_url).max_retries(0);
    if driver["client"] == "api_key_arg" {
        builder = builder.api_key(driver["api_key"].as_str().unwrap_or_default());
    } else if !env_config {
        let credentials = WorkloadIdentityCredentials::from_file(&config_path)
            .map_err(|e| format!("loading the config: {e}"))?;
        builder = builder.workload_identity(credentials);
    }
    // With env_config and no explicit client, the client must find ELEVENLABS_WIF_CONFIG on its
    // own, so the environment precedence is what runs. ELEVENLABS_API_KEY comes from the same lookup.
    let client = builder
        .build()
        .map_err(|e| format!("building the client: {e}"))?;
    for step in driver["steps"].as_array().cloned().unwrap_or_default() {
        let expected = match &step["expect"] {
            Value::Null => "ok".to_string(),
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        if let Some(advance) = step["advance_clock"].as_f64() {
            now += advance;
            f.clock(now);
        } else if let Some(socket) = step["websocket"].as_str() {
            if socket != "/v1/speech-to-text/realtime" {
                return Err(format!("unknown websocket {socket}"));
            }
            #[cfg(feature = "websocket")]
            let got = open_websocket(&client, &mut messages).await;
            #[cfg(not(feature = "websocket"))]
            let got = "skipped: the websocket feature is off".to_string();
            if got != expected {
                return Err(format!("websocket: expected {expected}, got {got}"));
            }
        } else {
            if step["call"] != "GET /v1/user" {
                return Err(format!("unknown call {}", step["call"]));
            }
            let n = step["parallel"].as_u64().unwrap_or(1).max(1);
            let outcomes = futures::future::join_all((0..n).map(|_| call_user(&client))).await;
            let outcomes: Vec<String> = outcomes
                .into_iter()
                .map(|r| classify(r, &mut messages))
                .collect();
            if outcomes.iter().any(|o| *o != expected) {
                return Err(format!("expected {expected}, got {}", outcomes.join(", ")));
            }
        }
    }
    drop(client);
    check_report(server_url, &f.logs(), &messages).await
}

async fn reset(server_url: &str, scenario: &Value) -> Result<Value, String> {
    let mut server_half = scenario.clone();
    server_half.as_object_mut().unwrap().remove("driver");
    let response = reqwest::Client::new()
        .post(format!("{server_url}/_control/reset"))
        .json(&server_half)
        .send()
        .await
        .map_err(|e| format!("reset: {e}"))?;
    if response.status() != 200 {
        return Err(format!("reset answered {}", response.status()));
    }
    response.json().await.map_err(|e| format!("reset: {e}"))
}

fn config(scenario: &Value, dir: &Path, source_token: &str) -> Value {
    let kind = scenario["source"]["type"].as_str().unwrap_or_default();
    let token_source = if kind == "static" {
        std::fs::write(dir.join("source-token"), source_token).unwrap();
        json!({"type": "file", "path": "source-token"})
    } else {
        let mut source = json!({"type": if kind == "github" { "github_actions" } else { kind }});
        if let Some(audience) = scenario["source"]["audience"]
            .as_str()
            .filter(|a| !a.is_empty())
        {
            source["audience"] = json!(audience);
        }
        source
    };
    let mut config = json!({
        "type": "elevenlabs_workload_identity_federation",
        "version": 1,
        "pool": scenario["pool"],
        "resource": scenario["resource"],
        "token_source": token_source,
    });
    if let Some(scope) = scenario["scope"].as_str().filter(|s| !s.is_empty()) {
        config["scope"] = json!(scope);
    }
    config
}

fn classify<T>(result: Result<T, ApiError>, messages: &mut Vec<String>) -> String {
    let error = match result {
        Ok(_) => return "ok".into(),
        Err(e) => e,
    };
    messages.push(error.to_string());
    if let Some(wif) = WorkloadIdentityError::find(&error) {
        return wif.category().as_str().to_string();
    }
    match error {
        ApiError::Http { status, .. } => status.to_string(),
        ApiError::BadRequestError(_) => "400".into(),
        ApiError::UnprocessableEntityError(_) => "422".into(),
        other => format!("error: {other}"),
    }
}

/// Opens a socket through the SDK's own connect path and closes it right after the handshake.
#[cfg(feature = "websocket")]
async fn open_websocket(client: &crate::ApiClient, messages: &mut Vec<String>) -> String {
    let connector =
        crate::api::websocket::SpeechToTextConnector::with_shared(client.config.clone());
    let options = crate::core::WebSocketOptions {
        reconnect: false,
        ..Default::default()
    };
    let result = connector
        .realtime_with_options(&Default::default(), options)
        .await;
    if let Ok(socket) = &result {
        let _ = socket.close().await;
    }
    classify(result, messages)
}

async fn check_report(
    server_url: &str,
    logs: &[String],
    messages: &[String],
) -> Result<(), String> {
    let report: Value = reqwest::get(format!("{server_url}/_control/report"))
        .await
        .map_err(|e| format!("report: {e}"))?
        .json()
        .await
        .map_err(|e| format!("report: {e}"))?;
    if report["passed"] != true {
        let failures: Vec<String> = report["failures"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|f| f.as_str().unwrap_or_default().to_string())
                    .collect()
            })
            .unwrap_or_default();
        return Err(format!("server checks failed:\n{}", failures.join("\n")));
    }
    let visible = format!("{}\n{}", logs.join("\n"), messages.join("\n"));
    let leaked = report["secrets"]
        .as_array()
        .map(|secrets| {
            secrets
                .iter()
                .filter_map(Value::as_str)
                .filter(|s| !s.is_empty() && visible.contains(s))
                .count()
        })
        .unwrap_or(0);
    // Report a count only: the failure message must not repeat the leaked values.
    if leaked > 0 {
        return Err(format!("{leaked} credential(s) leaked into logs or errors"));
    }
    Ok(())
}
