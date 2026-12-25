//! Knowledge: the short explanations the UI shows beside the product, so a person learns how
//! development works while they use it (`.ai/ui/patterns/knowledge.md`).
//!
//! An entry is one of three kinds: a `term` (one sentence a Tooltip shows on a word), a
//! `drop` (a KnowledgeDrop: a short explainer of a practice, in a Popover, with references)
//! or a `did_you_know` (a factoid with its source). Every entry's id is
//! `<domain>.<topic>.<slug>`, and `<domain>` is one of the hub's domains ([`model::DOMAINS`]),
//! so the help is grouped exactly as the code and the screens are.
//!
//! # Owns
//!
//! no tables. The entries are content: `content/knowledge.json` in the site
//! directory (`site/`), keyed by id, so an operator's site adds or replaces entries one by
//! one. They are checked when the site is read ([`service::check`]); a bad one stops the
//! start with its id and the reason.
//!
//! # Serves
//!
//! `GET /api/v1/knowledge` ([`http::KNOWLEDGE_LIST`]), every entry, for the UI's
//! `Term`, `KnowledgeDrop` and `DidYouKnow` blocks (`apps/web/src/coldlight/blocks/`); mounted
//! with the site's other public content (`site/web`), since it is the site's.
//!
//! # Settings
//!
//! none; the site directory is the hub's `site.dir`.
//!
//! # Depends on
//!
//! `site` for the loaded content and its link rule (`safe_href`),
//! `devagotchi-contracts` for what an endpoint is.

pub mod http;
pub mod model;
pub mod service;

#[cfg(test)]
mod tests;
