//! Errors: every refused or failed request and MCP tool call, recorded where it happened (the
//! request layer, the MCP dispatcher) with its code, domain, route template or tool, status and
//! request id, for Cloud Admin › Service › Errors: by code over time, newest first, and a search by
//! request id. The counter `devagotchi.errors` (the audit chain's refusals) is measured beside it.
//!
//! # Owns
//!
//! `observe_errors` (migration 0074): kept 14 days, at most 200,000, pruned every 10 minutes. The
//! account and space by id only; never the request's arguments or path.
//!
//! # Serves
//!
//! `observe_errors_get` (`http`); `service::record` to the request layer and the MCP dispatcher.
//!
//! # Depends on
//!
//! The store; `observe::http::may_open` (whose requests the reader may open).

pub mod http;
pub mod model;
pub mod service;
pub mod store;
