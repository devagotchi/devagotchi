//! The one answer (ADR 0027 point 2): `identity_session_get`, what the UI renders its shells,
//! navigation and pages from. For the browser's caller, on this hub: who they are, what they may
//! do (`crate::identity::authz`), what is on for them (`crate::ops::flags`, each flag the UI is given) and what
//! their plan includes (the entitlements, empty until 0027-e). The root layout reads it once and
//! again when the account's stream says `access.changed` (`crate::engine::events`); the engine checks
//! every permission, flag and entitlement again on every call.
//!
//! # Owns
//!
//! Nothing stored: each part is read from its owner as it is asked.
//!
//! # Serves
//!
//! `identity_session_get` (`http.rs`), to anyone (signed out is an answer, not a refusal).
//!
//! # Depends on
//!
//! The session (`web::routes::who`), the accounts (the built-in account, the profile gate),
//! `crate::identity::authz` (staff, the permissions held), `crate::ops::flags` (`flags::http::for_ui`) and the
//! settings' owner (`settings::web::owner`).

pub mod http;
pub mod model;

#[cfg(test)]
mod tests;
