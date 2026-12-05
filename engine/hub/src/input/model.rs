//! Input's wire types for the UI (`.ai/patterns/api.md`): what the page where a person answers
//! an AI's request (`ui/src/routes/(app)/input/`) reads and sends. No secret is in any answer:
//! a secret's value is only ever in [`InputSubmit`], on its way to the sealed store.
//!
//! The types derive `specta::Type` under the crate's `typescript` feature (`devtool/api-codegen`).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use devagotchi_contracts::{NeedClass, SecretSet};

/// Where a person answers a request: the page, with the request's id in its query
/// (`/input?request=<id>`), and where signing in returns to.
pub const PAGE_PATH: &str = "/input";

/// `GET /api/v1/input/{id}`: one request, by the id in the page's address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InputQuery {
    pub id: String,
}

/// A request for input, as its person reads it: what answering does, who asked, and each
/// question. Never a secret, nor whether one was typed before.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InputRequest {
    pub id: String,
    /// The action answering finishes, by its tool's name (`connection_add`).
    pub action: String,
    /// What answering does, in one line: `Connect Resend (email) as resend`.
    pub summary: String,
    /// The AI app that asked, by the name it gave this hub; `null` when the hub knows none.
    pub asked_by: Option<String>,
    /// Each question, in the order to ask them.
    pub questions: Vec<Question>,
    /// When it stops taking an answer, RFC 3339, UTC.
    pub expires_at: String,
}

/// One question of a request, as the page asks it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Question {
    /// The field of the action's input it answers.
    pub field: String,
    /// `ask`: an ordinary field. `secret`: a password field, whose answer goes straight to
    /// the sealed store and is never shown again.
    pub class: NeedClass,
    pub question: String,
    /// The answers to choose from; empty for a free answer.
    pub choices: Vec<String>,
    /// What an answer looks like (`re_…`); empty when the hub cannot say.
    pub hint: String,
    /// Where the person makes or finds the answer (a service's key page); `null` for none.
    pub link: Option<String>,
    /// A value is kept for it already: left empty, that one stays.
    pub kept: bool,
}

/// `POST /api/v1/input/submit`: the person's answers to a request, by field. A secret's
/// answer goes straight to the sealed store; left empty, the one already kept stays.
/// Deliberately not `Debug`: nothing prints an answer.
#[derive(Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InputSubmit {
    pub id: String,
    /// Each answer, by its question's field.
    pub answers: BTreeMap<String, String>,
}

/// What answering did: the line the account recorded, and each secret as anyone sees it
/// from now on: set, never its value.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InputAnswered {
    pub id: String,
    /// The line the action wrote on the account's chain and in the audit.
    pub recorded: String,
    pub secrets: Vec<SecretSet>,
}
