//! The service at a glance, for its staff (operator, 2026-12-12: "true friendly UI that allows us
//! to see overview of devagotchi as a commercially offered product"): what is set up and what is
//! not (sign-in providers, mail, who gets in, plans and prices, staff) and how it runs (the build
//! that is live, the database's tenant isolation). The console's Overview draws its setup
//! checklist and health from it (`apps/web/src/routes/(cloud)/cloud/overview/`).
//!
//! # Owns
//!
//! Nothing stored: every fact is read where it lives, at the moment it is asked.
//!
//! # Serves
//!
//! `tenancy_service_get` (`http.rs`), to the hub's staff.
//!
//! # Depends on
//!
//! Sign-in (`identity::web::passkeys`: providers, mail), the live settings and the site cell
//! (who gets in, plans), roles (`identity::accounts::roles`).

pub mod http;
pub mod model;

#[cfg(test)]
mod tests;
