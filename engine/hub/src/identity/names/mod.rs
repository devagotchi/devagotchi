//! Names (the cloud plan's decision 5): what a hub calls a tenant, an account and a person, never
//! their email. Today, the friendly random name a new tenant gets as its address
//! (`quiet-falcon-17`, tenant addresses C12) and the rule every address label keeps. Usernames
//! (one namespace across suffixes), reserved names, display names and their moderation are C13.
//!
//! # Owns
//!
//! Nothing stored: the words a random name is made of, and the label rule.
//!
//! # Serves
//!
//! `random_name` and `valid_label`, for `crate::tenancy::hosts`.
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! Nothing.

pub mod model;
#[cfg(test)]
mod tests;

pub use model::{random_name, valid_label};
