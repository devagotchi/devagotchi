//! Apps call through the hub (connections gateway X3): an app's server code calls one of its
//! account's connections with an API key that names it, server to server.
//!
//! # Owns
//!
//! No table: the key's limits are identity's (`auth_api_keys.connections`), the connections
//! are `super::store`'s.
//!
//! # Serves
//!
//! `POST /api/v1/connections/call` (`http`).
//!
//! # Settings
//!
//! None: a person names the connections a key may call when they make it, on `/app/keys`.
//!
//! # Depends on
//!
//! `identity::accounts::api_keys` (`verify_key`, `KeyLimits::connection`), `super`
//! (`Connections::call`), `mcp` (the audit line).

pub(crate) mod http;

#[cfg(test)]
pub(super) mod tests;
