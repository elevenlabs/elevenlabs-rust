//! URL rules shared by the sources, the exchange and the request path.

use reqwest::Url;

use super::error::WorkloadIdentityError;

/// localhost or a loopback IP literal; never resolves a name.
pub(crate) fn is_loopback(host: &str) -> bool {
    let h = host.trim_start_matches('[').trim_end_matches(']');
    h.eq_ignore_ascii_case("localhost")
        || h.parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

/// https, ws mapped to http and wss to https; plain http only on loopback.
pub(crate) fn is_https_or_loopback(url: &Url) -> bool {
    match url.scheme() {
        "https" | "wss" => true,
        "http" | "ws" => url.host_str().is_some_and(is_loopback),
        _ => false,
    }
}

pub(crate) fn require_https_or_loopback(
    raw: &str,
    what: &str,
) -> Result<Url, WorkloadIdentityError> {
    match Url::parse(raw) {
        Ok(url) if url.host_str().is_some() && is_https_or_loopback(&url) => Ok(url),
        _ => Err(WorkloadIdentityError::config_invalid(format!(
            "{what} must be https (plain http only on loopback)"
        ))),
    }
}

/// Scheme, host and port, with ws and wss counted as http and https.
pub(crate) fn origin(url: &Url) -> Option<(&'static str, String, u16)> {
    let scheme = match url.scheme() {
        "https" | "wss" => "https",
        "http" | "ws" => "http",
        _ => return None,
    };
    let host = url.host_str()?.to_ascii_lowercase();
    let port = url
        .port()
        .unwrap_or(if scheme == "https" { 443 } else { 80 });
    Some((scheme, host, port))
}
