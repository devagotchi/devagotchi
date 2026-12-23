//! __Domain__: what this domain is for, in one sentence a person reads first.
//!
//! # Owns
//!
//! In the hub's Postgres: `__prefix__*` (migration NNNN, what each table holds). Or: none.
//!
//! # Serves
//!
//! - Its typed API (`http::ENDPOINTS`), its pages (`web`) and its MCP tools (`mcp`), each named.
//!
//! # Settings
//!
//! - Each setting it reads, with the page it is set on (`/admin`, ...), or deploy-time.
//!
//! # Depends on
//!
//! The domains and crates it uses, and for what.

pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
