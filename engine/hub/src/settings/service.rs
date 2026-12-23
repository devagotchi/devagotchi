//! The hub's settings, read and saved: one path for `/admin`'s cards (`web::live`) and for the
//! app's screen (`http`), so the two cannot disagree on what is valid or what a save does.

use std::collections::HashMap;

use super::model::{DeployTimeKey, SettingKind, SettingView, SettingsAnswer, SettingsGroup};
use crate::AppState;
use crate::config::live::{DEPLOY_TIME, Group, Kind, SETTINGS, Value};

/// Why a save was refused.
pub(crate) enum SaveRefused {
    /// A value is not what its setting takes: every reason, nothing saved.
    Invalid(Vec<String>),
    /// The store failed; logged.
    Store,
}

/// The settings in force, grouped, with what is pinned by the configuration and why.
pub(crate) fn answer(state: &AppState, can_change: bool) -> SettingsAnswer {
    let config = &state.hub.config;
    let live = config.live();
    let pinned = config.pinned();
    let groups = Group::ALL
        .iter()
        .map(|&group| SettingsGroup {
            id: group.id().into(),
            title: group.title().into(),
            help: group.help().into(),
            settings: SETTINGS
                .iter()
                .filter(|setting| setting.group == group)
                .map(|setting| SettingView {
                    key: setting.key.into(),
                    label: setting.label.into(),
                    help: setting.help.into(),
                    kind: match setting.kind {
                        Kind::Number { min, max, unit } => SettingKind::Number {
                            min,
                            max,
                            unit: unit.into(),
                        },
                        Kind::Switch => SettingKind::Switch,
                        Kind::Text {
                            max,
                            placeholder,
                            empty,
                            ..
                        } => SettingKind::Text {
                            max: u32::try_from(max).unwrap_or(u32::MAX),
                            placeholder: placeholder.into(),
                            empty: empty.into(),
                        },
                    },
                    value: live
                        .get(setting.key)
                        .map(|value| value.text())
                        .unwrap_or_default(),
                    pinned: pinned.contains(setting.key).then(|| match setting.env {
                        Some(env) => format!(
                            "Set by this hub's configuration ({} or {env}). Change it there, or remove it there to set it here.",
                            setting.key
                        ),
                        None => format!(
                            "Set by this hub's configuration ({}). Change it there, or remove it there to set it here.",
                            setting.key
                        ),
                    }),
                })
                .collect(),
        })
        .collect();
    SettingsAnswer {
        groups,
        deploy_time: DEPLOY_TIME
            .iter()
            .map(|(key, why)| DeployTimeKey {
                key: (*key).into(),
                why: (*why).into(),
            })
            .collect(),
        can_change,
    }
}

/// Saves `group` from `values` (a form's fields; a switch left out is off) as `person`: every
/// setting of the group that the configuration does not pin, all or none, in force at once for
/// every part of the hub. The keys that changed.
pub(crate) async fn save_group(
    state: &AppState,
    person: &str,
    group: Group,
    values: &HashMap<String, String>,
) -> Result<Vec<String>, SaveRefused> {
    let Some(hub) = &state.passkeys else {
        return Err(SaveRefused::Store);
    };
    let config = &state.hub.config;
    let checked = super::web::live::read_form(group, values, config.pinned())
        .map_err(SaveRefused::Invalid)?;
    let now = config.live();
    let changes: Vec<(String, String)> = checked
        .into_iter()
        .filter(|(setting, value)| now.get(setting.key).as_ref() != Some(value))
        .map(|(setting, value): (_, Value)| (setting.key.to_string(), value.text()))
        .collect();
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let accounts = hub.accounts();
    if let Err(error) = accounts.save_hub_settings(person, &changes).await {
        tracing::error!(target: "hub", "saving settings: {error}");
        return Err(SaveRefused::Store);
    }
    if let Err(error) = super::store::apply_saved(config, accounts).await {
        tracing::error!(target: "hub", "applying settings: {error}");
        return Err(SaveRefused::Store);
    }
    Ok(changes.into_iter().map(|(key, _)| key).collect())
}
