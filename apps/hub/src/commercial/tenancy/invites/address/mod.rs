//! The friendly address an invite proposes for the space it makes (POA&M 322; the operator,
//! 2026-12-24: "provision them as a customer and generate a frienly url"). Cloud Admin's invite
//! form proposes one from who the invite is for (a person's name or a company's, else their
//! email), checked free as staff type and changed if they like; the invite's message and the
//! accept page show it whole (`https://grace-hopper.hub.example.com`); accepting gives the space
//! that label as its username address on the hub's first name, beside its random one, in the
//! transaction that accepts it. A label taken meanwhile, or a plan that no longer includes one,
//! leaves the space its random address, and says so. The plan decides which kinds of address a
//! space may hold (ADR 0027's `address.kinds`, read from its `usernames` limit until
//! `entitlements` answers it): a plan with a random address only offers none.
//!
//! # Owns
//!
//! No table of its own: the label is `tenancy_invites.address` (migration 0079, the invites'
//! store), and the address given is a `tenancy_hosts` row of kind `username` (`tenancy::hosts`).
//!
//! # Serves
//!
//! - `tenancy_invite_address` (`http.rs`): the address for the form, proposed or as typed, its
//!   state and its words; staff with `invites:manage`.
//! - For the invites: the label an invite is made with, held to every rule
//!   (`Accounts::invite_address_checked`), the whole address it says
//!   (`Accounts::invite_address_url`), and whether its space would get it now
//!   (`Accounts::invite_address_now`, for the accept page).
//! - For the sign-up and an invite taken into an account: the address given in their transaction
//!   (`Accounts::invited_address_in`), on the space's chain (`tenant.address_given`,
//!   `tenant.address_kept`).
//!
//! # Settings
//!
//! `tenancy.domains` (deploy-time, `crate::engine::config::tenancy`): the first is the name a friendly
//! address goes on; none, or a hub with one owner, and no address is offered. The plans
//! (Cloud Admin › Plans, `site.json`): which include one.
//!
//! # Depends on
//!
//! `crate::commercial::tenancy::hosts` (the labels, the store), `crate::identity::names` (the label's shape,
//! the site's word list), `crate::identity::accounts` (the store, the chain), `crate::site`
//! (the plans).

pub mod http;
pub mod model;
pub mod service;

#[cfg(test)]
mod tests;
