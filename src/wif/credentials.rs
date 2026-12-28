//! Workload identity federation settings, built in code or read from a WIF config file.

use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::error::WorkloadIdentityError;
use super::sources::{Kind, TokenSource};

pub(crate) const CONFIG_ENV: &str = "ELEVENLABS_WIF_CONFIG";
const CONFIG_TYPE: &str = "elevenlabs_workload_identity_federation";
const POOL_PREFIX: &str = "urn:elevenlabs-xi:workload_identity_federation:";
const RESOURCE_PREFIX: &str = "urn:elevenlabs-xi:api_key:";
const TOP_LEVEL_FIELDS: &[&str] = &[
    "type",
    "version",
    "pool",
    "resource",
    "scope",
    "token_source",
];

/// Which pool and API key to exchange for, and where the workload's own ID token comes from.
///
/// Pass them to [`crate::ApiClientBuilder::workload_identity`]; the client then sends a
/// short-lived access token instead of an API key.
///
/// ```no_run
/// use elevenlabs_rust_sdk::wif::{TokenSource, WorkloadIdentityCredentials};
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let credentials = WorkloadIdentityCredentials::builder()
///     .pool("urn:elevenlabs-xi:workload_identity_federation:pool_123")
///     .resource("urn:elevenlabs-xi:api_key:key_123")
///     .token_source(TokenSource::github_actions())
///     .build()?;
/// let client = elevenlabs_rust_sdk::ApiClientBuilder::default()
///     .workload_identity(credentials)
///     .build()?;
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct WorkloadIdentityCredentials {
    pool: String,
    resource: String,
    scope: Option<String>,
    token_source: TokenSource,
    origin: String,
}

impl WorkloadIdentityCredentials {
    pub fn builder() -> WorkloadIdentityCredentialsBuilder {
        WorkloadIdentityCredentialsBuilder::default()
    }

    fn new(
        pool: Option<String>,
        resource: Option<String>,
        scope: Option<String>,
        source: Option<TokenSource>,
        origin: String,
    ) -> Result<Self, WorkloadIdentityError> {
        let pool = pool
            .filter(|p| p.len() > POOL_PREFIX.len() && p.starts_with(POOL_PREFIX))
            .ok_or_else(|| {
                WorkloadIdentityError::config_invalid(format!("pool must start with {POOL_PREFIX}"))
            })?;
        let resource = resource
            .filter(|r| r.len() > RESOURCE_PREFIX.len() && r.starts_with(RESOURCE_PREFIX))
            .ok_or_else(|| {
                WorkloadIdentityError::config_invalid(format!(
                    "resource must start with {RESOURCE_PREFIX}"
                ))
            })?;
        let source = source
            .ok_or_else(|| WorkloadIdentityError::config_invalid("token_source is required"))?;
        match &source.0 {
            Kind::File { json_field, .. } if json_field.as_deref() == Some("") => {
                return Err(WorkloadIdentityError::config_invalid(
                    "token_source.json_field is required",
                ))
            }
            Kind::Env { name } if name.is_empty() => {
                return Err(WorkloadIdentityError::config_invalid(
                    "token_source.name is required",
                ))
            }
            _ => {}
        }
        Ok(Self {
            token_source: source.with_default_audience(&pool),
            pool,
            resource,
            scope: scope.filter(|s| !s.is_empty()),
            origin,
        })
    }

    /// The workload identity pool URN.
    pub fn pool(&self) -> &str {
        &self.pool
    }

    /// The API key URN.
    pub fn resource(&self) -> &str {
        &self.resource
    }

    /// Space-separated permissions the access token is narrowed to, if any.
    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }

    pub fn token_source(&self) -> &TokenSource {
        &self.token_source
    }

    /// Where the credentials came from, for the debug log.
    pub(crate) fn origin(&self) -> &str {
        &self.origin
    }

    /// Reads a WIF config file; a relative file source path is relative to the config's directory.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, WorkloadIdentityError> {
        let path = path.as_ref();
        let shown = path.display();
        let data = std::fs::read(path).map_err(|e| {
            let reason = match e.kind() {
                std::io::ErrorKind::NotFound => "no such file or directory",
                std::io::ErrorKind::PermissionDenied => "permission denied",
                _ => "unreadable",
            };
            WorkloadIdentityError::config_invalid(format!("cannot read {shown}: {reason}"))
        })?;
        let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let dir = absolute.parent().map(Path::to_path_buf);
        Self::parse(
            &data,
            dir.as_deref(),
            format!("WIF config {shown}"),
            &format!("{shown} is not valid JSON"),
        )
    }

    /// Parses a WIF config document; `base_dir` anchors a relative file source path. Platforms
    /// loading tenant configs should check pool and resource first.
    pub fn from_config(
        config: &str,
        base_dir: Option<&Path>,
    ) -> Result<Self, WorkloadIdentityError> {
        Self::parse(
            config.as_bytes(),
            base_dir,
            "WIF config object".into(),
            "the config is not valid JSON",
        )
    }

    /// Reads the file ELEVENLABS_WIF_CONFIG names; `None` when the variable is unset.
    pub fn from_env() -> Result<Option<Self>, WorkloadIdentityError> {
        super::env::var(CONFIG_ENV).map(Self::from_file).transpose()
    }

    fn parse(
        data: &[u8],
        base_dir: Option<&Path>,
        origin: String,
        not_json: &str,
    ) -> Result<Self, WorkloadIdentityError> {
        let value: Value = serde_json::from_slice(data)
            .map_err(|_| WorkloadIdentityError::config_invalid(not_json))?;
        let obj = value.as_object().ok_or_else(|| {
            WorkloadIdentityError::config_invalid("the config must be a JSON object")
        })?;
        reject_unknown(obj, TOP_LEVEL_FIELDS, "config")?;
        if obj.get("type").and_then(Value::as_str) != Some(CONFIG_TYPE) {
            return Err(WorkloadIdentityError::config_invalid(format!(
                "type must be {CONFIG_TYPE}"
            )));
        }
        if obj.get("version").and_then(Value::as_f64) != Some(1.0) {
            return Err(WorkloadIdentityError::config_invalid("version must be 1"));
        }
        let pool = string_field(obj, "pool", "", true)?;
        let resource = string_field(obj, "resource", "", true)?;
        let scope = string_field(obj, "scope", "", false)?;
        let source = obj
            .get("token_source")
            .and_then(Value::as_object)
            .ok_or_else(|| WorkloadIdentityError::config_invalid("token_source is required"))?;
        let source = source_from_config(source, base_dir)?;
        Self::new(pool, resource, scope, Some(source), origin)
    }
}

impl fmt::Debug for WorkloadIdentityCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "WorkloadIdentityCredentials {{ pool: {}, resource: {} }}",
            self.pool, self.resource
        )
    }
}

fn source_from_config(
    src: &Map<String, Value>,
    base_dir: Option<&Path>,
) -> Result<TokenSource, WorkloadIdentityError> {
    const P: &str = "token_source.";
    let kind = src.get("type").and_then(Value::as_str).unwrap_or_default();
    let allowed: &[&str] = match kind {
        "file" => &["type", "path", "format", "json_field"],
        "env" => &["type", "name"],
        "github_actions" | "gcp" | "aws" => &["type", "audience"],
        "azure" => &["type", "audience", "client_id"],
        _ => {
            return Err(WorkloadIdentityError::config_invalid(
                "token_source.type must be one of aws, azure, env, file, gcp, github_actions",
            ))
        }
    };
    reject_unknown(src, allowed, "token_source")?;
    let audience = string_field(src, "audience", P, false)?;
    let with_audience = |s: TokenSource| match &audience {
        Some(a) => s.audience(a.clone()),
        None => s,
    };
    Ok(match kind {
        "file" => {
            let path = PathBuf::from(string_field(src, "path", P, true)?.unwrap_or_default());
            let path = match base_dir {
                Some(dir) if !path.is_absolute() => dir.join(path),
                _ => path,
            };
            let format = string_field(src, "format", P, false)?;
            match format.as_deref() {
                None | Some("text") => {
                    string_field(src, "json_field", P, false)?;
                    TokenSource::file(path)
                }
                Some("json") => TokenSource::json_file(
                    path,
                    string_field(src, "json_field", P, true)?.unwrap_or_default(),
                ),
                Some(_) => {
                    return Err(WorkloadIdentityError::config_invalid(
                        "token_source.format must be text or json",
                    ))
                }
            }
        }
        "env" => TokenSource::env(string_field(src, "name", P, true)?.unwrap_or_default()),
        "github_actions" => with_audience(TokenSource::github_actions()),
        "gcp" => with_audience(TokenSource::gcp()),
        "azure" => {
            let source = with_audience(TokenSource::azure());
            match string_field(src, "client_id", P, false)? {
                Some(id) => source.client_id(id),
                None => source,
            }
        }
        _ => with_audience(TokenSource::aws()),
    })
}

fn reject_unknown(
    obj: &Map<String, Value>,
    allowed: &[&str],
    at: &str,
) -> Result<(), WorkloadIdentityError> {
    let mut unknown: Vec<&String> = obj
        .keys()
        .filter(|k| !allowed.contains(&k.as_str()))
        .collect();
    unknown.sort();
    match unknown.first() {
        Some(k) => Err(WorkloadIdentityError::config_invalid(format!(
            "unknown field {at}.{k}"
        ))),
        None => Ok(()),
    }
}

/// The field's string value; `None` when absent or JSON null and not required.
fn string_field(
    obj: &Map<String, Value>,
    key: &str,
    prefix: &str,
    required: bool,
) -> Result<Option<String>, WorkloadIdentityError> {
    match obj.get(key) {
        None | Some(Value::Null) if required => Err(WorkloadIdentityError::config_invalid(
            format!("{prefix}{key} is required"),
        )),
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if !s.is_empty() => Ok(Some(s.clone())),
        Some(_) => Err(WorkloadIdentityError::config_invalid(format!(
            "{prefix}{key} must be a non-empty string"
        ))),
    }
}

#[derive(Default)]
pub struct WorkloadIdentityCredentialsBuilder {
    pool: Option<String>,
    resource: Option<String>,
    scope: Option<String>,
    token_source: Option<TokenSource>,
}

impl WorkloadIdentityCredentialsBuilder {
    /// The workload identity pool URN, `urn:elevenlabs-xi:workload_identity_federation:<id>`.
    pub fn pool(mut self, pool: impl Into<String>) -> Self {
        self.pool = Some(pool.into());
        self
    }

    /// The API key URN, `urn:elevenlabs-xi:api_key:<id>`.
    pub fn resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    /// Narrows the access token to some of the key's permissions, separated by spaces.
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
        self
    }

    pub fn token_source(mut self, source: TokenSource) -> Self {
        self.token_source = Some(source);
        self
    }

    pub fn build(self) -> Result<WorkloadIdentityCredentials, WorkloadIdentityError> {
        WorkloadIdentityCredentials::new(
            self.pool,
            self.resource,
            self.scope,
            self.token_source,
            "argument".into(),
        )
    }
}
