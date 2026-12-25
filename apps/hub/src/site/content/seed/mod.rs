//! What a site's own files give the content: the items it ships (`content/<section>/<slug>.md`, a
//! TOML front matter between `+++` lines and a Markdown body, as Hugo and Zola write it) and the
//! words its content pages say (`content/sections.json`). A fresh install serves the built-in
//! site's; a white-label site serves only its own (none of the built-in site's items carry over).
//!
//! # Owns
//!
//! No tables. The shapes of those files and how one is read (`model::parse`); `site` reads the
//! directory and calls it, so a file that does not check out stops the start with its path and
//! what to fix.
//!
//! # Serves
//!
//! `site::Site::content` and `site::Site::sections`.
//!
//! # Settings
//!
//! The site directory (`site.dir`, deploy-time).
//!
//! # Depends on
//!
//! `content::schema` for the item and its check; `toml` for the front matter.

pub mod model;
pub mod service;
