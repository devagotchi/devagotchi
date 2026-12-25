//! Outbound: what every call the hub makes with somebody's key obeys. It goes to the host it is
//! for and nowhere else, and the key never comes back in what the hub shows.
//!
//! # Owns
//!
//! No table.
//!
//! # Serves
//!
//! The domains that call an outside service with a key: `crate::connections` (a customer's) and
//! `crate::ops::providers` (the service's own).
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `reqwest`'s URL parser, for the origin check.

mod service;

#[cfg(test)]
mod tests;

pub use service::{hint, redact, target};
