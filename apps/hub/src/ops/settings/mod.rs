//! Settings: the hub's own settings page, `/admin`, for its owner, and the settings it keeps
//! in Postgres: what each card sets, how it is saved, and the values in force after a save,
//! with no restart. What each setting is and how the values in force are worked out is
//! `crate::engine::config::live`; the providers, mail server and signal sinks a card saves run in
//! their own domains.
//!
//! # Owns
//!
//! In the hub's Postgres: `hub_settings` (migration 0034, every setting of `/admin` that
//! `crate::engine::config::live` lists, `store`), and the Vaultix connections read their secrets from,
//! with the hub's machine identity's client secret sealed (`store::StoredVaultix`). The hub's
//! mail is `crate::clients::notify::mail`'s; its sender is a live setting here (`mail.from`).
//!
//! # Serves
//!
//! - `/admin`: the page (`web::admin`), its sign-in provider cards (`/admin/sign-in/{name}`),
//!   ClickHouse (`/admin/analytics`, `web::analytics`), the live settings' cards
//!   (`/admin/settings/{group}`, `web::live`, Email's sender among them), Vaultix
//!   (`/admin/vaultix`, `web::vaultix`) and Signal sinks (`/admin/sinks/{name}`,
//!   `/admin/sinks/{name}/remove`, `web::sinks`). Only the owner sees it (`web::owner`); anyone
//!   else gets an unknown path's answer.
//! - The app's Cloud Admin → Settings → Service (`apps/web/src/routes/(cloud)/cloud/settings/service`):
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
//! `crate::engine::config` (what each setting is), `crate::identity` (the accounts store, the sign-in
//! providers and the sealing key), `crate::clients::notify` (mail and signal sinks), `crate::ops`
//! (ClickHouse and the audit chain), `crate::engine::store`, `crate::ui::web` (the page kit).

pub mod http;
pub mod model;
pub(crate) mod service;
pub mod store;
#[cfg(test)]
mod tests;
pub(crate) mod web;
