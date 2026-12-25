//! Email through a connection (connections gateway X4): `email_send` sends one email through
//! the account's Resend connection, by the hub's one mail domain (`crate::clients::notify::mail`'s Resend
//! adapter) with the account's own key.
//!
//! # Owns
//!
//! No table: it uses the account's connections (`super::store`).
//!
//! # Serves
//!
//! MCP: `email_send` (`mcp`).
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `super` (the connections' list and their keys, `Connections::secret_for`), `crate::clients::notify::mail`
//! (the send), `mcp` (the hub's tool surface and its audit).

mod mcp;
pub mod model;
mod service;

#[cfg(test)]
mod tests;
