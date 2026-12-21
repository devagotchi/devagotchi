//! Feedback: a person tells the hub's owner, and through the default address the project, what
//! works and what does not (Desktop Commander's `give_feedback_to_desktop_commander`; parity
//! A9; decision D5 in `.ai/areas/hub-agenticff/agenticff-factory-flow.md`; plan
//! `.ai/archive/hub-feedback/telemetry-and-feedback.md` T7).
//!
//! The hub sends nothing. The page shows a summary the person reads and edits, and its button
//! opens the owner's address with their words: a new GitHub issue by default, an email, or a
//! web form. Their own browser does the sending.
//!
//! # Owns
//!
//! Nothing in Postgres but its setting, `feedback.address`, kept with the others of `/admin`
//! (`hub_settings`, `crate::config::live`).
//!
//! # Serves
//!
//! - `feedback_get` (`http`), for the page `/feedback` (`ui/src/routes/(app)/feedback/`).
//! - The MCP tool `give_feedback` (`mcp`): the same action, for the person's AI.
//!
//! # Settings
//!
//! `feedback.address` on `/admin` → Data and signals → Feedback: an `https://` address or
//! `mailto:` one. Empty: the site's `links.issues` with `/new`.
//!
//! # Depends on
//!
//! `crate::ops::audit` (the person's own calls), `crate::machines::devices` (each machine's
//! platform), `crate::ops::telemetry::model::declared_tools` (the tool names a summary may
//! name), `crate::site` (the product's name and its issues page).

pub mod http;
pub mod mcp;
pub mod model;
pub mod service;
#[cfg(test)]
mod tests;
