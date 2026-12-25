//! Input's wire types for the UI (`.ai/engine/patterns/api.md`): what the page where a person answers
//! an AI's request (`apps/web/src/routes/(space)/input/`) reads and sends. No secret is in any answer:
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
// Deliberately not `Debug`: nothing prints an answer.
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

/// `GET /api/v1/asks`: everything waiting for the signed-in person to decide or answer, from
/// every place the hub asks (launch L13; operator, 2026-12-12: "whatever one gets answered its the
/// same view/endpoint"). Each ask has one page where it is answered; the dashboard, the phone,
/// the email, the push and the chat all show this list and link to that page, so an ask
/// answered anywhere leaves every list at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AsksAnswer {
    /// Newest first.
    pub asks: Vec<Ask>,
    /// The kinds that could not be read just now: while any is named, the list is partial.
    pub unread: Vec<AskKind>,
}

/// One thing the person is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Ask {
    /// `<kind>:<its own id>`, the same on every surface.
    pub id: String,
    pub kind: AskKind,
    /// What is asked, in a line (dabo asks to join; Claude asks to run as root on dabo).
    pub title: String,
    pub detail: Option<String>,
    /// The AI app or agent that asked, when one did.
    pub asked_by: Option<String>,
    pub machine: Option<String>,
    /// When it was asked and when it stops waiting, in Unix seconds.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub asked_at: Option<u64>,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub expires_at: Option<u64>,
    /// Its one page, where it is answered.
    pub page: String,
    pub answer: AskAnswer,
}

/// Where an ask comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum AskKind {
    /// A machine asking to join (a device grant): approved with the code it shows.
    Join,
    /// An AI asking for access to a machine (`request_access`).
    Access,
    /// An AI asking to run one command as root: approved with a passkey.
    RootStep,
    /// An agent's approval on a board (`approval_request`).
    Approval,
    /// An AI asking for something only the person can give (`/input`).
    Input,
}

/// How an ask is answered: with the code the machine shows, typed wherever the list is, or on
/// its page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum AskAnswer {
    Code,
    Page,
}
