//! What an action answers when an AI called it without what only the person can give
//! (`.ai/areas/hub-agenticff/agenticff-factory-flow.md` §3.2 and §3.3): the `needs_input` answer, which
//! every client gets whatever else it supports, and the one view of a secret an AI ever sees
//! once the person set it.
//!
//! The hub writes these; the person answers on the hub's own page, signed in as the account
//! the request was made for, and a `secret` goes from that page to the sealed store. No value
//! of a `secret` is in any type here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldClass;

/// The code of a [`NeedsInput`] answer.
pub const NEEDS_INPUT: &str = "needs_input";

/// An action's answer when it lacks what only the person can give: what is needed, and the
/// hub's page where the person gives it. The AI asks in its chat for nothing here: it hands
/// the person `next`, and calls the same tool again with `request` to learn where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct NeedsInput {
    /// Always `needs_input` ([`NEEDS_INPUT`]).
    pub code: String,
    /// What is needed, in a sentence the AI can say to the person.
    pub message: String,
    /// Each field still needed, in the order the page asks for them.
    pub needs: Vec<Need>,
    /// The hub's page where the person gives them, signed in to this hub: hand it to them as
    /// it is. It carries no secret and signs nobody in.
    pub next: String,
    /// The request's id: give it back to the same tool to learn where the request stands.
    pub request: String,
}

impl NeedsInput {
    /// The answer for `request`, whose page is `next`.
    pub fn new(
        message: impl Into<String>,
        needs: Vec<Need>,
        next: String,
        request: String,
    ) -> Self {
        Self {
            code: NEEDS_INPUT.to_string(),
            message: message.into(),
            needs,
            next,
            request,
        }
    }
}

/// One field an action still needs from the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Need {
    /// The field of the action's input, by its name on the wire.
    pub field: String,
    pub class: NeedClass,
    /// The question, as the page asks it.
    pub question: String,
    /// The answers to choose from, when the field takes one of a few.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<String>>,
}

/// Who a needed field is asked of, and how: `ask` or `secret`, the field classes an AI cannot
/// fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum NeedClass {
    /// A choice or a fact an AI must not guess: asked as an ordinary field.
    Ask,
    /// The person's only, typed on the hub's own page and never shown again.
    Secret,
}

impl NeedClass {
    /// The field class it asks for.
    pub const fn field_class(self) -> FieldClass {
        match self {
            Self::Ask => FieldClass::Ask,
            Self::Secret => FieldClass::Secret,
        }
    }
}

/// A secret, as an AI sees it once the person set it: that it is set, never its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SecretSet {
    /// The field it was given for.
    pub field: String,
    /// Always `true`: a secret that is not set is still a need.
    pub set: bool,
    /// What it is, in words: `Resend (email) key`.
    pub label: String,
    /// When it was set, RFC 3339, UTC.
    pub set_at: String,
}

impl SecretSet {
    /// `field`, set at `set_at`.
    pub fn new(field: impl Into<String>, label: impl Into<String>, set_at: String) -> Self {
        Self {
            field: field.into(),
            set: true,
            label: label.into(),
            set_at,
        }
    }
}
