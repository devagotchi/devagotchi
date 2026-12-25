//! Feedback: a person tells the hub's owner, and through the default address the project, what
//! works and what does not (Desktop Commander's `give_feedback_to_desktop_commander`; parity
//! A9; decision D5 in `.ai/agenticff/plans/agenticff-factory-flow.md`; plan
//! `.ai/ops/archive/telemetry-and-feedback.md` T7).
//!
//! The hub sends nothing. The page shows a summary the person reads and edits, and its button
//! opens the owner's address with their words: a new GitHub issue by default, an email, or a
//! web form. Their own browser does the sending.
//!
//! A visitor of the site who is not signed in asks the service's staff for help on its Talk to an
//! expert page instead: that request is kept, listed in Cloud Admin and answered there
//! (`requests`, POA&M 317).
//!
//! # Owns
//!
//! Its setting, `feedback.address`, kept with the others of `/admin` (`hub_settings`,
//! `crate::engine::config::live`); and the visitors' requests (`requests`: `feedback_requests`,
//! `feedback_request_sources`, migration 0076).
//!
//! # Serves
//!
//! - `feedback_get` (`http`), for the page `/feedback` (`apps/web/src/routes/(space)/feedback/`).
//! - The MCP tool `give_feedback` (`mcp`): the same action, for the person's AI.
//! - `requests`: the site's Talk to an expert form's requests, and Cloud Admin › Requests'
//!   `feedback_requests_list`, `feedback_request_answer` and `feedback_request_close`.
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
pub mod requests;
pub mod service;
#[cfg(test)]
mod tests;
