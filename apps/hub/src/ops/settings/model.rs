//! Settings' wire types (`.ai/engine/patterns/api.md`): the settings the hub reads while it runs
//! (`crate::engine::config::live`), as Cloud Admin → Settings → Service shows and saves them. No IO here.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where Cloud Admin shows the hub's settings.
pub const SETTINGS_PATH: &str = "/cloud/settings/service";

/// What kind of value a setting takes, and what it may be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SettingKind {
    /// A whole number from `min` to `max`, in `unit`.
    Number {
        #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
        min: i64,
        #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
        max: i64,
        unit: String,
    },
    /// On or off.
    Switch,
    /// Text of at most `max` characters; empty means the default, which `empty` says in words.
    Text {
        #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
        max: u32,
        placeholder: String,
        empty: String,
    },
}

/// One setting, with the value in force.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SettingView {
    /// Its key in the config file and in Postgres (`passwords.min_length`).
    pub key: String,
    pub label: String,
    pub help: String,
    pub kind: SettingKind,
    /// The value in force, as a form sends it: a number's digits, `on` or `off`, the text.
    pub value: String,
    /// Set by the hub's configuration, so shown and not changed here: where to change it.
    pub pinned: Option<String>,
}

/// A group of settings, saved together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SettingsGroup {
    pub id: String,
    pub title: String,
    pub help: String,
    pub settings: Vec<SettingView>,
}

/// A key set when the hub is deployed, and why it is not changed from a screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DeployTimeKey {
    pub key: String,
    pub why: String,
}

/// The hub's settings as this person sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SettingsAnswer {
    pub groups: Vec<SettingsGroup>,
    /// What is set when the hub is deployed instead, and why.
    pub deploy_time: Vec<DeployTimeKey>,
    /// Whether this person may change them: the hub's owner or an operator. Staff see them.
    pub can_change: bool,
}

/// A group's values, every one of them (a switch as `on` or `off`); saved all or none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SettingsSave {
    pub group: String,
    pub values: BTreeMap<String, String>,
}

/// After a save: the settings now in force, and the keys that changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SettingsSaved {
    pub settings: SettingsAnswer,
    pub changed: Vec<String>,
}
