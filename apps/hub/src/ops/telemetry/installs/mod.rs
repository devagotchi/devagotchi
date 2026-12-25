//! Installs: what the self-managed installs report, read on the hub that receives them
//! (`telemetry.receive`, the project's own) for Cloud Admin › Installation › Installs (POA&M 62;
//! docs/product.md intent 5: "I need to be able to get stats on deployed instances that are
//! self-managed").
//!
//! # Owns
//!
//! Nothing: it reads `telemetry_received` (`super::store`).
//!
//! # Serves
//!
//! `GET /api/v1/ops/installs` (`http::OPS_INSTALLS_GET`, in ops' typed API): how many installs,
//! active in the last day, week and month, new ones, their machines and boards, by build,
//! channel, platform and edition, over time, the tools they call and the errors they meet, and
//! one row an install. Only what the reports carry, never anything personal.
//!
//! # Settings
//!
//! None: a hub that does not receive answers with `receiving: false`.
//!
//! # Depends on
//!
//! `super::model` (the report), `super::store`, `crate::identity::authz::http::allowed` (the permission
//! check, `service:read`).

pub mod http;
pub mod model;
pub mod service;
