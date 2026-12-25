//! The friendly address's wire types (`.ai/engine/patterns/api.md`, POA&M 322): what Cloud Admin's
//! invite form asks while staff type, what the engine answers, and what accepting the invite left;
//! and the labels proposed from who an invite is for. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// The most characters a proposed label takes from a name, leaving room for `-2` to `-9`.
const PROPOSED_MAX: usize = 40;
/// The highest number a proposed label is given when the plain one is taken.
const NUMBERED_TO: u8 = 9;

/// `POST /api/v1/tenancy/invites/address`: the friendly address for the space an invite makes, as
/// Cloud Admin's invite form asks it while staff type: the label typed, or with none, one proposed
/// from who the invite is for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InviteAddressIn {
    /// The label typed (`grace-hopper`); empty: propose one from `name`, else from `email`.
    #[serde(default)]
    pub label: String,
    /// Who the invite is for, as its label says: a person's name or a company's.
    #[serde(default)]
    pub name: String,
    /// Their email, when the invite is sent to them.
    #[serde(default)]
    pub email: String,
    /// The plan the invite gives; `None`: the site's default plan.
    #[serde(default)]
    pub plan: Option<String>,
}

/// Where a friendly address stands now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum AddressState {
    /// Nobody holds it: the space gets it when the invite is accepted, unless it is taken first.
    Free,
    /// Another space holds it.
    Taken,
    /// A name this hub or its site keeps, or one holding a word it does not allow.
    Reserved,
    /// Not the shape of an address's first part.
    Invalid,
    /// The plan gives each space a random address only.
    NotInPlan,
    /// Nothing typed, and nothing to propose one from yet.
    Empty,
    /// This hub gives spaces no addresses of their own.
    NotOffered,
}

/// `tenancy_invite_address`'s answer: the label, the whole address the customer will use, where it
/// stands and its words for the field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteAddress {
    /// The label as it is kept, lowercase: the one typed, or the one proposed; empty for none.
    pub label: String,
    /// The whole address: `https://grace-hopper.hub.example.com`; `None` when the label is none.
    pub address: Option<String>,
    pub state: AddressState,
    /// The state in words, for the field's hint.
    pub message: String,
    /// Whether the engine proposed the label (none was typed).
    pub proposed: bool,
}

/// What became of the friendly address an invite proposed, once it was accepted (POA&M 322): the
/// space answers at it, or keeps the address it had, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SpaceAddress {
    /// The address the invite proposed, whole.
    pub proposed: String,
    /// Whether the space answers at it now.
    pub given: bool,
    /// Where the space answers: the address proposed when given, else the one it keeps.
    pub answers: Option<String>,
    /// What happened, in words: where the space answers, and when not at the address proposed, why.
    pub message: String,
}

/// A label made from `text` for an address: accents dropped, lowercase, apostrophes left out, every
/// other run of what is not a letter or digit one hyphen, at most 40 characters; empty when it
/// keeps fewer than three letters and digits (`Grace Hopper` is `grace-hopper`, `Zoë's Café` is
/// `zoes-cafe`).
pub fn label_from(text: &str) -> String {
    let mut label = String::new();
    let folded = text
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase);
    for c in folded {
        if label.len() >= PROPOSED_MAX {
            break;
        }
        if c.is_ascii_alphanumeric() {
            label.push(c);
        } else if matches!(c, '\'' | '\u{2019}') {
            continue;
        } else if !label.is_empty() && !label.ends_with('-') {
            label.push('-');
        }
    }
    let label = label.trim_end_matches('-').to_string();
    if label.bytes().filter(u8::is_ascii_alphanumeric).count() < 3 {
        return String::new();
    }
    label
}

/// The labels to propose for who an invite is for, in order: from `name` (an address typed there
/// counts by its part before the `@`), else from the part of `email` before its `@`, then the same
/// numbered for when it is taken: `grace-hopper`, `grace-hopper-2` to `grace-hopper-9`. Empty when
/// neither gives a label.
pub fn proposals(name: &str, email: &str) -> Vec<String> {
    let before_at = |text: &str| {
        text.trim()
            .split('@')
            .next()
            .unwrap_or_default()
            .to_string()
    };
    let name = name.trim();
    let from_name = if crate::identity::names::looks_like_email(name) {
        label_from(&before_at(name))
    } else {
        label_from(name)
    };
    let base = if from_name.is_empty() {
        label_from(&before_at(email))
    } else {
        from_name
    };
    if base.is_empty() {
        return Vec::new();
    }
    std::iter::once(base.clone())
        .chain((2..=NUMBERED_TO).map(|n| format!("{base}-{n}")))
        .collect()
}
