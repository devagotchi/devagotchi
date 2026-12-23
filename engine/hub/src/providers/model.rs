//! Providers' types and rules, and the wire types its endpoints carry (`.ai/engine/patterns/api.md`).
//! No IO here.

use std::collections::BTreeMap;

use devagotchi_providers::{CatalogAnswer, Kind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where Cloud Admin shows the providers.
pub const PROVIDERS_PATH: &str = "/cloud/settings/providers";

/// A secret credential as it is shown: its name and the last characters it ended with, never
/// the value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SecretHint {
    pub credential: String,
    pub hint: String,
}

/// What the last check of an account said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CheckResult {
    /// Whether the provider accepted the credentials.
    pub ok: bool,
    /// What happened, in words for the operator.
    pub message: String,
    /// When (Unix seconds).
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: u64,
}

/// One account at a provider, connected to this hub.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ProviderAccountView {
    /// `prv-` and 32 hex digits.
    pub id: String,
    pub kind: Kind,
    /// Its provider's id in the catalog.
    pub provider: String,
    /// Its provider's name.
    pub provider_name: String,
    pub label: String,
    /// The credentials that are not secret, as given.
    pub settings: BTreeMap<String, String>,
    /// The secret ones, as hints only.
    pub secrets: Vec<SecretHint>,
    /// The one its kind uses (mail goes out through it, sign-in offers it).
    pub in_use: bool,
    pub check: Option<CheckResult>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub created_at: u64,
}

/// `GET /api/v1/providers`: the catalog of every kind, and the accounts connected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ProvidersAnswer {
    pub catalog: CatalogAnswer,
    pub accounts: Vec<ProviderAccountView>,
    /// Whether the person asking may change them (an operator), or only see them (staff).
    pub may_change: bool,
}

/// `POST /api/v1/providers/connect`: an account at a provider, with its credentials. Checked
/// against the provider before it is kept, unless the provider has no check of its own.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ProviderConnect {
    pub kind: Kind,
    /// The provider's id in its kind's catalog.
    pub provider: String,
    /// Its name here; the provider's name when empty.
    #[serde(default)]
    pub label: Option<String>,
    /// Each credential the catalog entry asks for, by its id.
    pub credentials: BTreeMap<String, String>,
}

/// One connected account, for a check, to put it in use, or to disconnect it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ProviderAccountRef {
    pub id: String,
}

/// A change's answer: what it did, the check it ran, and the accounts as they are now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ProvidersChanged {
    pub recorded: String,
    pub check: Option<CheckResult>,
    pub accounts: Vec<ProviderAccountView>,
}

/// A label as given, or the provider's name: trimmed, 1 to 80 printable characters.
pub fn label_for(given: Option<&str>, provider_name: &str) -> Result<String, String> {
    let label = match given.map(str::trim) {
        Some(label) if !label.is_empty() => label,
        _ => provider_name,
    };
    if label.chars().count() > 80 || label.chars().any(char::is_control) {
        return Err("A label is 1 to 80 characters on one line.".into());
    }
    Ok(label.to_string())
}

/// A new account's id from 16 random bytes.
pub fn account_id(random: [u8; 16]) -> String {
    format!("prv-{}", hex::encode(random))
}

/// Whether `id` is shaped like an account's id, before anything reads it.
pub fn is_account_id(id: &str) -> bool {
    id.len() == 36
        && id.starts_with("prv-")
        && id[4..]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The name a secret credential is sealed under: bound to its account and credential, so a
/// sealed value copied to another row does not open.
pub fn seal_name(account: &str, credential: &str) -> String {
    format!("provider:{account}:{credential}")
}
