//! The operator console: running a hosted hub as a service, in the UI's
//! `apps/web/src/routes/(cloud)/cloud/` (increment 377).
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
//! `tenancy_role_link_make` and `tenancy_role_remove` for an operator alone; adding a customer
//! directly is its sub-domain `provision` (POA&M 325), one customer's page, their suspension and
//! the staff's notes about them its sub-domain `customer` (POA&M 51 and 77).
//!
//! # Settings
//!
//! None: sign-up's mode and the plans are the site's (`early_access`, `plans`).
//!
//! # Depends on
//!
//! `tenancy::operator` (each tenant's view), `tenancy::access` (letting in, grants),
//! `tenancy::web::roles` (who is staff), `identity::accounts` (role holders and their names).

pub mod customer;
pub mod http;
pub mod model;
pub mod provision;
mod service;

#[cfg(test)]
mod tests;
