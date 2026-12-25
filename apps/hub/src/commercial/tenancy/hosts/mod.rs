//! Tenant addresses (the cloud plan's C12, decision 3): on a hosted hub, every tenant has host
//! names of its own (`quiet-falcon-17.hub.devagotchi.com`, and later under `shippin.to`), a
//! request is that host's tenant's, and a host nobody holds is refused. Sign-in stays on the
//! hub's own address; a tenant's own domain hands its sign-in off there and back
//! (`crate::commercial::tenancy::address::web`).
//!
//! # Owns
//!
//! `tenancy_hosts` (migration 0053): each host, its tenant, its kind (`random`, `username`,
//! `custom`) and, for the first two, its label and suffix. A label is one namespace across the
//! suffixes. Found by host through `devagotchi.host_tenant`.
//!
//! # Serves
//!
//! - `route` (`http`): the layer every request passes, which keeps the hub's own hosts its own,
//!   marks a tenant's host on the request, and refuses any other.
//! - `admits` (`http`): whether a credential may be used on the host its request came to, for
//!   `crate::identity::bearer`.
//! - A random name for every new tenant (`store::assign_random_in`), never one holding a word
//!   the site blocks, and the check every token passes when it is minted for a tenant's host
//!   (`store::resource_is_tenants_in`).
//! - A username (C13): one a tenant, a label of the one namespace, held to the site's word list
//!   (`crate::identity::names`) and never a part's name or a label of a suffix
//!   (`model::kept_labels`), where the tenant's plan gives one (`Hub::take_username`; the plan
//!   limit `usernames`). Its page is `/account/address` (`crate::commercial::tenancy::address`). The hub's
//!   owner is staff, not a customer, and is given no username address (ADR 0020, amended
//!   2026-12-25); a space of theirs as a customer takes one from an invite (POA&M 322).
//! - Whether a host is a live tenant's address (`store::live_address`), for the edge's
//!   certificate check (`crate::commercial::tenancy::address::web::tls::tls_ask`).
//! - A tenant's own domain (C15) is a host of kind `custom`, made by `crate::commercial::tenancy::address`
//!   once its records check out. On one, a browser session is good only if it was handed off to
//!   that domain (`http::session_fits`), and the page's own origin is the hub's (`http::here`).
//!
//! # Settings
//!
//! `tenancy.domains` (`crate::engine::config::tenancy`, deploy-time; `DEVAGOTCHI_HUB_TENANCY_DOMAINS`,
//! which `install.sh` sets to `hub.<the install's domain>` on a hosted hub): the suffixes. Empty,
//! or a hub with one owner: tenants have no address, and the hub answers every host as before.
//!
//! # Depends on
//!
//! `crate::identity::names` (the random name, the word list), `crate::engine::store`, `crate::engine::config`,
//! `crate::site` (the product domain, the plans), `crate::deployment::hosts` (the parts' names).

pub mod http;
pub mod model;
mod service;
pub mod store;
#[cfg(test)]
mod tests;

pub use http::TenantHost;
pub use model::{AddressCopy, HostKind};
