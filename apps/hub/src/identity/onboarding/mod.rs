//! The first accounts (ADR 0020; POA&M 87): the claim page's typed API (the built-in account's
//! password, then the person's own master account), the sign-up page's (every account, with an
//! invite code or by the sign-up rule), the built-in account as Cloud Admin shows it, and the
//! one-time offer to make the same login on the suite's other products (ADR 0006), a fresh claim
//! link by email to the install's owner address (`claim_mail`), and the welcome page of a customer
//! staff added (`welcome`, POA&M 325). The accounts and their rules
//! are `identity::accounts::{claim, builtin, signup}`; invites are `tenancy::invites`'.

pub mod claim_mail;
pub mod http;
pub mod model;
pub mod propagation;
pub mod reset;
pub mod service;
pub mod signup;
pub mod welcome;

#[cfg(test)]
mod tests;
