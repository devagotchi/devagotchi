//! One customer in Cloud Admin (POA&M 51 and 77; the operator console plan's Customers detail):
//! Customers › A customer, reached from each row of Customers › Accounts. Who they are and whether
//! they can sign in yet, their space's addresses, their plan and how it came to be, their use of
//! its limits, their machines and AI apps, the invite they came in by, the staff's notes, and what
//! happened in their space, newest first. Staff suspend and resume their space here; their plan is
//! changed with the console's `tenancy_plan_set`, their welcome sent again with
//! `tenancy_welcome_send` (`provision`).
//!
//! A suspended space signs nobody in, answers no address and runs nothing: `tenancy_tenants`
//! says since when (`disabled_at`), and each of its accounts that was on is switched off with it
//! and marked `suspended`, so every sign-in, session, token and key of theirs is refused where the
//! hub already refuses a switched-off account, and its hosts answer as nobody's
//! (`tenancy::hosts::store::live_tenant_of`). Resuming switches exactly those accounts back on.
//! The hub's own space and a space holding its owner are never suspended, nor a staff member's
//! own.
//!
//! # Owns
//!
//! No table of its own: a space's `disabled_at` (`tenancy_tenants`) and its accounts' `suspended`
//! (`auth_accounts`, migration 0080); the staff's notes are its sub-domain `notes`.
//!
//! # Serves
//!
//! `tenancy_customer_get` (`customers:read`), `tenancy_suspend` and `tenancy_resume`
//! (`customers:manage`), from the hub's own pages (`http.rs`, listed with the operator's in one
//! `tenancy` client); every change a step on the space's chain and the hub's.
//!
//! # Settings
//!
//! None: the plans and their limits are the site's (`plans`).
//!
//! # Depends on
//!
//! `tenancy::operator` (the space's view), `tenancy::access` (the plan it holds), `tenancy::invites`
//! (the invite it came by), `identity::accounts` (its accounts, chain and AI apps),
//! `machines::link` (its machines), `crate::identity::authz` (the gate).

pub mod http;
pub mod model;
pub mod notes;
mod service;
mod store;

#[cfg(test)]
mod tests;
