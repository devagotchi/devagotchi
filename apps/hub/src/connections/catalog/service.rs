//! What the catalog decides for a call: which service a name is, and the headers that carry the
//! key. Where the call may go is `crate::engine::outbound`'s.

use super::model::{Auth, CATALOG, Service};

/// The service called `id`.
pub fn find(id: &str) -> Option<&'static Service> {
    CATALOG.iter().find(|service| service.id == id)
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
