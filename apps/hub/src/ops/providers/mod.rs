//! Providers: the hub's own accounts at the services it runs on (DNS, email, text messages,
//! sign-in, payments, telemetry), each a provider from the catalog (`services/ops/providers`), its
//! credentials proven by the provider before they are kept (platform-foundations P3).
//!
//! # Owns
//!
//! In the hub's Postgres: `providers_accounts` (migration 0063): each connected account, its
//! settings that are not secret, each secret sealed under `provider:<id>:<credential>` with only a
//! hint beside it, what its last check said, and the one in use per kind.
//!
//! # Serves
//!
//! - Its typed API (`http::ENDPOINTS`): `providers_list`, `providers_connect`,
//!   `providers_check`, `providers_use`, `providers_disconnect`, for Cloud Admin's Providers
//!   screen. Staff see; an operator changes.
//! - The account a kind uses, opened, for the domain that sends through it (`Providers::in_use`):
//!   DNS's (`crate::deployment::dns`) today.
//! - A provider's API as its entry names it (`vendor::Vendor`): the one way the hub calls a
//!   vendor, for the check here and every adapter (`.ai/ops/patterns/integration.md`).
//! - `devagotchi hub providers connect ENTRY` (`cli`): the same connect from the server's command
//!   line, each secret typed at a prompt that does not echo it or read from stdin, never from an
//!   argument or the environment (what an installer runs before the owner claims the hub).
//!
//! # Settings
//!
//! None of its own: the accounts are the settings, kept from Cloud Admin.
//!
//! # Depends on
//!
//! `devagotchi-providers` for the catalog and its templates; `identity::Sealer` for the
//! secrets; `connections::catalog::{target, hint}` for a call's origin check and a secret's hint;
//! `tenancy::console::http` for who may see and change; the audit chain for every change.

pub mod check;
pub mod cli;
pub mod http;
pub mod model;
pub mod service;
pub mod store;
pub mod vendor;

#[cfg(test)]
mod tests;
