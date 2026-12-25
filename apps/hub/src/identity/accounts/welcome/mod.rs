//! A customer staff add (POA&M 325; the operator, 2026-12-25: "he provisions accounts the way he
//! chooses, by invite or directly"): Cloud Admin › Customers › Add a customer makes their account
//! and their space at once, and a one-time welcome link lets them in.
//!
//! Adding a customer is an invite made for their one address and taken on their behalf, in one
//! transaction ([`Accounts::provision`]): the invite kept and its use spent (so Sign-ups › Invites
//! lists it as used by them), their space made on its plan and let in, its grant and offers kept,
//! the friendly address it proposes given where the plan includes one, their account in it with
//! their email, first and last name (no username, password or age attestation: they give those
//! themselves), the address as their sign-in, the welcome link, the funnel's `made` (`provisioned`)
//! and `account.provisioned` on the home tenant's chain. An address that has an account already is
//! refused (`email_taken`) and nothing is made.
//!
//! The welcome link is a one-time link (`auth_links`, purpose `welcome`): 256 random bits kept as
//! their SHA-256, live for the days staff chose (the invite's own), spent once. It answers what it
//! gives ([`Accounts::welcome`]) and sets the account's first password under its address, held to
//! the rules every new password is ([`Accounts::welcome_set`]); the profile gate then asks the
//! username and the age attestation, as of every customer (`signup::Accounts::missing`). A link of
//! an account that has its password already is spent in effect: it answers `invalid_link`.
//!
//! # Owns
//!
//! No table of its own: the account's columns (`auth_accounts`), its password (`auth_passwords`)
//! and its links (`auth_links`), which the accounts keep.
//!
//! # Serves
//!
//! `Accounts::provision` and `Accounts::welcome_again` (a fresh link superseding the unused one,
//! from a customer's page) for Cloud Admin (`tenancy::console`), and `Accounts::welcome` and
//! `Accounts::welcome_set` for the welcome page (`identity::onboarding::welcome`).
//!
//! # Settings
//!
//! None: the shortest password is the accounts' (`passwords.min_length`).
//!
//! # Depends on
//!
//! `identity::accounts` (accounts, sign-ins, links, the chain), `tenancy::invites` (the invite and
//! its offers and address), `tenancy::access` (the plan), `ops::analytics::funnel`.

mod service;
mod store;
#[cfg(test)]
mod tests;
