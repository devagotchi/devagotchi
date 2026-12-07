use super::*;
use crate::RequestBody;
use serde_json::json;

#[test]
fn capabilities_request_is_read_only_and_takes_nothing() {
    let request: RequestBody =
        serde_json::from_value(json!({"method": "broker_capabilities", "params": {}})).unwrap();
    assert!(matches!(request, RequestBody::BrokerCapabilities(_)));
    assert_eq!(request.held_for(), std::time::Duration::ZERO);
    assert_eq!(request.target(), "");
    assert!(request.caller().is_none());
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({"method": "broker_capabilities", "params": {}})
    );
    assert!(
        serde_json::from_value::<RequestBody>(
            json!({"method": "broker_capabilities", "params": {"command": "ignored"}})
        )
        .is_err()
    );
}

/// `REQUEST_METHODS` is every method `RequestBody` reads, in its order: serde names them all
/// when it refuses one it does not know, so a new kind of request fails here until listed.
#[test]
fn request_methods_are_every_request_the_wire_reads() {
    let refused =
        serde_json::from_value::<RequestBody>(json!({"method": "no_such_request", "params": {}}))
            .unwrap_err()
            .to_string();
    let expected = refused
        .split("expected one of ")
        .nth(1)
        .unwrap_or_else(|| panic!("{refused}"));
    let methods: Vec<&str> = expected
        .split(", ")
        .map(|name| name.trim_matches('`'))
        .collect();
    assert_eq!(methods, REQUEST_METHODS, "{refused}");
}

#[test]
fn capabilities_carry_no_path_grant_or_account() {
    let schema = schemars::schema_for!(BrokerCapabilities);
    let mut fields: Vec<&str> = schema.as_value()["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "api_version",
            "arch",
            "exec_policy",
            "os",
            "shell_commands",
            "supported_requests",
            "version",
            "workspace_scope",
        ]
    );
}

#[test]
fn every_broker_method_but_the_desktops_and_the_hubs_own_is_a_tool() {
    let mut methods: Vec<_> = crate::describe::BROKER_TOOLS
        .iter()
        .map(|(_, m)| *m)
        .collect();
    methods.push("operations_changed");
    // The hub's `file_copy` sends these; no tool of their own (`transfer.rs`).
    methods.extend(["file_chunk_read", "file_chunk_write"]);
    methods.sort();
    let mut all = super::REQUEST_METHODS.to_vec();
    all.sort();
    assert_eq!(methods, all);
    let names: std::collections::BTreeSet<_> = crate::describe::BROKER_TOOLS
        .iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(names.len(), crate::describe::BROKER_TOOLS.len());
}

/// Desktop Commander's six config keys each have an answer here, under either spelling: the
/// limits an agent changes, telemetry that is already off, and the rest with a next step.
#[test]
fn every_config_key_names_who_changes_it_and_a_refusal_says_where() {
    for (given, owner) in [
        ("allowedDirectories", "operator"),
        ("blockedCommands", "operator"),
        ("defaultShell", "agent"),
        ("telemetryEnabled", "off"),
        ("fileReadLineLimit", "absent"),
        ("fileWriteLineLimit", "absent"),
        ("workspace", "operator"),
        ("exec_policy", "operator"),
        ("max_concurrent", "agent"),
        ("documents", "operator"),
    ] {
        let found = match setting_owner(given) {
            Some(SettingOwner::Agent) => "agent",
            Some(SettingOwner::AlwaysOff) => "off",
            Some(SettingOwner::Operator(_)) => "operator",
            Some(SettingOwner::Absent(_)) => "absent",
            None => "none",
        };
        assert_eq!(found, owner, "{given}");
    }
    assert_eq!(setting_owner("colour"), None);
    for key in CHANGEABLE_SETTINGS {
        assert_eq!(setting_owner(key), Some(SettingOwner::Agent), "{key}");
    }
    let refused =
        |code: &str, key: &str| ConfigRefusal::of(crate::BridgeError::new(code, "no"), key);
    let operator = refused("setting_not_changeable", "allowedDirectories");
    assert!(operator.next.unwrap().contains("broker.json"));
    let absent = refused("setting_not_supported", "fileReadLineLimit");
    assert!(absent.next.unwrap().contains("line_count"));
    let unknown = refused("setting_not_changeable", "colour");
    let next = unknown.next.unwrap();
    assert!(
        next.contains("max_concurrent") && next.contains("default_shell"),
        "{next}"
    );
    assert_eq!(refused("config_not_saved", "max_concurrent").next, None);
    assert_eq!(setting_name("defaultShell"), "default_shell");
}

/// `set_config_value`'s value is a whole number for a limit or a name for `default_shell`; the
/// broker decides which key takes which. A number still goes on the wire as a number, so an
/// older broker reads a limit's change as it did.
#[test]
fn a_setting_value_is_a_whole_number_or_a_name() {
    let set = |value: serde_json::Value| {
        serde_json::from_value::<ConfigSetInput>(json!({"key": "k", "value": value}))
            .map(|input| input.value)
    };
    assert_eq!(set(json!(8)).unwrap(), SettingValue::Number(8));
    assert_eq!(
        set(json!("pwsh")).unwrap(),
        SettingValue::Text("pwsh".into())
    );
    assert_eq!(set(json!("")).unwrap(), SettingValue::Text(String::new()));
    for refused in [
        json!(-1),
        json!(1.5),
        json!(true),
        json!(null),
        json!(["bash"]),
    ] {
        assert!(set(refused.clone()).is_err(), "{refused}");
    }
    let wire = ConfigSetInput {
        key: "max_concurrent".into(),
        value: SettingValue::Number(3),
    };
    assert_eq!(
        serde_json::to_value(&wire).unwrap(),
        json!({"key": "max_concurrent", "value": 3})
    );
}
