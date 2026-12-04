//! What the catalog decides for a call: which service a name is, the URL a path goes to (only
//! ever on the service's own origin), the headers that carry the key, and keeping the key out
//! of whatever comes back.

use super::model::{Auth, CATALOG, Service};

/// The service called `id`.
pub fn find(id: &str) -> Option<&'static Service> {
    CATALOG.iter().find(|service| service.id == id)
}

/// The URL a call to `path` goes to on `base` (the service's origin, or a stand-in's in
/// tests), with `query` pairs encoded; refused unless it stays on that origin.
pub fn target(base: &str, path: &str, query: &[(String, String)]) -> Result<String, String> {
    let plain = path.starts_with('/')
        && !path.starts_with("//")
        && path.len() <= 2048
        && !path.contains("..")
        && !path.contains('\\')
        && !path.contains('?')
        && !path.contains('#')
        && !path.contains('@')
        && !path.chars().any(|c| c.is_control() || c.is_whitespace());
    if !plain {
        return Err(format!(
            "{path:?} is not a path on this service: it starts with / and has no .., ?, #, @, \\ or spaces (put query parameters in query)"
        ));
    }
    let origin = reqwest::Url::parse(base).map_err(|e| e.to_string())?;
    let mut url = reqwest::Url::parse(&format!("{}{path}", base.trim_end_matches('/')))
        .map_err(|e| e.to_string())?;
    if !query.is_empty() {
        let mut pairs = url.query_pairs_mut();
        for (key, value) in query {
            pairs.append_pair(key, value);
        }
    }
    if url.origin() != origin.origin() {
        return Err(format!("{path:?} leaves the service"));
    }
    Ok(url.to_string())
}

/// The headers a call carries: the service's own, then its key where the service takes it.
pub fn headers(service: &Service, key: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = service
        .headers
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    out.push(("user-agent".into(), "devagotchi-hub".into()));
    match service.auth {
        Auth::Bearer => out.push(("authorization".into(), format!("Bearer {key}"))),
        Auth::Raw => out.push(("authorization".into(), key.to_string())),
        Auth::Prefixed(prefix) => out.push(("authorization".into(), format!("{prefix}{key}"))),
        Auth::Header(name) => out.push((name.to_string(), key.to_string())),
    }
    out
}

/// `text` with every copy of `key` taken out: a service that echoes the request (or an
/// error that quotes it) never hands the key to the agent.
pub fn redact(text: &str, key: &str) -> String {
    if key.len() < 4 {
        return text.to_string();
    }
    text.replace(key, "[redacted]")
}

/// What a stored key is shown as: its last four characters, never more.
pub fn hint(key: &str) -> String {
    let tail: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("…{tail}")
}
