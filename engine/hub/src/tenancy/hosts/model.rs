//! A tenant's address, and what a request's host is.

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

/// The label and the suffix of `host` when it is one label under one of `domains`.
pub fn under<'a>(host: &'a str, domains: &'a [String]) -> Option<(&'a str, &'a str)> {
    domains.iter().find_map(|domain| {
        let label = host.strip_suffix(domain.as_str())?.strip_suffix('.')?;
        (!label.is_empty() && !label.contains('.')).then_some((label, domain.as_str()))
    })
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
