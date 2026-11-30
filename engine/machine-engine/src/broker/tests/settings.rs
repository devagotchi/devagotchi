//! `set_config_value` for every key Desktop Commander's config has: each answered from the
//! contracts' table, changed, already off, or refused with the code its `next` goes with.

use super::lifecycle::account_broker;
use super::*;

async fn set(broker: &Broker, key: &str, value: u64) -> BridgeResult<ConfigView> {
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

#[tokio::test]
async fn every_desktop_commander_key_is_changed_off_or_refused_with_its_owner() {
    let directory = tempfile::tempdir().unwrap();
    let broker = account_broker(&directory);
    for (key, code) in [
        ("allowedDirectories", "setting_not_changeable"),
        ("workspace", "setting_not_changeable"),
        ("blockedCommands", "setting_not_changeable"),
        ("exec_policy", "setting_not_changeable"),
        ("defaultShell", "setting_not_supported"),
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
    broker.shutdown().await;
}
