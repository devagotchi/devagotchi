//! Traces: each request's trace collected while it runs (`service::Recorder`, a layer of the hub's
//! subscriber) and kept as its diagnostic level says (`.ai/ops/patterns/measurement.md` rule 7: every
//! error and every slow request, every request of an account at level 2 and every one while the hub
//! is at level 3, and a sample of the rest, `otel.sample`, 10% unless set), for Cloud Admin ›
//! Service › A request: its spans as a waterfall (the request, its MCP tool call, each query by its
//! operation and table, each outside call by its host, a machine's hops) and its log lines in order,
//! scrubbed as the log is. Never an argument, a statement or anything typed; the account and space
//! by id only.
//!
//! # Owns
//!
//! `observe_traces` (migration 0074): kept 3 days, at most 20,000, pruned every 10 minutes. In
//! memory, each running request's draft, in its root span (at most 400 spans and 400 lines).
//!
//! # Serves
//!
//! `observe_request_get` (`http`); `service::Recorder` to `observe::service::start`;
//! `service::note`, `failed`, `outside` and `hops` to the owners of what they record (the session
//! check, the MCP dispatcher, `providers::vendor`).
//!
//! # Depends on
//!
//! `tracing-subscriber`'s registry (each span's extensions), `devagotchi_diagnostics` (the log's
//! scrubbed line, the level-2 list), `devagotchi_store::metrics` (a statement's operation and table),
//! the store.

pub mod http;
pub mod model;
pub mod service;
pub mod store;
