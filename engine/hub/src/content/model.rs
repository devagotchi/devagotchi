//! The content's wire types: what Cloud Admin's Content section reads ([`ContentAnswer`]), each
//! change it sends. Inputs refuse a
//! field they do not know (G2); times are Unix seconds unless they say otherwise.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::schema::model::{COMMON, Input, Item, Kind, Section, Status, TYPES};
use super::service::Entry;

/// Cloud Admin's Content section, where a refusal leads back to.
pub const CONTENT_PATH: &str = "/cloud/content/posts";

/// `content_list`: every item, drafts and the site's own files included, each kind's fields, and
/// the site's pictures and videos an item may name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ContentAnswer {
    /// Each kind's fields, in the form's order: the field groups the form is drawn from.
    pub types: Vec<ContentType>,
    /// Every item, newest change first.
    pub items: Vec<ContentRow>,
    /// The site's pictures an item may show.
    pub pictures: Vec<String>,
    /// The site's video files an item may play.
    pub videos: Vec<String>,
    /// Where the site's pages are (`https://<domain>`).
    pub site: String,
    /// Whether this hub keeps changes: false where it has no accounts of its own, and the site's
    /// files are all it serves.
    pub stored: bool,
    /// Whether this person may change any of it (`content:manage`).
    pub can_change: bool,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub server_now: i64,
}

/// One kind and its fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ContentType {
    pub kind: Kind,
    pub section: Section,
    pub fields: Vec<ContentField>,
}

impl ContentType {
    /// Each kind and its fields, in the form's order: the field groups of `schema::model::TYPES`.
    pub fn all() -> Vec<ContentType> {
        TYPES
            .iter()
            .map(|rule| ContentType {
                kind: rule.kind,
                section: rule.kind.section(),
                fields: COMMON
                    .iter()
                    .chain(rule.fields)
                    .map(|field| ContentField {
                        name: field.name.into(),
                        input: field.input,
                        required: field.required,
                        max: field.max,
                    })
                    .collect(),
            })
            .collect()
    }
}

/// One field of a kind: its name in `Item`, how it is filled in, whether it must be, and its
/// bound (characters, entries, or the largest number; 0 when it has none of its own).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ContentField {
    pub name: String,
    pub input: Input,
    pub required: bool,
    pub max: u32,
}

/// Where an item's fields come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// The site's own file.
    Site,
    /// Written here.
    Hub,
    /// The site's file, changed here: the hub's copy is served.
    Edited,
}

/// One item as Cloud Admin lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ContentRow {
    pub item: Item,
    pub section: Section,
    pub status: Status,
    /// When it went out, or goes out when scheduled.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub publish_at: Option<i64>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub updated_at: i64,
    /// Who changed it last here; none for the site's own file.
    pub updated_by: Option<String>,
    pub origin: Origin,
    /// A site's item deleted here: it is not served until it is restored.
    pub removed: bool,
    /// Whether the site serves it now.
    pub live: bool,
    /// Its page on the site.
    pub url: String,
}

impl ContentRow {
    /// `entry` as listed at `now`, its page under `base` (the site's address).
    pub fn of(entry: &Entry, now: i64, base: &str) -> Self {
        Self {
            item: entry.item.clone(),
            section: entry.section(),
            status: entry.status,
            publish_at: entry.publish_at,
            updated_at: entry.updated_at,
            updated_by: entry.updated_by.clone(),
            origin: entry.origin,
            removed: entry.removed,
            live: entry.live(now),
            url: format!("{base}/{}/{}", entry.section().as_str(), entry.item.slug),
        }
    }
}

/// One item, by its section and slug.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ContentRef {
    pub section: Section,
    pub slug: String,
}

/// `content_save`: an item written. `was` is the item it changes (its section and slug as they
/// were); none for a new one, which starts as a draft. Its state stays as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ContentSave {
    pub item: Item,
    #[serde(default)]
    pub was: Option<ContentRef>,
}

/// `content_publish`: an item out now, or at `at` (RFC 3339, `2026-12-24T09:00:00Z`), when that is
/// later: scheduled until then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ContentPublish {
    pub section: Section,
    pub slug: String,
    #[serde(default)]
    pub at: Option<String>,
}

/// What a change did, as the audit chain recorded it, and everything as it now is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ContentChanged {
    /// The change in words, as it is on the audit chain.
    pub recorded: String,
    pub answer: ContentAnswer,
}
