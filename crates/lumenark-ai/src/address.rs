//! Addresses of AI servers, and whether they belong to this computer.

use std::net::IpAddr;

/// Whether this address belongs to the computer that the app runs on. An address that cannot be
/// read could be anywhere.
pub(crate) fn is_on_this_computer(endpoint: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(endpoint) else {
        return false;
    };
    let host = url.host_str().unwrap_or_default();
    let address = host.trim_matches(['[', ']']).parse::<IpAddr>();
    host == "localhost" || address.is_ok_and(|address| address.is_loopback())
}

/// Scheme, host, and port, like `https://api.mistral.ai`. Everything with the same origin belongs
/// to the same server.
pub(crate) fn origin(endpoint: &str) -> Option<String> {
    let url = reqwest::Url::parse(endpoint).ok()?;
    let is_web = matches!(url.scheme(), "http" | "https") && url.has_host();
    is_web.then(|| url.origin().ascii_serialization())
}
