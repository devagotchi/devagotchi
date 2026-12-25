//! Flags: whether something is on for a caller's context (ADR 0027 point 1, platform-foundations
//! F1, `.ai/patterns/measurement.md`'s feature flags, OpenFeature's model). Each flag is declared
//! as data by the domain that owns it (`pub const FLAGS` in its `model.rs`: a key, a kind, a type,
//! a default and the rules it ships with), listed by [`model::registry`]; staff set rules on top of it;
//! one evaluator, [`service::Flags::get`], answers from memory with the value and why. A release
//! flag hides unfinished work from the hosted service until its `remove_by` date, after which
//! `tests::release` fails; an ops flag is a switch the service keeps. Who may do something is a
//! permission (`crate::identity::authz`), never a flag; what a plan includes is an entitlement (0027-e).
//!
//! # Owns
//!
//! In the hub's Postgres: `flags_rules` (migration 0072), the rules staff set on a flag, each
//! change a step on the home tenant's chain (`flags.changed`) and announced on
//! `devagotchi_flags_changed`, so every hub process reads them again (`service::Flags::listen`).
//!
//! # Serves
//!
//! - `service::Flags`, one per hub, held by its config (`HubConfig::flags`) and opened on its
//!   store at start (`attach`): `get`, `on`, `views`, `set`.
//! - `http`: `flags_list` and `flags_set` (staff, as the settings are), and the gate an endpoint
//!   behind a flag (`Endpoint::flag`) passes after its permission's (`http::gate`): `not_available`
//!   for a release flag off, `turned_off` for an ops flag off.
//! - The flags declared today, each its owner's: `notify.push`, `tenancy.own_domains`,
//!   `dns.untried_adapters` (release, until 2027-01-31), and the first ops flag,
//!   `tenancy.sign_up`, who may sign up (`tenancy::access::Admission`). `analytics.dashboards`
//!   hid Cloud Admin › Activity until it showed real figures under the display rules (0027-f);
//!   the work finished, it went.
//!
//! # Settings
//!
//! None of its own: a flag is changed through settings' one save path
//! (`crate::ops::settings::service::save_flag`, `settings:manage`), from `flags_set` until Cloud
//! Admin › Settings › Flags (F3) is built.
//!
//! # Depends on
//!
//! The store (SeaQuery over its driver, and Postgres's LISTEN/NOTIFY), the home tenant's chain
//! (`identity::accounts::tenants`), `crate::identity::authz` (who may read and change them, the roles a
//! context holds), `crate::ops::settings` (the save path and its gate), each declaring domain's model.

pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
