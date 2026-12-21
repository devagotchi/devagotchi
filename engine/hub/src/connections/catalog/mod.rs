//! The catalog of outside services agents and apps call through the hub (plan
//! `.ai/areas/hub-connections/connections-gateway.md`): the part that needs no store. Which services, where
//! a request may go, how the key is attached, and keeping the key out of whatever comes back.
//! The hub keeps each tenant's keys sealed (`connector_keys`) and makes the calls
//! (`super::service`).
//!
//! A call reaches only its service's own host: the path is checked before the URL is built,
//! and the built URL's origin is checked again after, so nothing an agent passes can send the
//! key elsewhere.
//!
//! # Owns
//!
//! No table: the services are data in this crate ([`model::CATALOG`]).
//!
//! # Serves
//!
//! The connections domain, which offers these services and calls them.
//!
//! # Depends on
//!
//! `reqwest`'s URL parser, for the origin check.

mod model;
mod service;

#[cfg(test)]
mod tests;

pub use model::{CATALOG, METHODS, Service};
pub use service::{find, headers, hint, redact, target};
