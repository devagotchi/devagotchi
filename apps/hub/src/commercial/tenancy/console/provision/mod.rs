//! Adding a customer directly (POA&M 325; the operator, 2026-12-25: "he provisions accounts the
//! way he chooses, by invite or directly"): Cloud Admin › Customers › Add a customer. Staff type
//! the person's email and names and choose what an invite to them would give (the plan, an
//! early-adopter grant, the team's note, up to three offers, the friendly address for their space)
//! and how many days their welcome link lives; the hub makes their account and space at once, as
//! that invite taken on their behalf (`identity::accounts::welcome`), and the welcome, with its
//! link, is emailed to them when the hub sends mail, else shown once for staff to hand over.
//!
//! # Owns
//!
//! No table of its own: the invite is `tenancy::invites`', the account, its sign-in and its welcome
//! link `identity::accounts`'.
//!
//! # Serves
//!
//! `tenancy_customer_form` and `tenancy_customer_make` (`http.rs`, listed with the operator's in
//! one `tenancy` client), and `tenancy_welcome_send` (their welcome again, a fresh link, from a
//! customer's page), each for staff holding `customers:manage`, from the hub's own pages.
//!
//! # Settings
//!
//! None: the plans and the team's words are the site's (`plans`, `early_access.invite`).
//!
//! # Depends on
//!
//! `identity::accounts::welcome` (the provisioning), `tenancy::invites` (what an invite gives and
//! says), `crate::identity::authz` (the gate), `crate::clients::notify::mail` (the welcome emailed).

pub mod http;
pub mod model;
mod service;

#[cfg(test)]
mod tests;
