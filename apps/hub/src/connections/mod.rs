//! Connections: a tenant's outside services, called through the hub (plan
//! `.ai/connections/plans/connections-gateway.md`). A person adds one on the connections screen
//! (`/connections`) with its key, which is checked against the service, sealed, and never shown
//! again. Their agents then call the service with `connection_call` (or `email_send`), and
//! their apps' server code with an API key that names it: the hub attaches the key, sends the
//! request to that service's own host and nowhere else, takes the key out of whatever comes
//! back, and audits the call. `connections` lists what may be called, by name only.
//!
//! # Owns
//!
//! In the hub's Postgres: `connector_keys` (migration 0025, renamed by 0029), one row per
//! connection with its key sealed or its Vaultix reference (0049), under the tenant's row-level
//! security (`store`). The catalog of services is data (`catalog`).
//!
//! # Serves
//!
//! - MCP: `connections`, `connection_add` and `connection_call` (`mcp`); `email_send`, an email
//!   through a Resend connection (X4, `email`). `connection_add` is the screen's
//!   `connections_add` without the key, which the person types on the hub's own page
//!   (agentic factory flow F4, `ask`).
//! - `GET /api/v1/connections`, `POST /api/v1/connections/add` and
//!   `POST /api/v1/connections/remove` (`http`), for the connections screen
//!   (`apps/web/src/routes/(space)/connections/`, at `model::ADD_PATH`).
//! - `POST /api/v1/connections/call`: an app's server code calls a connection with an API key
//!   that names it (X3, `apps`).
//!
//! # Settings
//!
//! Each connection's key or Vaultix reference is set on the connections screen; the Vaultix
//! the hub reads from is set on `/admin` (`vaultix`); the sealing key is the hub's
//! `settings.key` (deploy-time, in the state directory).
//!
//! # Depends on
//!
//! `identity` (the accounts store, the tenant's chain, the sealer and API keys with their
//! `KeyLimits`), `input` (asking the person for a key an AI cannot give), `mcp` (the hub's
//! tool surface and its audit), `web` (the browser's session).

pub(crate) mod apps;
mod ask;
pub(crate) mod catalog;
pub mod email;
pub(crate) mod http;
mod mcp;
pub mod model;
mod service;
pub mod store;
pub mod vaultix;

pub use model::{CallAnswer, CallIn, ConnectionsView};
pub use service::Connections;
pub(crate) use service::refuse;

#[cfg(test)]
pub(crate) mod tests;
