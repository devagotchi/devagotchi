//! Connections: a tenant's outside services, called through the hub (plan
//! `.ai/dev/plans/connections-gateway.md`, X1 and X2). A person adds one on `/app/connections`
//! with its key, which is checked against the service, sealed, and never shown again. Their
//! agents then call the service with `connection_call`: the hub attaches the key, sends the
//! request to that service's own host and nowhere else, takes the key out of whatever comes
//! back, and audits the call under the agent's name. `connections` lists what may be called,
//! by name only.
//!
//! # Owns
//!
//! In the hub's Postgres: `connector_keys` (migration 0025, renamed by 0029), one row per
//! connection with its key sealed, under the tenant's row-level security (`store`). The
//! catalog of services is data (`catalog`).
//!
//! # Serves
//!
//! - MCP: `connections`, `connection_call` and `email_send`, an email through a Resend
//!   connection (X4) (`mcp`).
//! - `POST /api/v1/connections/call` (`http`): an app's server code calls a connection with an
//!   API key that names it (X3).
//! - The page `/app/connections`: add, check and remove a connection (`web`).
//!
//! # Settings
//!
//! None: each connection's key is set on its page; the sealing key is the hub's
//! `settings.key` (deploy-time, in the state directory).
//!
//! # Depends on
//!
//! `identity` (the accounts store, the tenant's chain, the sealer and API keys with their
//! `KeyLimits`), `mcp` (the hub's tool surface and its audit), `web` (the page kit).

pub(crate) mod catalog;
pub(crate) mod http;
mod mcp;
pub mod model;
mod service;
pub mod store;
pub(crate) mod web;

pub use model::{CallAnswer, CallIn, ConnectionsView, EmailSendIn, EmailSent};
pub use service::Connections;
pub(crate) use service::refuse;

#[cfg(test)]
mod tests;
