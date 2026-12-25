//! Content: the site's blog posts, guides, how-tos, videos, changelog entries and help articles,
//! one typed model for all six (`schema`), seeded from the site's own files (`seed`), written,
//! scheduled and published from Cloud Admin › Content, and served for people and search engines
//! (`web`): each section's index, a page per item and per tag, the Atom feed, the sitemap's lines,
//! titles, descriptions, canonical addresses, Open Graph cards and structured data. A how-to's
//! steps feed the site's video composition (`apps/turnkey-video`), whose render is attached back
//! as a YouTube id or a file of the site's.
//!
//! # Owns
//!
//! In the hub's Postgres: `content_items` (migration 0069), the hub's copy of each item changed
//! here, and the rows that hide a site's item deleted here. Every change is on the hub's audit
//! chain (its home tenant's), in the same transaction.
//!
//! # Serves
//!
//! - Its typed API (`http::ENDPOINTS`): `content_list`, `content_save`, `content_publish`,
//!   `content_unpublish`, `content_delete`, `content_restore`, and `content_preview` and
//!   `content_video_props` (`editor`), for Cloud Admin › Content (`apps/web/src/routes/(cloud)/cloud/content/`).
//!   `content:read` sees; `content:manage` changes.
//! - The public pages (`web::routes`, mounted with the site's by `site::web::routes`): `/blog`,
//!   `/guides`, `/videos`, `/changelog`, `/help`, `/<section>/<slug>`, `/tags/<tag>`, `/feed.xml`,
//!   `/assets/content.js`; and its lines of `/sitemap.xml`.
//!
//! # Settings
//!
//! None of its own: the site directory (`site.dir`, deploy-time) gives the first items and the
//! pages' words; the rest is kept from Cloud Admin.
//!
//! # Depends on
//!
//! `site` for the site's files, words, pictures and addresses; `authz` and
//! `tenancy::console::http` for who may see and change; `identity::accounts::tenants` for the
//! audit chain; `web::pages` for the page shell and its Content-Security-Policy.

pub mod editor;
pub mod http;
pub mod model;
pub mod schema;
pub mod seed;
pub mod service;
pub mod store;
pub mod web;

#[cfg(test)]
mod tests;
