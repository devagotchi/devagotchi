//! Updates: the hub's own updates as the operator sees and steers them from Cloud Admin ›
//! Settings › Updates ([the plan](../../../../../.ai/deployment/plans/operator-controlled-updates.md),
//! ADR 0010). The host's updater (`deploy/compose/update.sh`) does the updating; the hub and it
//! share one folder and nothing else.
//!
//! # Owns
//!
//! Nothing in Postgres. In the shared control folder: `wish.json` (the operator's choices, written
//! whole and renamed into place); it reads `status.json`, which the updater writes. In the hub's
//! state directory: `updates-alerted.json`, the newest outcome and backup it alerted about, so a
//! restart does not alert again (`store.rs`).
//!
//! # Serves
//!
//! - `/api/v1/updates`, `/api/v1/updates/set`, `/api/v1/updates/act` (`http.rs`): read with
//!   `service:read`, changed with `service:manage`, each change on the home tenant's audit chain.
//! - An operator alert when the updater reports a rollback, a failure or a failed backup: in
//!   `/healthz`'s `operator_alerts` while it is the newest, and pushed once to the people who run
//!   the hub (its owner, and accounts whose roles include `service:manage`). The hub reads the
//!   report every minute (`alerts::service::watch`, started by `serve`).
//!
//! # Settings
//!
//! The control folder, deploy-time: `DEVAGOTCHI_UPDATES_DIR`, else `/var/lib/devagotchi-updates`
//! (the compose install's bind mount), read when the hub starts and used while it is a folder.
//! Absent, updates are managed elsewhere and the screen says so.
//!
//! # Depends on
//!
//! `crate::identity::authz` and the Cloud Admin helpers (`tenancy::console::http`, `tenancy::web::roles`)
//! for who may read and change; `crate::identity::accounts` for the audit chain and who runs the
//! hub; `crate::clients::notify::push` for the alert's push.

pub mod alerts;
pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
