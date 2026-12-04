//! The hub's typed API: every domain's endpoints, gathered in one list.
//!
//! - **Owns:** the list itself, one line per domain, in the order the domains are ported.
//! - **Serves:** `devtool/api-codegen`, which writes the UI's typed client from it
//!   (`ui/src/api/generated/`).
//! - **Depends on:** each domain's `http::ENDPOINTS`, declared beside its handlers.
//!
//! A domain's endpoints are added here when it gains its typed API, never by another route.

use devagotchi_contracts::Endpoint;

/// Each domain whose endpoints the UI calls: its name (the generated file's name) and its
/// endpoints.
pub fn domains() -> Vec<(&'static str, &'static [Endpoint])> {
    vec![
        ("client_catalog", crate::client_catalog::http::ENDPOINTS),
        ("identity", crate::identity::http::ENDPOINTS),
        ("ops", crate::ops::http::ENDPOINTS),
        ("machines", crate::machines::http::ENDPOINTS),
        ("connections", crate::connections::http::ENDPOINTS),
        ("knowledge", crate::knowledge::http::ENDPOINTS),
    ]
}

/// The wire types of each domain whose model is in this crate, by the domain's name, for
/// `devtool/api-codegen` (its `src/domains.rs`).
pub mod models {
    pub use crate::connections::model as connections;
    pub use crate::identity::model as identity;
    pub use crate::knowledge::model as knowledge;
    pub use crate::machines::model as machines;
    pub use crate::ops::model as ops;
}

/// Every endpoint, across the domains.
pub fn endpoints() -> impl Iterator<Item = &'static Endpoint> {
    domains()
        .into_iter()
        .flat_map(|(_, endpoints)| endpoints.iter())
}

#[cfg(test)]
mod tests;
