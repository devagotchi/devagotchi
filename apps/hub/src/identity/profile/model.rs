//! The profile's wire types (`.ai/engine/patterns/api.md`), re-exported from `identity::model`. They
//! derive `specta::Type` under the crate's `typescript` feature (`devtool/api-codegen`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The page that finishes an account (`apps/web/src/routes/(space)/welcome/`).
pub const WELCOME_PATH: &str = "/welcome";

/// `GET /api/v1/identity/profile`: the signed-in person's profile, and what Google can fill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ProfileAnswer {
    /// Their username; `None` until they choose one.
    pub username: Option<String>,
    pub name: String,
    pub email: Option<String>,
    pub email_verified: bool,
    /// The address their password signs in with, when they have one: shown, not changed here.
    pub sign_in_email: Option<String>,
    pub google: GoogleFill,
    /// Their first and last name, once given.
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    /// Whether they attested their age, and the age this account asks for (16 on a free plan,
    /// else 18; ADR 0020).
    pub age_attested: bool,
    pub age_required: u8,
    /// How many passkeys sign them in: while none, Home offers one (MFA after, never first).
    pub passkeys: u32,
    /// What their kind of account is asked (POA&M 325): the page shows only what is asked, and
    /// marks what is optional.
    pub fields: super::fields::model::FieldAsks,
}

/// Filling the profile from Google: whether this hub offers it, whether it is linked already,
/// and where to go to link it (and come back to `/welcome`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct GoogleFill {
    pub offered: bool,
    pub linked: bool,
    pub href: Option<String>,
}

/// `POST /api/v1/identity/profile`: what their kind of account says (ADR 0020, POA&M 325): the
/// username, the first and last name and the age attestation as `ProfileAnswer::fields` asks them
/// (left out or empty when not asked or optional) and, when the password does not sign in with
/// one, the address the person chose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ProfileSet {
    pub username: String,
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    pub email: Option<String>,
    #[serde(default)]
    pub age: Option<crate::identity::onboarding::model::AgeAnswer>,
}

/// `GET /api/v1/identity/username?name=`: the name to check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct UsernameQuery {
    pub name: String,
}

/// Whether a username may be taken by the person asking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct UsernameAnswer {
    /// The name as it would be kept: trimmed and lowercase.
    pub name: String,
    pub state: UsernameState,
    /// The state in words, for the field's hint.
    pub message: String,
}

/// `free` and `yours` may be taken; the rest say why not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum UsernameState {
    Free,
    Yours,
    Taken,
    Invalid,
    Reserved,
}
