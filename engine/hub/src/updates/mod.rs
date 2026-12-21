//! Updates: the hub's own updates as the operator sees and steers them from Cloud Admin ›
//! Settings › Updates ([the plan](../../../../.ai/areas/deploy/operator-controlled-updates.md),
//! ADR 0010). The host's updater (`deploy/compose/update.sh`) does the updating; the hub and it
//! share one folder and nothing else.
//!
//! # Owns
//!
//! Nothing in Postgres. In the shared control folder: `wish.json` (the operator's choices, written
//! whole and renamed into place); it reads `status.json`, which the updater writes.
//!
//! # Serves
//!
//! - `/api/v1/updates`, `/api/v1/updates/set`, `/api/v1/updates/act` (`http.rs`).
//! - An operator alert when the updater reports a rollback, a failure or a failed backup.
//!
//! # Settings
//!
//! The control folder: `DEVAGOTCHI_UPDATES_DIR`, else `/var/lib/devagotchi-updates` when it
//! exists. Absent, updates are managed elsewhere and the screen says so.

pub mod http;
pub mod model;
