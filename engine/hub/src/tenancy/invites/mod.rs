//! Invite codes (POA&M 87; ADR 0020): the operator makes a code in Cloud Admin › Sign-ups ›
//! Invites, single or multi use, live for some days, giving a plan or an early-adopter grant; a
//! person signs up with it (typed, or from its link) and is let in at once, whatever the sign-up
//! rule, closed and early access included.
//!
//! # Owns
//!
//! `tenancy_invites` and `tenancy_invite_uses` (migration 0071): each code's hash, its limits and
//! what it gives; who used it.
//!
//! # Serves
//!
//! `tenancy_invites_list`, `tenancy_invite_make`, `tenancy_invite_revoke` (`http.rs`), for Cloud
//! Admin; `store::redeem_in` for the sign-up (`identity::accounts::signup`).
//!
//! # Depends on
//!
//! `crate::identity::accounts` (the home tenant's chain, the code's alphabet), `crate::authz`,
//! `crate::site` (the plans), `crate::tenancy::access` (how a plan is held).

pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
