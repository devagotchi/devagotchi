//! The hub's settings, read and saved: one path for `/admin`'s cards (`web::live`) and for the
//! app's screen (`http`), so the two cannot disagree on what is valid or what a save does. A
//! feature flag's rules are saved here too ([`save_flag`]; ADR 0027 point 1), by whoever may
//! save the settings, so every switch of the hub changes one way.

use std::collections::HashMap;

use super::model::{DeployTimeKey, SettingKind, SettingView, SettingsAnswer, SettingsGroup};
use crate::AppState;
use crate::engine::config::live::{DEPLOY_TIME, Group, Kind, SETTINGS, Value};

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

/// Keeps `rules` for the flag `key` as `person` (none: back to what its domain declares), the
/// one way a flag changes: whoever saves the settings (`settings:manage`, `flags::http`'s gate),
/// checked against the flag's type and bounds, on the home tenant's chain (`flags.changed`) and
/// in force at once in every hub process (`crate::ops::flags::service::Flags::set`). What the chain
/// recorded.
pub(crate) async fn save_flag(
    state: &AppState,
    person: &str,
    key: &str,
    rules: &[crate::ops::flags::model::Rule],
) -> Result<String, crate::ops::flags::service::Refused> {
    state.hub.config.flags().set(person, key, rules).await
}

/// At start: the sign-up rule an install starts with, kept once ([`SIGN_UP_START_ENV`],
/// [`seed_sign_up`]), then the saved settings over the config file's
/// (`super::store::apply_saved`). The flags are open on the store by then (`serve`).
pub(crate) async fn at_start(
    config: &crate::engine::config::HubConfig,
    accounts: &crate::identity::accounts::Accounts,
) -> devagotchi_contracts::BridgeResult<crate::engine::config::LiveSettings> {
    let start = std::env::var(SIGN_UP_START_ENV).ok();
    seed_sign_up(config, start.as_deref()).await?;
    super::store::apply_saved(config, accounts).await
}

/// The variable an install names who may sign up on a new hosted hub with, when it is not what
/// its build ships with (`tenancy::access::model::SIGN_UP`: invite only on the hosted service's
/// own builds, anyone in a development or CI build): one of the flag's words, `invite_only`,
/// `waiting_list` or `open`, kept once as staff's rule when none was set, changed in Cloud Admin ›
/// Sign-ups after. Not a pin: the rule staff set wins from then on.
pub const SIGN_UP_START_ENV: &str = "DEVAGOTCHI_HUB_SIGN_UP_START";

/// Keep `start` as who may sign up (the flag `tenancy.sign_up` for everyone, by `install`, on the
/// chain), when the hub hosts others, `start` names a rule, and no rule was set yet. Whether it
/// kept it.
pub(crate) async fn seed_sign_up(
    config: &crate::engine::config::HubConfig,
    start: Option<&str>,
) -> devagotchi_contracts::BridgeResult<bool> {
    use crate::commercial::tenancy::access::{Admission, model::SIGN_UP};
    let Some(start) = start.map(str::trim).filter(|start| !start.is_empty()) else {
        return Ok(false);
    };
    let Some(rule) = Admission::from_value(start).filter(|rule| rule.takes_sign_ups()) else {
        return Err(devagotchi_contracts::BridgeError::new(
            "invalid_config",
            format!("{SIGN_UP_START_ENV} is invite_only, waiting_list or open, not {start:?}"),
        ));
    };
    if !config.hosting().is_hosted() || config.flags().stored(SIGN_UP.key).is_some() {
        return Ok(false);
    }
    let rules = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Text(rule.value().into()),
    }];
    match config.flags().set("install", SIGN_UP.key, &rules).await {
        Ok(_) => Ok(true),
        Err(crate::ops::flags::service::Refused::Store(error)) => Err(error),
        Err(
            crate::ops::flags::service::Refused::Unknown(why)
            | crate::ops::flags::service::Refused::Invalid(why),
        ) => Err(devagotchi_contracts::BridgeError::new(
            "invalid_config",
            why,
        )),
    }
}
