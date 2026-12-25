//! The hub's typed API: every domain's endpoints, gathered in one list.
//!
//! - **Owns:** the list itself, one line per domain, in the order the domains are ported.
//! - **Serves:** `devtool/api-codegen`, which writes the UI's typed client from it
//!   (`ui/src/api/generated/`), with who may call each endpoint ([`needs`], the access matrix's
//!   decision), the permissions and the flags the UI is given ([`permissions`], [`ui_flags`]),
//!   and holds each endpoint that is also an MCP tool to that tool's input schema
//!   ([`tool_inputs`]).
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
        ("observe", crate::ops::observe::http::ENDPOINTS),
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
        ("site", crate::site::manage::http::ENDPOINTS),
        ("flags", crate::flags::http::ENDPOINTS),
        ("database", crate::database::http::ENDPOINTS),
    ]
}

/// The wire types of each domain whose model is in this crate, by the domain's name, for
/// `devtool/api-codegen` (its `src/domains.rs`).
pub mod models {
    pub use crate::agenticff::model as agenticff;
    pub use crate::authz::model as authz;
    /// The roles screen's types (`authz::roles`).
    pub use crate::authz::roles::model as authz_roles;
    pub use crate::connections::model as connections;
    pub use crate::content::editor::model as content_editor;
    pub use crate::content::model as content;
    pub use crate::database::model as database;
    /// A domain understood, which the DNS domain's typed API serves (`dns::domain`).
    pub use crate::dns::domain::model as dns_domain;
    pub use crate::dns::model as dns;
    pub use crate::events::model as events;
    pub use crate::feedback::model as feedback;
    /// Cloud Admin › Requests' types, which feedback's typed API serves (`feedback::requests`).
    pub use crate::feedback::requests::model as feedback_requests;
    pub use crate::flags::model as flags;
    pub use crate::hosts::model as hosts;
    /// The one answer's types (`identity::answer`), which identity's typed API serves.
    pub use crate::identity::answer::model as identity_answer;
    pub use crate::identity::model as identity;
    pub use crate::input::model as input;
    pub use crate::knowledge::model as knowledge;
    pub use crate::machines::model as machines;
    pub use crate::notify::mail::model as notify_mail;
    pub use crate::notify::mail::records::model as notify_mail_records;
    pub use crate::notify::model as notify;
    /// Activity's types, which ops' typed API serves (`ops::analytics::display`).
    pub use crate::ops::analytics::display::model as insights;
    pub use crate::ops::model as ops;
    /// Cloud Admin › Service's types, which `ops::observe`'s sub-domains serve.
    pub use crate::ops::observe::errors::model as observe_errors;
    pub use crate::ops::observe::levels::model as observe_levels;
    pub use crate::ops::observe::measure::model as observe_measure;
    pub use crate::ops::observe::traces::model as observe_traces;
    /// Installs' types, which ops' typed API serves (`ops::telemetry::installs`).
    pub use crate::ops::telemetry::installs::model as installs;
    /// The daily report's types, the install's id among them (`ops::telemetry`).
    pub use crate::ops::telemetry::model as telemetry;
    pub use crate::providers::model as providers;
    pub use crate::settings::model as settings;
    /// Cloud Admin › Site's types (`site::manage`).
    pub use crate::site::manage::model as site;
    pub use crate::tenancy::operator::model as tenancy;
    pub use crate::updates::model as updates;
}

/// Every endpoint, across the domains.
pub fn endpoints() -> impl Iterator<Item = &'static Endpoint> {
    domains()
        .into_iter()
        .flat_map(|(_, endpoints)| endpoints.iter())
}

/// Who may call the endpoint named `endpoint`, as the access matrix decides it
/// (`authz::matrix`): `anyone`, `account`, `key`, or the permission staff need
/// (`customers:read`). `None` for one with no decision, which the matrix's proof refuses.
pub fn needs(endpoint: &str) -> Option<&'static str> {
    crate::authz::matrix::model::row_of(endpoint).map(|row| row.who.as_str())
}

/// Every permission the engine checks, `domain:action`, in the roles screen's order.
pub fn permissions() -> impl Iterator<Item = &'static str> {
    crate::authz::model::Permission::ALL
        .into_iter()
        .map(crate::authz::model::Permission::as_str)
}

/// Each flag the UI is given (`Flag::ui`): its key and its kind (`release` or `ops`), by key.
pub fn ui_flags() -> Vec<(&'static str, &'static str)> {
    let mut flags: Vec<(&'static str, &'static str)> = crate::flags::model::registry()
        .filter(|flag| flag.ui)
        .map(|flag| {
            let kind = match flag.kind {
                crate::flags::model::Kind::Release { .. } => "release",
                crate::flags::model::Kind::Ops => "ops",
            };
            (flag.key, kind)
        })
        .collect();
    flags.sort_unstable();
    flags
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
