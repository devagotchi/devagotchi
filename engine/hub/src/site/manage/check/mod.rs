//! The structured data a public page carries, checked as a search engine reads it: each
//! `<script type="application/ld+json">` block of the head the hub writes, parsed, and for each
//! schema.org type what it must carry and what a richer result asks for besides (schema.org, and
//! Google Search Central's structured data guides for the types it reads). Cloud Admin › Site ›
//! Search shows it per page.
//!
//! # Owns
//!
//! Nothing: it reads the head as the hub writes it.
//!
//! # Serves
//!
//! [`service::check`] and [`service::absent`], for `site_search_get` (`super::http`).
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `serde_json`; `super::model` for the answer's types.

pub mod service;

#[cfg(test)]
mod tests;
