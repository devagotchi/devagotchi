//! Settings: the hub's own settings page, `/admin`, for its owner, and the settings it keeps
//! in Postgres: what each card sets, how it is saved, and the values in force after a save,
//! with no restart. What each setting is and how the values in force are worked out is
//! `crate::config::live`; the providers, mail server and signal sinks a card saves run in
//! their own domains.
//!
//! # Owns
//!
//! In the hub's Postgres: `hub_settings` (migration 0034, every setting of `/admin` that
//! `crate::config::live` lists, `store`), and the saved mail server in it with its password
//! sealed (`store::StoredMail`), and the Vaultix connections read their secrets from, with the
//! hub's machine identity's client secret sealed (`store::StoredVaultix`). The mail server in force, shared by every sender
//! (`web::mail_cell`).
//!
//! # Serves
//!
//! - `/admin`: the page (`web::admin`), its sign-in provider cards (`/admin/sign-in/{name}`),
//!   ClickHouse (`/admin/analytics`, `web::analytics`), the live settings' cards
//!   (`/admin/settings/{group}`, `web::live`), Email (`/admin/mail`, `web::mail`), Vaultix
//!   (`/admin/vaultix`, `web::vaultix`) and Signal sinks (`/admin/sinks/{name}`,
//!   `/admin/sinks/{name}/remove`, `web::sinks`). Only the owner sees it (`web::owner`); anyone
//!   else gets an unknown path's answer.
//! - The app's Cloud Admin → Settings → Service (`ui/src/routes/(cloud)/cloud/settings/service`):
//!   `settings_list` and `settings_save` (`http`), the same live settings saved by the same path
//!   as `/admin`'s cards (`service`). The owner and operators change them; staff read them.
//!
//! # Settings
//!
//! Every setting here is set on `/admin`; the live settings also in the app (commercial-launch
//! 4.5 moves the rest). A setting the config file or its environment variable sets is shown,
//! not changed.
//!
//! # Depends on
//!
//! `crate::config` (what each setting is), `crate::identity` (the accounts store, the sign-in
//! providers and the sealing key), `crate::notify` (mail and signal sinks), `crate::ops`
//! (ClickHouse and the audit chain), `crate::store`, `crate::web` (the page kit).

pub mod http;
pub mod model;
pub(crate) mod service;
pub mod store;
#[cfg(test)]
mod tests;
pub(crate) mod web;
