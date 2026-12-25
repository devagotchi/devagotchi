//! The site's search presence as staff set it in Cloud Admin › Site (POA&M 71, slice 1: Pages and
//! Search), for an operator who does not code. For each public page the site serves (the landing
//! page, the site's own pages and the content's indexes: [`model::SitePage`]) its search title, its
//! description, its share picture (one of the site's own) and whether search engines may index it;
//! and the search engines' site verification codes, which the landing page carries as their meta
//! tags. Kept in Postgres over the site directory's words, as Content keeps its items: a page with
//! nothing set says what the site's files say, and "use the site's words" serves them again. The
//! page heads (`site::web::public`, `web::pages::home`, `content::web`) and `/sitemap.xml`
//! (`site::web::discovery`) read what is kept through [`service::meta`] and [`model::Edits`].
//!
//! # Owns
//!
//! In the hub's Postgres: `site_pages` and `site_verifications` (migration 0082), hub-wide as
//! `content_items` is. Every change is on the hub's audit chain (its home tenant's), in the same
//! transaction: `site.page_saved`, `site.page_restored`, `site.verification_changed`.
//!
//! # Serves
//!
//! Its typed API (`http::ENDPOINTS`): `site_pages_list`, `site_page_save`, `site_page_restore`,
//! `site_search_get`, `site_verification_set`, for Cloud Admin › Site
//! (`apps/web/src/routes/(cloud)/cloud/site/`). `content:read` sees; `content:manage` changes. The
//! structured-data check of each page's head (`check`).
//!
//! # Settings
//!
//! None of its own: the site directory (`site.dir`, deploy-time) gives the words; the rest is kept
//! from Cloud Admin › Site.
//!
//! # Depends on
//!
//! `site` for its files, words, pictures and addresses; `content` for its indexes' words and the
//! sitemap's lines; `authz` for who may see and change; `identity::accounts::tenants` for the
//! audit chain.

pub mod check;
pub mod http;
pub mod model;
pub mod service;
mod store;

#[cfg(test)]
mod tests;
