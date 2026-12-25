//! The client catalog: how each AI client connects to this hub.
//!
//! # Owns
//!
//! the HTTP face of the catalog (`devagotchi-connectors`, the data and its
//! renderer): `GET /api/v1/connectors`, with this hub's address filled in.
//!
//! # Serves
//!
//! the UI's `/connect` page (`apps/web/src/routes/(access)/connect`) and any agent that reads
//! the answer, through one typed endpoint ([`http::ENDPOINTS`]).
//!
//! # Settings
//!
//! none; the hub's public URL comes from its config.
//!
//! # Depends on
//!
//! `devagotchi-connectors` for the catalog and its wire types
//! (`ConnectorsAnswer`), `devagotchi-contracts` for what an endpoint is.

pub mod http;

#[cfg(test)]
mod tests;
