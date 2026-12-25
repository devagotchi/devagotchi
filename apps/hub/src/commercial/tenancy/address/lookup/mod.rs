//! Looking a name up in DNS, as the world sees it: the TXT record that proves a tenant's own
//! domain is theirs, and the addresses the domain reaches (cloud-edition C15). The hub asks a
//! recursive resolver itself, in DNS's own wire format, so it reads TXT records, which the
//! system's address lookup cannot, without another dependency.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`service::Resolver`], to `super::service`: a name's TXT strings and its addresses; and to
//! `crate::deployment::dns::domain`, a zone's nameservers.
//!
//! # Settings
//!
//! `DEVAGOTCHI_HUB_RESOLVERS` (deploy-time): the resolvers to ask; unset, the system's
//! (`/etc/resolv.conf`).
//!
//! # Depends on
//!
//! `tokio` (UDP and TCP).

pub mod model;
pub mod service;
