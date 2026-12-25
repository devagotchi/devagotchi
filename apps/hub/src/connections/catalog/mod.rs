//! The catalog of outside services agents and apps call through the hub (plan
//! `.ai/connections/plans/connections-gateway.md`): the part that needs no store. Which services, and
//! how the key is attached. The hub keeps each tenant's keys sealed (`connector_keys`) and makes the calls
//! (`super::service`).
//!
//! A call reaches only its service's own host, and the key is taken out of what comes back
//! (`crate::engine::outbound`).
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
//! Nothing.

mod model;
mod service;

#[cfg(test)]
mod tests;

pub use model::{CATALOG, METHODS, Service};
pub use service::{find, headers};
