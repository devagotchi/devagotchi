//! The profile's wire types (`.ai/patterns/api.md`), re-exported from `identity::model`. They
//! derive `specta::Type` under the crate's `typescript` feature (`devtool/api-codegen`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The page that finishes an account (`ui/src/routes/(app)/welcome/`).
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

/// `POST /api/v1/identity/profile`: the username, name and (when the password does not sign in
/// with one) the address the person chose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ProfileSet {
    pub username: String,
    pub name: String,
    pub email: Option<String>,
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
