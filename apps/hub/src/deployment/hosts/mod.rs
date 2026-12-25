//! Hosts: the service's own names, held in one list, and the paths that are the boundaries of its
//! parts (ADR 0011). Every part answers under its path on every name the server answers to, its
//! IP address included: the site at `/`, the app at `/app`, sign-in at `/auth`, the AI address at
//! `/mcp`, the API at `/api`, Cloud Admin at `/ops`. A name given a part also serves that part at
//! its root, and the hub sends that part's requests to it only once it is proven (`proof`).
//! Any name, any ending: none is written in the code. A tenant's own domains are not here: they
//! are `crate::commercial::tenancy::address`'s, kind `custom` in `tenancy_hosts`.
//!
//! # Owns
//!
//! In the hub's Postgres: `hosts_names` (migration 0068): each name and address, the part it
//! serves at its root, where it came from (the install's config or Cloud Admin), and what its
//! last check found.
//!
//! # Serves
//!
//! - Its typed API (`http::ENDPOINTS`): `hosts_list`, `hosts_add`, `hosts_check`,
//!   `hosts_remove`, for Cloud Admin › Settings › Domains
//!   (`apps/web/src/routes/(cloud)/cloud/settings/domains/`).
//! - `paths`: which part each path is, and the layer every request passes
//!   (`paths::http::route`), which marks the name it came on (`paths::service::Here`) so every
//!   absolute URL the hub writes names it: the OAuth issuer, the protected-resource metadata, the
//!   hub's discovery document (`paths::service::url`).
//! - What the edge may get a certificate for (`service::certificate_allowed`), which the edge's
//!   `/tls/ask` answers with (`crate::commercial::tenancy::address::web::tls::tls_ask`), beside the spaces' live
//!   domains and addresses.
//!
//! # Settings
//!
//! - The list itself: Cloud Admin › Settings › Domains. The install's names are written to it at
//!   every start where they are missing (`DEVAGOTCHI_HUB_HOSTS`, the public URL, the server's
//!   public address), deploy-time.
//! - `DEVAGOTCHI_HUB_EDGE` (deploy-time, `proof`): the edge each name's HTTPS check dials.
//!
//! # Depends on
//!
//! `crate::engine::config` (the install's names, the public URL's scheme and port), `crate::deployment::dns` (the
//! server's address), `crate::commercial::tenancy::address` (the resolver, the tenants' live domains),
//! `crate::commercial::tenancy::hosts` (a tenant's host), `crate::identity::authz` and `crate::commercial::tenancy::web::roles`
//! (who may read and change the list), `crate::engine::store`.

pub mod http;
pub mod model;
pub mod paths;
pub mod proof;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;

pub use paths::model::Part;
