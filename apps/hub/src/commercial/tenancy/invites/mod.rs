//! Invite codes (POA&M 87; ADR 0020): the operator makes a code in Cloud Admin › Sign-ups ›
//! Invites, single or multi use, live for some days, giving a plan or an early-adopter grant; a
//! person signs up with it (typed, or from its link) and is let in at once, whatever the sign-up
//! rule, closed and early access included.
//!
//! # Owns
//!
//! `tenancy_invites` and `tenancy_invite_uses` (migrations 0071, 0077, 0079): each code's hash, its
//! limits and what it gives (its plan, grant, note, offers and the friendly address it proposes);
//! who used it.
//!
//! # Serves
//!
//! `tenancy_invites_list`, `tenancy_invite_make`, `tenancy_invite_preview`,
//! `tenancy_invite_revoke` (`http.rs`), for Cloud Admin, and `tenancy_invite_address`
//! (`address`, POA&M 322); `store::redeem_in` for the sign-up (`identity::accounts::signup`); and
//! `service::drawn`, `store::insert_in` and `store::taken_by` for a customer staff add, whose
//! invite is made and taken on their behalf (`identity::accounts::welcome`, POA&M 325).
//!
//! # Depends on
//!
//! `crate::identity::accounts` (the home tenant's chain, the code's alphabet), `crate::identity::authz`,
//! `crate::site` (the plans), `crate::commercial::tenancy::access` (how a plan is held).

pub mod address;
pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
