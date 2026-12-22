//! Proof of a name (ADR 0011): DNS points it at this server, and the hub answers on it over
//! HTTPS with a certificate a browser trusts. The hub checks every name on its list on a timer,
//! and a name when it is added or checked from Cloud Admin (`crate::hosts::http`).
//!
//! # Owns
//!
//! Nothing: what a check finds is kept on the name's row (`hosts_names`, `crate::hosts::store`).
//!
//! # Serves
//!
//! `service::check`, for `crate::hosts` alone.
//!
//! # Settings
//!
//! - `DEVAGOTCHI_HUB_EDGE` (deploy-time, `service::EDGE_ENV`): the edge to check through.
//! - The server's public address (`DEVAGOTCHI_HUB_PUBLIC_IPV4`, `_IPV6`, `crate::dns`) and the
//!   resolvers (`DEVAGOTCHI_HUB_RESOLVERS`, `crate::tenancy::address::lookup`).
//!
//! # Depends on
//!
//! `crate::dns` (the server's address), `crate::tenancy::address::lookup` (the resolver),
//! `reqwest` (the HTTPS check).

pub mod service;
