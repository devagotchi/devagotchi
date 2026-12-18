//! Authorization (platform-foundations D4, D5; R1, R2): every permission the hub checks as
//! `domain:action`, roles as named sets of them, and grants of a role to an account, until a time
//! or for good. Checked in one place in the hub (`Authz::can`, from memory) and in Postgres
//! (`devagotchi.authz_can`, for row-level security), the owner holding every permission.
//!
//! # Owns
//!
//! In the hub's Postgres: `authz_roles`, `authz_role_permissions` and `authz_grants` (migration
//! 0064, which moved 0056's staff roles in: an operator is an Admin, staff Read-only), and the
//! function `devagotchi.authz_can(permission)`, which answers for the account a transaction acts
//! as (`devagotchi.account`).
//!
//! # Serves
//!
//! - `Authz`: `can`, `grant`, `revoke`, `grants`, and the same check in Postgres.
//! - The built-in roles (`model::BUILTIN`): Admin, Billing, Support, Operations, Read-only,
//!   synced from the code at every start (`serve`).
//!
//! # Settings
//!
//! None: roles and grants are kept from Cloud Admin (R4).
//!
//! # Depends on
//!
//! The store (SeaQuery over its driver) and the accounts it grants to.

pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
