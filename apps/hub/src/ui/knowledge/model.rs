//! Knowledge's types: the content file as an operator writes it ([`KnowledgeFile`]) and the
//! answer the UI reads ([`KnowledgeAnswer`]). The answer's types derive `specta::Type` under
//! the crate's `typescript` feature (`devtool/api-codegen`).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The hub's domains an entry may belong to: each is a category under `apps/hub/src/` or a
/// domain in one (a test holds that), so an entry's id says where in the product it belongs, the same way the
/// code's folders and the UI's routes do.
pub const DOMAINS: [&str; 11] = [
    "agenticff",
    "connections",
    "identity",
    "kernel",
    "machines",
    "notify",
    "offers",
    "ops",
    "settings",
    "tenancy",
    "workflows",
];

/// `content/knowledge.json`: every entry, by its id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeFile {
    pub entries: BTreeMap<String, EntryFile>,
}

/// One entry as the content file holds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryFile {
    pub kind: Kind,
    /// The word a `term` explains, a `drop`'s heading; optional for a `did_you_know`.
    #[serde(default)]
    pub title: Option<String>,
    /// Plain text: one sentence for a `term`, a short paragraph for the others.
    pub text: String,
    /// Where to read more: the hub's docs, an ADR, a page on the web.
    #[serde(default)]
    pub refs: Vec<Reference>,
    /// Where a `did_you_know`'s fact comes from: an https URL. Required for that kind.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub level: Level,
}

/// What an entry is, and so which block shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// One sentence about a word, in a Tooltip.
    Term,
    /// A KnowledgeDrop: a short explainer of a practice, in a Popover, with references.
    Drop,
    /// A factoid with its source.
    DidYouKnow,
}

/// Who an entry is written for, so a screen can show the first steps before the deep ones.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Someone doing this for the first time.
    #[default]
    Start,
    /// Someone who has done it and wants to do it well.
    Grow,
    /// The detail a senior developer would want.
    Deep,
}

/// A link to read more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub label: String,
    /// A path on this hub, an `#anchor`, an https: or a mailto: URL.
    pub href: String,
}

/// `GET /api/v1/knowledge`: every entry, sorted by id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct KnowledgeAnswer {
    pub entries: Vec<KnowledgeEntry>,
}

/// One entry, with its id split into where it belongs, so the UI groups without parsing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct KnowledgeEntry {
    /// `<domain>.<topic>.<slug>`.
    pub id: String,
    /// One of [`DOMAINS`].
    pub domain: String,
    pub topic: String,
    pub kind: Kind,
    pub title: Option<String>,
    pub text: String,
    pub refs: Vec<Reference>,
    pub source: Option<String>,
    pub level: Level,
}
