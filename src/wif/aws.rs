//! AWS source: STS GetWebIdentityToken signed with SigV4, without the AWS SDK.

use hmac::{Hmac, Mac};
use reqwest::Url;
use sha2::{Digest, Sha256};

use super::env::{var as env, var_or};
use super::error::WorkloadIdentityError;
use super::sources::{read_at_most, send, SourceHttp, MAX_SOURCE_TOKEN_BYTES};
use super::urls::{is_https_or_loopback, is_loopback};

const IMDS_DEFAULT: &str = "http://169.254.169.254/";
const ECS_RELATIVE_HOST: &str = "169.254.170.2";
const STS_DURATION_SECONDS: &str = "300";
const CONTAINER_TOKEN_FILE_ENV: &str = "AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE";
const FORM_TYPE: &str = "application/x-www-form-urlencoded; charset=utf-8";
const CONTAINER_HOSTS: &[&str] = &["169.254.170.2", "169.254.170.23", "[fd00:ec2::23]"];
const WHERE: &str = "aws source";

pub(crate) struct Credentials {
    pub access_key_id: String,
    pub secret_access_key: String,
    pub session_token: Option<String>,
}

pub(crate) async fn fetch(
    http: &SourceHttp,
    audience: &str,
) -> Result<String, WorkloadIdentityError> {
    reject_irsa()?;
    let mut imds = Imds::new(&http.metadata)?;
    let region = match env("AWS_REGION").or_else(|| env("AWS_DEFAULT_REGION")) {
        Some(r) => r,
        None => imds.get("meta-data/placement/region").await?,
    };
    let credentials = credentials(&http.metadata, &mut imds).await?;
    let endpoint = var_or(
        "AWS_ENDPOINT_URL_STS",
        &format!("https://sts.{region}.amazonaws.com"),
    );
    let url = Url::parse(&endpoint)
        .ok()
        .filter(|u| u.host_str().is_some() && is_https_or_loopback(u))
        .ok_or_else(|| {
            WorkloadIdentityError::source_misconfigured(
                "AWS_ENDPOINT_URL_STS must be https (plain http only on loopback)",
            )
        })?;
    // sign() signs an empty query, so a query here would only produce a signature STS rejects.
    if url.query().is_some() {
        return Err(WorkloadIdentityError::source_misconfigured(
            "AWS_ENDPOINT_URL_STS must not have a query",
        ));
    }
    let body = form(&[
        ("Action", "GetWebIdentityToken"),
        ("Version", "2011-06-15"),
        ("Audience.member.1", audience),
        ("SigningAlgorithm", "RS256"),
        ("DurationSeconds", STS_DURATION_SECONDS),
    ]);
    let mut request = http.internet.post(url.clone()).body(body.clone());
    for (name, value) in sign(
        &url,
        body.as_bytes(),
        &credentials,
        &region,
        std::time::SystemTime::now(),
    ) {
        request = request.header(name, value);
    }
    web_identity_token(&send(request, WHERE, "STS").await?)
}

/// An IRSA pod with no other credentials would sign as the node's instance role instead.
pub(crate) fn reject_irsa() -> Result<(), WorkloadIdentityError> {
    let has_other = (env("AWS_ACCESS_KEY_ID").is_some() && env("AWS_SECRET_ACCESS_KEY").is_some())
        || env("AWS_CONTAINER_CREDENTIALS_FULL_URI").is_some()
        || env("AWS_CONTAINER_CREDENTIALS_RELATIVE_URI").is_some();
    if env("AWS_WEB_IDENTITY_TOKEN_FILE").is_some() && !has_other {
        return Err(WorkloadIdentityError::source_misconfigured(
            "AWS_WEB_IDENTITY_TOKEN_FILE is set: IRSA is not supported by the aws source; use a file source on that token file",
        ));
    }
    Ok(())
}

fn form(pairs: &[(&str, &str)]) -> String {
    let mut url = Url::parse("http://form.invalid/").expect("a constant URL parses");
    url.query_pairs_mut().extend_pairs(pairs);
    url.query().unwrap_or_default().to_string()
}

/// The first non-empty WebIdentityToken element of an STS answer.
pub(crate) fn web_identity_token(answer: &[u8]) -> Result<String, WorkloadIdentityError> {
    let xml = String::from_utf8_lossy(answer);
    if !xml.trim_start().starts_with('<') {
        return Err(WorkloadIdentityError::source_unavailable(
            "STS response is not XML",
        ));
    }
    let open = "WebIdentityToken>";
    xml.match_indices(open)
        .filter_map(|(i, _)| {
            let start = i + open.len();
            // Only an opening tag counts: `<…WebIdentityToken>`, not `</…WebIdentityToken>`.
            let tag_start = xml[..i].rfind('<')?;
            let tag = &xml[tag_start..i];
            if tag.starts_with("</") || tag.contains(char::is_whitespace) {
                return None;
            }
            let end = xml[start..].find('<')? + start;
            Some(xml[start..end].trim().to_string()).filter(|t| !t.is_empty())
        })
        .next()
        .ok_or_else(|| {
            WorkloadIdentityError::source_unavailable("STS response has no WebIdentityToken")
        })
}

/// EC2 instance metadata, IMDSv2 only; the session token is fetched on first use.
struct Imds<'a> {
    http: &'a reqwest::Client,
    base: String,
    token: Option<String>,
}

impl<'a> Imds<'a> {
    fn new(http: &'a reqwest::Client) -> Result<Self, WorkloadIdentityError> {
        let base = var_or("AWS_EC2_METADATA_SERVICE_ENDPOINT", IMDS_DEFAULT);
        let base = format!("{}/latest/", base.trim_end_matches('/'));
        if Url::parse(&base)
            .ok()
            .and_then(|u| u.host_str().map(str::len))
            .unwrap_or(0)
            == 0
        {
            return Err(WorkloadIdentityError::source_misconfigured(
                "AWS_EC2_METADATA_SERVICE_ENDPOINT is not a URL",
            ));
        }
        Ok(Self {
            http,
            base,
            token: None,
        })
    }

    async fn get(&mut self, path: &str) -> Result<String, WorkloadIdentityError> {
        if self.token.is_none() {
            let request = self
                .http
                .put(format!("{}api/token", self.base))
                .header("X-aws-ec2-metadata-token-ttl-seconds", "300");
            let token = send(request, WHERE, "IMDS session token request").await?;
            self.token = Some(String::from_utf8_lossy(&token).into_owned());
        }
        let request = self.http.get(format!("{}{path}", self.base)).header(
            "X-aws-ec2-metadata-token",
            self.token.as_deref().unwrap_or_default(),
        );
        let body = send(request, WHERE, &format!("IMDS {path}")).await?;
        Ok(String::from_utf8_lossy(&body).trim().to_string())
    }
}

async fn credentials(
    http: &reqwest::Client,
    imds: &mut Imds<'_>,
) -> Result<Credentials, WorkloadIdentityError> {
    if let (Some(id), Some(secret)) = (env("AWS_ACCESS_KEY_ID"), env("AWS_SECRET_ACCESS_KEY")) {
        return Ok(Credentials {
            access_key_id: id,
            secret_access_key: secret,
            session_token: env("AWS_SESSION_TOKEN"),
        });
    }
    let full = env("AWS_CONTAINER_CREDENTIALS_FULL_URI");
    let relative = env("AWS_CONTAINER_CREDENTIALS_RELATIVE_URI");
    if full.is_some() || relative.is_some() {
        let url = match full {
            Some(full) => require_container_uri(&full)?,
            None => container_relative_url(&relative.unwrap_or_default())?,
        };
        let authorization = container_authorization()?;
        let mut request = http.get(url);
        if let Some(token) = authorization {
            request = request.header("Authorization", token);
        }
        let body = send(request, WHERE, "ECS credentials endpoint").await?;
        return parse_credentials(&body, "ECS credentials");
    }
    let roles = imds.get("meta-data/iam/security-credentials/").await?;
    let role = roles.lines().next().unwrap_or_default().trim().to_string();
    if role.is_empty() {
        return Err(WorkloadIdentityError::source_unavailable(
            "IMDS lists no instance role",
        ));
    }
    let text = imds
        .get(&format!("meta-data/iam/security-credentials/{role}"))
        .await?;
    parse_credentials(text.as_bytes(), "IMDS credentials")
}

/// The AWS SDKs' rule for a full container credentials URI: https, or http to loopback or to the
/// ECS and EKS Pod Identity agent addresses, so the authorization token never crosses a network in clear.
pub(crate) fn require_container_uri(uri: &str) -> Result<Url, WorkloadIdentityError> {
    Url::parse(uri)
        .ok()
        .filter(|u| match u.scheme() {
            "https" => u.host_str().is_some(),
            "http" => u
                .host_str()
                .is_some_and(|h| is_loopback(h) || CONTAINER_HOSTS.contains(&h)),
            _ => false,
        })
        .ok_or_else(|| {
            WorkloadIdentityError::source_misconfigured(
                "AWS_CONTAINER_CREDENTIALS_FULL_URI must be https, loopback, or an ECS or EKS container address",
            )
        })
}

/// The ECS agent URL for a relative URI, which must be a path: anything else could move the host.
pub(crate) fn container_relative_url(relative: &str) -> Result<Url, WorkloadIdentityError> {
    let fail = || {
        WorkloadIdentityError::source_misconfigured(
            "AWS_CONTAINER_CREDENTIALS_RELATIVE_URI must be a path starting with /",
        )
    };
    if !relative.starts_with('/') {
        return Err(fail());
    }
    let url = Url::parse(&format!("http://{ECS_RELATIVE_HOST}{relative}")).map_err(|_| fail())?;
    if url.host_str() != Some(ECS_RELATIVE_HOST)
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(fail());
    }
    Ok(url)
}

/// Reads AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE (EKS Pod Identity) first, as the AWS SDKs do.
fn container_authorization() -> Result<Option<String>, WorkloadIdentityError> {
    let Some(file) = env(CONTAINER_TOKEN_FILE_ENV) else {
        return Ok(env("AWS_CONTAINER_AUTHORIZATION_TOKEN"));
    };
    let data = read_at_most(std::path::Path::new(&file), MAX_SOURCE_TOKEN_BYTES).map_err(|e| {
        let reason = match e.kind() {
            std::io::ErrorKind::NotFound => "no such file or directory",
            std::io::ErrorKind::PermissionDenied => "permission denied",
            _ => "unreadable",
        };
        WorkloadIdentityError::source_unavailable(format!(
            "{CONTAINER_TOKEN_FILE_ENV} {file}: {reason}"
        ))
    })?;
    if data.len() > MAX_SOURCE_TOKEN_BYTES {
        return Err(WorkloadIdentityError::source_unavailable(format!(
            "{CONTAINER_TOKEN_FILE_ENV} is over 16 KB"
        )));
    }
    let token = String::from_utf8_lossy(&data).trim().to_string();
    if token.is_empty() {
        return Err(WorkloadIdentityError::source_unavailable(format!(
            "{CONTAINER_TOKEN_FILE_ENV} is empty"
        )));
    }
    Ok(Some(token))
}

fn parse_credentials(body: &[u8], where_: &str) -> Result<Credentials, WorkloadIdentityError> {
    let malformed =
        || WorkloadIdentityError::source_unavailable(format!("{where_} response is malformed"));
    let v: serde_json::Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let field = |k: &str| {
        v.get(k)
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    Ok(Credentials {
        access_key_id: field("AccessKeyId").ok_or_else(malformed)?,
        secret_access_key: field("SecretAccessKey").ok_or_else(malformed)?,
        session_token: field("Token"),
    })
}

/// SigV4 headers for a form POST; uses wall-clock time, never the WIF test clock.
pub(crate) fn sign(
    url: &Url,
    body: &[u8],
    c: &Credentials,
    region: &str,
    at: std::time::SystemTime,
) -> Vec<(String, String)> {
    let amz_date = amz_date(at);
    let date = &amz_date[..8];
    // The Host header reqwest sends: the port only when it is not the scheme's default.
    let host = match url.port() {
        Some(port) => format!("{}:{port}", url.host_str().unwrap_or_default()),
        None => url.host_str().unwrap_or_default().to_string(),
    };
    let mut headers: Vec<(String, String)> = vec![
        ("content-type".into(), FORM_TYPE.into()),
        ("host".into(), host),
        ("x-amz-date".into(), amz_date.clone()),
    ];
    if let Some(token) = &c.session_token {
        headers.push(("x-amz-security-token".into(), token.clone()));
    }
    headers.sort();
    let signed = headers
        .iter()
        .map(|(n, _)| n.as_str())
        .collect::<Vec<_>>()
        .join(";");
    let canonical_headers: String = headers
        .iter()
        .map(|(n, v)| {
            format!(
                "{n}:{}\n",
                v.split_whitespace().collect::<Vec<_>>().join(" ")
            )
        })
        .collect();
    let path = if url.path().is_empty() {
        "/"
    } else {
        url.path()
    };
    let canonical_request = [
        "POST",
        path,
        "",
        &canonical_headers,
        &signed,
        &hex(&Sha256::digest(body)),
    ]
    .join("\n");
    let scope = format!("{date}/{region}/sts/aws4_request");
    let string_to_sign = [
        "AWS4-HMAC-SHA256",
        &amz_date,
        &scope,
        &hex(&Sha256::digest(canonical_request.as_bytes())),
    ]
    .join("\n");
    let mut key = format!("AWS4{}", c.secret_access_key).into_bytes();
    for part in [date, region, "sts", "aws4_request"] {
        key = hmac(&key, part.as_bytes());
    }
    let signature = hex(&hmac(&key, string_to_sign.as_bytes()));
    headers.retain(|(n, _)| n != "host"); // reqwest sets the same value itself.
    headers.push((
        "authorization".into(),
        format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed}, Signature={signature}",
            c.access_key_id
        ),
    ));
    headers
}

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `YYYYMMDDTHHMMSSZ` in UTC.
pub(crate) fn amz_date(t: std::time::SystemTime) -> String {
    chrono::DateTime::<chrono::Utc>::from(t)
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}
