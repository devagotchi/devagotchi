//! Which fields each kind of account is asked (POA&M 325; the operator, 2026-12-25: no hardcoding,
//! the established commercial process): a declarative account profile, as Keycloak's declarative
//! User Profile, Clerk's sign-up fields and Auth0's custom sign-up fields keep one. For every
//! customer, the customers of each plan, and staff, each of the first name, the last name, the
//! username, the email and the age attestation is required, asked (optional) or not asked; the
//! email and the username are locked as required, and staff are asked no age. The defaults are
//! today's rule, so a hub nobody changed asks what it always asked.
//!
//! Every path that asks a person's fields reads [`service`]'s one rule
//! (`Accounts::fields_for`): sign-up and an invite (`identity::accounts::signup`), the profile gate
//! and the profile page (`Accounts::missing`, `Accounts::complete`, `identity::profile::http`),
//! Cloud Admin › Customers › Add a customer (`identity::accounts::welcome`) and the claim's
//! master account (staff).
//!
//! # Owns
//!
//! `auth_profile_fields` (migration 0081): only what staff set on top of what the code declares
//! ([`model`]), hub-wide as `hub_settings` is; each change on the home tenant's chain
//! (`identity.fields_changed`).
//!
//! # Serves
//!
//! `identity_fields_get` (`service:read`) and `identity_fields_set` (`settings:manage`), listed in
//! identity's endpoints: Cloud Admin › Settings › Sign-up fields
//! (`apps/web/src/routes/(cloud)/cloud/settings/fields/`).
//!
//! # Settings
//!
//! It is one: set on its own page, never in the config file (a table of cells, not one value of
//! the `/admin` cards; ADR 0022 point 3's one save path, audit event and permission all hold).
//!
//! # Depends on
//!
//! `identity::accounts` (the store, the home tenant's chain, an account's space and plan),
//! `crate::identity::authz` (the gate, who is staff), `crate::site` (the plans).

pub mod http;
pub mod model;
pub mod service;
mod store;

#[cfg(test)]
mod tests;
