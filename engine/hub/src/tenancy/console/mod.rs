//! The operator console: running a hosted hub as a service, in the UI's
//! `ui/src/routes/(app)/tenancy/` (increment 377).
//!
//! # Owns
//!
//! No table of its own: it reads and changes what `tenancy::access` (who is in, on which plan)
//! and `identity::accounts::roles` (who is on the staff) keep.
//!
//! # Serves
//!
//! Its typed endpoints (`http.rs`, listed with the operator's in one `tenancy` client):
//! `tenancy_console_get` for the hub's staff, and `tenancy_admit`, `tenancy_plan_set`,
//! `tenancy_role_link_make` and `tenancy_role_remove` for an operator alone.
//!
//! # Settings
//!
//! None: sign-up's mode and the plans are the site's (`early_access`, `plans`).
//!
//! # Depends on
//!
//! `tenancy::operator` (each tenant's view), `tenancy::access` (letting in, grants),
//! `tenancy::web::roles` (who is staff), `identity::accounts` (role holders and their names).

pub mod http;
pub mod model;
mod service;

#[cfg(test)]
mod tests;
