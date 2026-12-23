//! Levels: how far diagnostics are turned up (`.ai/ops/patterns/measurement.md`, the diagnostic
//! levels; platform-foundations F2), each shown in Cloud Admin › Service › Diagnostics with who
//! turned it on and when it ends.
//!
//! - **Level 1, the service** (`observe.service`, an ops flag, `settings:manage` through
//!   `flags_set`): the export to the telemetry provider in use, sampled traces (`observe::export`).
//! - **Level 2, one account** (at most 24 hours): the person for themselves (`/ops/calls`'
//!   switch, `ops_dev_stats_set`) or staff with `support:access` for a customer
//!   (`observe_advanced_set`): that account's calls log at debug in every process they reach, and
//!   every one of its requests' traces is kept whole (`observe::traces`). Nobody else's.
//! - **Level 3, the whole hub** (at most 1 hour, `service:manage`, `observe_debug_set`): every
//!   call at debug, every trace kept.
//!
//! Every change is a step on the home tenant's chain (`observe.advanced_on`, `_off`,
//! `observe.debug_on`, `_off`), and on the customer's own chain for their level 2. Turning one off
//! early is allowed; each ends by itself.
//!
//! # Owns
//!
//! `observe_levels` (migration 0074): each window with who turned it on, when it ends, and who
//! turned it off early; kept 90 days after it ends. In memory, the windows open (`service::Levels`,
//! held by `ops::diagnostics::Diagnostics`), read again every 10 seconds by every process.
//!
//! # Serves
//!
//! `observe_levels_get`, `observe_advanced_set`, `observe_debug_set` (`http`); the flags
//! `observe.screens` (release: the Service pages) and `observe.service` (`model::FLAGS`).
//!
//! # Depends on
//!
//! The store, the home tenant's chain (`identity::accounts::tenants`), `crate::authz` (the gate),
//! `crate::flags`, `devagotchi_diagnostics::trace` (where the log reads the levels).

pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
