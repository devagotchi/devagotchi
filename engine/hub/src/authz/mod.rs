//! Authorization (platform-foundations D4, D5; R1 to R4): every permission the hub checks as
//! `domain:action`, roles as named sets of them (built in, and the service's own), and grants of
//! a role to an account, until a time or for good. Checked in one place in the hub
//! (`Authz::can`, from memory; over HTTP `http::allowed`) and in Postgres
//! (`devagotchi.authz_can`, for row-level security), the owner holding every permission. Which
//! endpoint needs which permission is decided in `matrix/` and, for every built-in role, proven
//! by `tests/proof.rs` and written out as `docs/roles-and-permissions.md`.
//!
//! # Owns
//!
//! In the hub's Postgres: `authz_roles`, `authz_role_permissions` and `authz_grants` (migration
//! 0064, which moved 0056's staff roles in: an operator is an Admin, staff Read-only),
//! `auth_role_links` (one-time links that give Admin or Read-only), and the
//! function `devagotchi.authz_can(permission)`, which answers for the account a transaction acts
//! as (`devagotchi.account`). Every change is a step on the home tenant's chain
//! (`authz.granted`, `authz.revoked`, `authz.role_made`, `authz.role_changed`,
//! `authz.role_deleted`).
//!
//! # Serves
//!
//! - `Authz`: `can`, `holds`, `covers`, `grant`, `revoke`, `grants`, `roles`, `make_role`,
//!   `edit_role`, `delete_role`, and the same check in Postgres.
//! - `http`: the gate every Cloud Admin endpoint passes (`allowed`, `can`, `holds`, `on_staff`,
//!   `staff`, `runner`, `acting`).
//! - `links/`: one-time role links and the Operator/Staff aliases of Admin and Read-only.
//! - `roles/` (`/api/v1/authz/roles…`) and `staff/` (`/api/v1/authz/staff`, `grant`, `revoke`):
//!   Cloud Admin › Customers › Roles and Staff.
//! - The built-in roles (`model::BUILTIN`): Admin, Billing, Support, Operations, Read-only,
//!   synced from the code at every start (`serve`). `support:act-as` is defined for R5 and held
//!   by none of them.
//!
//! # Settings
//!
//! None: roles and grants are kept from Cloud Admin.
//!
//! # Depends on
//!
//! The store (SeaQuery over its driver), the accounts it grants to, and the home tenant's chain
//! (`identity::accounts::tenants`).

pub mod http;
pub mod links;
pub mod matrix;
pub mod model;
pub mod roles;
pub mod service;
pub mod staff;
pub mod store;

#[cfg(test)]
mod tests;
