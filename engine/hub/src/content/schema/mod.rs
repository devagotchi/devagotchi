//! The content model: the six kinds of item the site publishes (a post, a guide, a how-to, a
//! video, a changelog entry, a help article), each kind's fields as data (`model::TYPES`, the way
//! an Advanced Custom Fields field group or a Ghost post's schema names its fields), and the one
//! check every item passes before it is kept or served, wherever it came from (a site's file, a
//! Cloud Admin form, an AI's call).
//!
//! # Owns
//!
//! No tables and no IO: the types and their bounds (`model`), and the check (`service::problems`).
//!
//! # Serves
//!
//! The rest of `content`: the seeds (`content::seed`), the store, the endpoints and the pages all
//! read an item through these types, and the Cloud Admin form is drawn from `model::TYPES`.
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `devagotchi-contracts` for its time format.

pub mod model;
pub mod service;
