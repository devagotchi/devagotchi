//! `set_config_value` for every key Desktop Commander's config has: each answered from the
//! contracts' table, changed, already off, or refused with the code its `next` goes with.

use super::lifecycle::account_broker;
use super::*;

pub(super) async fn set_value(
    broker: &Broker,
    key: &str,
    value: SettingValue,
) -> BridgeResult<ConfigView> {
    match broker
        .handle(RequestBody::ConfigSet(ConfigSetInput {
            key: key.into(),
            value,
        }))
        .await?
    {
        ResponseBody::Config(view) => Ok(view),
        other => panic!("{}", other.kind()),
    }
}

async fn set(broker: &Broker, key: &str, value: u64) -> BridgeResult<ConfigView> {
    set_value(broker, key, SettingValue::Number(value)).await
}

#[tokio::test]
async fn every_desktop_commander_key_is_changed_off_or_refused_with_its_owner() {
    let directory = tempfile::tempdir().unwrap();
    let broker = account_broker(&directory);
    for (key, code) in [
        ("allowedDirectories", "setting_not_changeable"),
        ("workspace", "setting_not_changeable"),
        ("blockedCommands", "setting_not_changeable"),
        ("exec_policy", "setting_not_changeable"),
        ("fileReadLineLimit", "setting_not_supported"),
        ("fileWriteLineLimit", "setting_not_supported"),
        ("colour", "setting_not_changeable"),
    ] {
        let refused = set(&broker, key, 1).await.unwrap_err();
        assert_eq!(refused.code, code, "{key}: {refused:?}");
        assert!(refused.message.contains("max_concurrent"), "{refused:?}");
        let next = ConfigRefusal::of(refused, key).next;
        assert!(
            next.is_some_and(|next| !next.is_empty()),
            "{key} says what to do next"
        );
    }
    let off = set(&broker, "telemetryEnabled", 0).await.unwrap();
    assert!(off.changed.unwrap().contains("nothing changed"));
    let on = set(&broker, "telemetry_enabled", 1).await.unwrap_err();
    assert_eq!(on.code, "setting_not_supported");
    let changed = set(&broker, "maxConcurrent", 3).await.unwrap();
    assert_eq!(
        changed.max_concurrent, 3,
        "camelCase reaches the same limit"
    );
    // A limit refuses a name, and default_shell a number: each says what it takes.
    let text = SettingValue::Text("3".into());
    let words = set_value(&broker, "max_concurrent", text.clone()).await;
    let words = words.unwrap_err();
    assert_eq!(words.code, "invalid_request", "{words:?}");
    let telemetry = set_value(&broker, "telemetry_enabled", text).await;
    assert_eq!(telemetry.unwrap_err().code, "invalid_request");
    let number = set(&broker, "defaultShell", 1).await.unwrap_err();
    assert_eq!(number.code, "invalid_request", "{number:?}");
    assert!(number.message.contains("shell's name"), "{number:?}");
    broker.shutdown().await;
}

/// `defaultShell` (Desktop Commander's name) sets the shell a command with no `shell` runs in:
/// one this machine has, live; an unknown one is refused, and "" goes back to the OS's own.
#[tokio::test]
async fn the_default_shell_is_one_this_machine_has_or_the_oss_own() {
    let directory = tempfile::tempdir().unwrap();
    let broker = account_broker(&directory);
    let before = config(&broker).await;
    assert!(!before.shells.is_empty(), "{before:?}");
    assert!(before.shells.contains(&before.default_shell), "{before:?}");
    assert!(before.changeable.iter().any(|key| key == "default_shell"));
    let last = before.shells.last().unwrap().clone();
    let named = SettingValue::Text(last.to_uppercase());
    let changed = set_value(&broker, "defaultShell", named).await.unwrap();
    assert_eq!(changed.default_shell, last);
    assert!(changed.changed.unwrap().contains(&format!("-> {last}")));
    let unknown = SettingValue::Text("tcsh".into());
    let refused = set_value(&broker, "default_shell", unknown)
        .await
        .unwrap_err();
    assert_eq!(refused.code, "invalid_request", "{refused:?}");
    assert_eq!(
        config(&broker).await.default_shell,
        last,
        "a refusal changes nothing"
    );
    let back = SettingValue::Text(String::new());
    let back = set_value(&broker, "default_shell", back).await.unwrap();
    assert_eq!(back.default_shell, before.default_shell);
    broker.shutdown().await;
}

pub(super) async fn config(broker: &Broker) -> ConfigView {
    match broker
        .handle(RequestBody::ConfigGet(ConfigGetInput {}))
        .await
        .unwrap()
    {
        ResponseBody::Config(view) => view,
        other => panic!("{}", other.kind()),
    }
}
