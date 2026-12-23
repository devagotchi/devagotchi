//! Ops: what the hub records about itself and reports to its operator: the audit chain of
//! every routed call, first-party analytics, AgenticFF's statistics from ClickHouse
//! (structure-cleanup S4, `.ai/patterns/layout.md`), what each person's AI calls cost in
//! tokens (token economy TOK6), and the daily telemetry report (`telemetry`).
//!
//! # Owns
//!
//! In the hub's Postgres: `audit_entries` (migration 0027, the hash chain, `audit`);
//! `analytics_events`, `analytics_views` and `analytics_daily` (migration 0009,
//! `analytics`); `analytics_usage` (migration 0055, each tenant's calls a day and a tool at a
//! time, `analytics::store`); `analytics_settings` (the ClickHouse connection set on `/admin`, kept
//! through the account store, `analytics_settings`). The `hub_settings` table (every other
//! setting of `/admin`) is `crate::settings`'. `telemetry_*` (migration 0051) is `telemetry`'s.
//! Board events reach ClickHouse through
//! AgenticFF's own outbox (`devagotchi_agenticff::clickhouse`, re-exported by `warehouse`).
//!
//! # Serves
//!
//! - `/healthz`: whether the audit chain verifies, and the ClickHouse export's state.
//! - `/api/v1/projects/{project}/stats`: a board's statistics from ClickHouse (`warehouse`).
//! - The numbers the operator reads on `/operator/analytics` and `/operator/analytics.csv`
//!   (`crate::tenancy::web::analytics`), counted by `crate::ops::web::counted`.
//! - The usage it meters (`analytics::store`, `analytics_usage`) is read by the operator on
//!   `/operator/usage` and through `tenancy_usage_get` (`crate::tenancy::operator`).
//! - `/api/v1/ops/insights` (`ops_insights_get`, `insights:read`): visits, sign-up milestones and
//!   usage for Cloud Admin › Activity, held to the display rules (`analytics::display`).
//! - `devagotchi hub analytics-resend`: every board event marked to be sent again.
//! - The typed API ([`http::ENDPOINTS`]): `/api/v1/ops/tokens`, `/api/v1/ops/tool-lists` and
//!   `/api/v1/ops/calls/{seq}`, a signed-in person's own calls and what they cost, read from
//!   this hub's memory of its newest calls (`audit::details`), for the UI's `/ops/tokens`;
//!   `/api/v1/ops/dev-stats` and `/api/v1/ops/diagnostics` (`diagnostics`), for `/ops/calls`.
//! - The MCP tool `diagnostics_get`: a person's diagnostics bundles (`diagnostics::mcp`).
//! - `/admin/telemetry`, and `POST /api/v1/telemetry/reports` on a hub that receives
//!   (`telemetry`), with its hourly pass.
//!
//! # Settings
//!
//! - ClickHouse (URL, database, user, password): `/admin` → AgenticFF (`crate::settings::web::admin`).
//! - `analytics.retention_days`: `/admin` → Visits (`crate::config::live`, saved in
//!   `hub_settings`, migration 0034, by `crate::settings::store`). `analytics.enabled` is set at deploy.
//!
//! # Depends on
//!
//! `crate::store`, `crate::accounts` (tenants' milestones and the sealed ClickHouse password),
//! `crate::agenticff` (the boards whose events are exported), `crate::config`.

pub mod analytics;
pub mod analytics_settings;
pub mod audit;
pub mod diagnostics;
pub(crate) mod health;
pub mod http;
pub mod model;
pub mod observe;
pub mod service;
pub mod telemetry;
pub mod warehouse;

#[cfg(test)]
mod tests;
pub(crate) mod web;
