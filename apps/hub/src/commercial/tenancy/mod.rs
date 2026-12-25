//! Tenancy: many people's spaces on one hub, run for others as a hosted service: who is let
//! in and on which plan, organisations with their members, teams, project roles and invites,
//! the machines a tenant holds, and what the operator reads about each tenant
//! (structure-cleanup S4, `.ai/engine/patterns/layout.md`). Free-edition R4 makes this its own
//! crate outside the default build; a one-owner hub (`tenancy.mode single`) uses none of it.
//! The tenant itself and its row-level security scope stay with the accounts
//! (`crate::accounts::tenants`), since every hub has its home tenant.
//!
//! # Owns
//!
//! In the hub's Postgres: `tenancy_access` (migration 0008, each tenant's admission and plan,
//! `access`), the organisations' `tenancy_*` tables (`orgs`), and each tenant's chain
//! `tenancy_events` (written by `crate::accounts::tenants`), and each tenant's addresses,
//! `tenancy_hosts` (migration 0053, `hosts`), and each tenant's own domains, `tenancy_domains`
//! and `tenancy_handoffs` (migration 0067, `address`), and the staff's notes about each customer,
//! `tenancy_notes` (migration 0080, `console::customer::notes`).
//!
//! # Serves
//!
//! - The hosting seam (`model::Hosting`, free-edition R4a): every question core asks about a
//!   hub that hosts many customers, by name, through `HubConfig::hosting()`; nothing outside
//!   this domain and `config` asks `multi_tenant()` (bebop `boundary.hosting-through-the-seam`).
//! - The organisations API (`orgs::api`): organisations, members, teams, project roles,
//!   invites.
//! - The gate every MCP tool passes on a hosted hub: a waiting tenant is answered, a plan
//!   caps what a tenant holds (`gate`, `machines`).
//! - `/operator`: tenants, early access and plans (`operator`, `crate::commercial::tenancy::web::operator`);
//!   `/operator/usage` and `tenancy_usage_get`: what every tenant used, by plan, basis and
//!   cohort, by tenant and by tool (`operator::{model, service, http}`, `web::usage`).
//! - Tenant addresses (`hosts`, the cloud plan's C12): a request on a tenant's host is that
//!   tenant's, and a host nobody holds is refused. The address page (`address`, C13 and C15):
//!   a person's hub addresses, a username where their plan gives one, a domain of their own,
//!   its certificate check for the edge, and signing in on it.
//!
//! # Settings
//!
//! - `tenancy.*` (`crate::engine::config::tenancy`): mode, domains, unsecured quotas, idle days.
//! - Early access and plans: the site (`site.json`, `crate::site::plans`).
//!
//! # Depends on
//!
//! `crate::accounts` (accounts and tenants), `crate::engine::store`, `crate::site`, `crate::engine::config`,
//! `crate::machines`.

pub mod access;
pub mod address;
pub mod console;
pub mod gate;
pub mod hosts;
pub mod invites;
pub mod machines;
pub mod model;
pub mod operator;
pub mod orgs;
pub mod plans;
pub mod service;
mod store;
pub(crate) mod web;

#[cfg(test)]
pub(crate) mod tests;
