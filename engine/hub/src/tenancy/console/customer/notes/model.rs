//! The staff's notes' wire types (`.ai/engine/patterns/api.md`, POA&M 77): what a customer's page
//! lists and what staff send to add or delete one. They derive `specta::Type` under the crate's
//! `typescript` feature, so the UI's `tenancy` client is generated from them. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The most characters a note may have (migration 0080 holds the same).
pub const NOTE_MAX: usize = 2000;
/// The most notes a customer's page lists, the newest first.
pub const NOTES_SHOWN: u64 = 200;

/// One note about a customer: when it was written, by whom (their account, and its name) and
/// what it says; `own` when the viewer wrote it, so they may delete it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct StaffNote {
    pub id: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: u64,
    pub author: String,
    pub author_name: Option<String>,
    pub text: String,
    pub own: bool,
}

/// `POST /api/v1/tenancy/notes`: a note about this customer, at most [`NOTE_MAX`] characters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct NoteAdd {
    pub tenant: String,
    pub text: String,
}

/// `POST /api/v1/tenancy/notes/delete`: delete one of the viewer's own notes about this customer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct NoteDelete {
    pub tenant: String,
    pub note: String,
}

/// The notes about a customer as they now stand, the newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct NotesAnswer {
    pub tenant: String,
    pub notes: Vec<StaffNote>,
}
