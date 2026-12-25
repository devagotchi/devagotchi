//! A tenant's own domain's two records (cloud-edition C15): the TXT that proves the domain is
//! the space's and the address that points it at the service. Checked in DNS as the world
//! sees it, and set at the domain's DNS provider through the space's own connection to it
//! (the connections gateway, tenant-scoped, the space's own key; never the service's provider),
//! with the same adapters the service's own names use (`crate::deployment::dns::zone`).
//!
//! # Owns
//!
//! Nothing: the records are the provider's.
//!
//! # Serves
//!
//! `service::check` and `service::set`, to `super::service`.
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `super::lookup` (DNS), `crate::deployment::dns::zone` (the adapters), `crate::deployment::dns::plan` (what an address
//! record should become).

pub mod service;
