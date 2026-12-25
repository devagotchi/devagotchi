//! A tenant's address, what a request's host is, and the words the address page says.

use serde::Deserialize;

/// What made a host a tenant's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKind {
    /// The friendly random name every new tenant gets.
    Random,
    /// The username a paid tenant picks (C13).
    Username,
    /// The tenant's own domain (C15).
    Custom,
}

impl HostKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Username => "username",
            Self::Custom => "custom",
        }
    }

    /// The kind a stored row names (migration 0053 allows only these three).
    pub fn parse(kind: &str) -> Self {
        match kind {
            "random" => Self::Random,
            "username" => Self::Username,
            _ => Self::Custom,
        }
    }
}

/// Whether a plan whose `usernames` limit is `cap` lets its space hold a username address: ADR
/// 0027's `address.kinds` holding `username`, read from that limit until `entitlements` answers
/// it. A plan that leaves the limit out gives one, as a hub with no plans does.
pub fn username_included(cap: crate::site::Cap) -> bool {
    !matches!(cap, crate::site::Cap::AtMost(0))
}

/// The labels no space may take as its username on this hub, whatever its site's word list says:
/// every part's name (`site`, `app`, `auth`, `mcp`, `api`, `ops`), so a space's address never
/// reads as a part of the service, and every label of every suffix (`hub`, `example` and `com`
/// for `hub.example.com`), so `hub.hub.example.com` is nobody's.
pub fn kept_labels(suffixes: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = crate::deployment::hosts::Part::ALL
        .iter()
        .map(|part| part.as_str().to_string())
        .collect();
    for label in suffixes.iter().flat_map(|suffix| suffix.split('.')) {
        if !label.is_empty() && !kept.iter().any(|held| held == label) {
            kept.push(label.to_string());
        }
    }
    kept
}

/// A request's host as the hub reads it: lowercase, without its port, brackets or trailing
/// dot; `None` when it is not a host name or an address.
pub fn normalize(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let host = match raw.strip_prefix('[') {
        Some(bracketed) => bracketed.split(']').next()?,
        None => match raw.rsplit_once(':') {
            Some((host, port))
                if !host.contains(':') && port.bytes().all(|b| b.is_ascii_digit()) =>
            {
                host
            }
            _ => raw,
        },
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let fine = !host.is_empty()
        && host.len() <= 253
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b':'));
    fine.then_some(host)
}

/// The host a token's resource names: `<scheme>://<host>` or `<scheme>://<host>/mcp`.
pub fn resource_host(resource: &str) -> Option<String> {
    let rest = resource
        .strip_prefix("https://")
        .or_else(|| resource.strip_prefix("http://"))?;
    let authority = rest.strip_suffix("/mcp").unwrap_or(rest);
    if authority.contains('/') {
        return None;
    }
    normalize(authority)
}

/// The resources a credential may be for on a host reached at `base` (`https://<host>`): the
/// host, or its `/mcp`.
pub fn resources_at(base: &str) -> [String; 2] {
    let base = base.trim_end_matches('/');
    [base.to_string(), format!("{base}/mcp")]
}

/// Whether a credential for `resource` may be used at `base` (`https://<host>`): it is the host
/// or its `/mcp` ([`resources_at`]), this machine's loopback names counted as one (`localhost`,
/// `127.0.0.1`, `::1`, in the same scheme and port). A command line signed in at one reaches the
/// hub at another, and no other machine can use either; every other name is its own (ADR 0011).
pub fn resource_at(base: &str, resource: &str) -> bool {
    let resource = resource.trim_end_matches('/');
    if resources_at(base).iter().any(|at| at == resource) {
        return true;
    }
    let place = |url: &str| -> Option<(String, Option<u16>, String, bool)> {
        let uri = url.parse::<http::Uri>().ok()?;
        let host = uri.host()?.trim_start_matches('[').trim_end_matches(']');
        let loopback = host.eq_ignore_ascii_case("localhost")
            || host
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback());
        let path = uri.path().trim_end_matches('/').to_string();
        Some((
            uri.scheme_str()?.to_string(),
            uri.port_u16(),
            path,
            loopback,
        ))
    };
    match (place(base), place(resource)) {
        (Some((scheme, port, base_path, true)), Some((at_scheme, at_port, path, true))) => {
            scheme == at_scheme
                && port == at_port
                && base_path.is_empty()
                && (path.is_empty() || path == "/mcp")
        }
        _ => false,
    }
}

/// The words of a person's address page (`tenancy/web/address.rs`, `content/messages.json`
/// `address`). Inline markup where it says so; `{plans}` is where the plans are.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddressCopy {
    pub title: String,
    /// Over the addresses an AI app connects to (inline markup).
    pub intro: String,
    pub username_title: String,
    /// What a username is (inline markup).
    pub username_intro: String,
    pub username_label: String,
    /// Before the list of suffixes a username may be taken on.
    pub username_suffix: String,
    pub username_button: String,
    /// The plan gives no username: `{plans}`.
    pub paid: String,
    /// Over a refusal: the name is reserved, blocked, taken, or not a name.
    pub refused_title: String,
    /// A post from another site: nothing changed.
    pub not_from_here: String,
}
