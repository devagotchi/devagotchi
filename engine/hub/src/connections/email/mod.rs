//! Email through a connection (connections gateway X4): `email_send` sends one email through
//! the account's Resend connection, over the same call path as `connection_call`.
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
//! `super` (`Connections::call`, the connections' list), `mcp` (the hub's tool surface and its
//! audit).

mod mcp;
pub mod model;
mod service;

#[cfg(test)]
mod tests;
