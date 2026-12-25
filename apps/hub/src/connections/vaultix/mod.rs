//! Vaultix as a connection's secret source (connections gateway X5): instead of a key sealed
//! here, a connection may hold a Vaultix reference (`model::Reference`). At each use the hub
//! signs in to the Vaultix its owner set on `/admin` with its machine identity, reads that one
//! secret and hands it to the call; the value is kept nowhere. Only the hub's own environment
//! (its home tenant) reads through the hub's identity.
//!
//! # Owns
//!
//! No table of its own: the reference is `connector_keys.secret_ref` (migration 0049,
//! `super::store`), the Vaultix and the identity are `hub_settings` rows
//! (`settings::store::StoredVaultix`), the client secret sealed.
//!
//! # Serves
//!
//! `super::service` (adding a connection, every call through one); `/admin` → Vaultix
//! (`settings::web::vaultix`) checks a sign-in with it before saving.
//!
//! # Settings
//!
//! The Vaultix's address, the machine identity's client id and client secret, and whether it
//! is on: `/admin`, under AI access.
//!
//! # Depends on
//!
//! `settings::store` (the saved Vaultix), `identity` (the sealer, the home tenant), Vaultix's
//! own API.

pub mod model;
pub mod service;

#[cfg(test)]
mod tests;

pub use model::{Reference, SEALED_AS};
pub use service::{ADMIN_PATH, valid_url};
