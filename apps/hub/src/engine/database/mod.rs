//! The database (DataMaestro, POA&M 211 and 319): the hub's Postgres as the operator reads it in
//! Cloud Admin › Settings › Database, in plain words, with no key ever sent to the browser.
//!
//! # Owns
//!
//! In the hub's Postgres: no table yet (backups' records come with POA&M 211's next part, each
//! starting `database_`). It reads the server's own catalog (`store`).
//!
//! # Serves
//!
//! - Its typed API (`http::ENDPOINTS`): `database_get`, the database's version, size, connections
//!   and their limit, health, the extensions it has and the ones the hub keeps in it (pgvector,
//!   or why it is missing and what that turns off), and how far each set of migrations has
//!   taken it; `database_vault_get`, every secret the service keeps sealed, by the name it is
//!   sealed under, the domain and table that keep it, when it was last saved and its hint, never
//!   its value and never opened for this. Both with `service:read`.
//!
//! # Settings
//!
//! None. What the store found when it opened (its extensions, its histories) is
//! `devagotchi_store`'s (`Store::extensions`, `Store::histories`).
//!
//! # Depends on
//!
//! `crate::engine::store` (the catalog's questions, and what the store found at start); for the vault,
//! each domain that keeps a sealed secret, through its own read: identity (sign-in providers'
//! client secrets), ops (the ClickHouse export's password), notify (signal sinks' tokens and
//! secrets), connections (the service's own space's keys and Vaultix's client secret, which
//! settings keeps), providers (each account's secret credentials); `crate::identity::authz` (who may).

pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
