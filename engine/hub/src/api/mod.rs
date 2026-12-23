//! The hub's typed API: every domain's endpoints, gathered in one list.
//!
//! - **Owns:** the list itself, one line per domain, in the order the domains are ported.
//! - **Serves:** `devtool/api-codegen`, which writes the UI's typed client from it
//!   (`ui/src/api/generated/`), and holds each endpoint that is also an MCP tool to that
//!   tool's input schema ([`tool_inputs`]).
//! - **Depends on:** each domain's `http::ENDPOINTS`, declared beside its handlers; the MCP
//!   tool list (`crate::mcp`).
//!
//! A domain's endpoints are added here when it gains its typed API, never by another route.

use std::collections::BTreeMap;

use devagotchi_contracts::Endpoint;
use serde_json::{Map, Value};

/// Each domain whose endpoints the UI calls: its name (the generated file's name) and its
/// endpoints.
pub fn domains() -> Vec<(&'static str, &'static [Endpoint])> {
    vec![
        ("client_catalog", crate::client_catalog::http::ENDPOINTS),
        ("identity", crate::identity::http::ENDPOINTS),
        ("ops", crate::ops::http::ENDPOINTS),
        ("machines", crate::machines::http::ENDPOINTS),
        ("connections", crate::connections::http::ENDPOINTS),
        ("providers", crate::providers::http::ENDPOINTS),
        ("settings", crate::settings::http::ENDPOINTS),
        ("notify", crate::notify::http::ENDPOINTS),
        ("agenticff", crate::agenticff::app::http::ENDPOINTS),
        ("updates", crate::updates::http::ENDPOINTS),
        ("dns", crate::dns::http::ENDPOINTS),
        ("hosts", crate::hosts::http::ENDPOINTS),
        ("knowledge", crate::knowledge::http::ENDPOINTS),
        ("input", crate::input::http::ENDPOINTS),
        ("feedback", crate::feedback::http::ENDPOINTS),
        ("tenancy", crate::tenancy::operator::http::ENDPOINTS),
        ("events", crate::events::http::ENDPOINTS),
        ("authz", crate::authz::http::ENDPOINTS),
        ("content", crate::content::http::ENDPOINTS),
        ("flags", crate::flags::http::ENDPOINTS),
    ]
}

/// The wire types of each domain whose model is in this crate, by the domain's name, for
/// `devtool/api-codegen` (its `src/domains.rs`).
pub mod models {
    pub use crate::agenticff::model as agenticff;
    pub use crate::authz::model as authz;
    pub use crate::connections::model as connections;
    pub use crate::content::editor::model as content_editor;
    pub use crate::content::model as content;
    pub use crate::dns::model as dns;
    pub use crate::events::model as events;
    pub use crate::feedback::model as feedback;
    pub use crate::flags::model as flags;
    pub use crate::hosts::model as hosts;
    pub use crate::identity::model as identity;
    pub use crate::input::model as input;
    pub use crate::knowledge::model as knowledge;
    pub use crate::machines::model as machines;
    pub use crate::notify::model as notify;
    pub use crate::ops::model as ops;
    /// Installs' types, which ops' typed API serves (`ops::telemetry::installs`).
    pub use crate::ops::telemetry::installs::model as installs;
    /// The daily report's types, the install's id among them (`ops::telemetry`).
    pub use crate::ops::telemetry::model as telemetry;
    pub use crate::providers::model as providers;
    pub use crate::settings::model as settings;
    pub use crate::tenancy::operator::model as tenancy;
    pub use crate::updates::model as updates;
}

/// Every endpoint, across the domains.
pub fn endpoints() -> impl Iterator<Item = &'static Endpoint> {
    domains()
        .into_iter()
        .flat_map(|(_, endpoints)| endpoints.iter())
}

/// Every MCP tool the hub serves, by name, with its input schema as `tools/list` sends it:
/// what `devtool/api-codegen` holds an endpoint that is also a tool to.
pub fn tool_inputs() -> BTreeMap<String, Map<String, Value>> {
    crate::mcp::Hub::router()
        .list_all()
        .into_iter()
        .map(|tool| (tool.name.to_string(), tool.input_schema.as_ref().clone()))
        .collect()
}

#[cfg(test)]
mod tests;
