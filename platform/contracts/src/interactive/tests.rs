use super::*;
use crate::{GetInput, ListInput, ReadInput, RequestBody, StartInput, WaitInput};

fn smuggled() -> serde_json::Value {
    serde_json::json!({"account": LOCAL_ACCOUNT, "client": "forged"})
}

#[test]
fn heartbeat_receipt_contains_no_reusable_authority() {
    let receipt = HeartbeatOutput {
        operation_id: "process-1".into(),
        expires_at_ms: 123456,
    };
    assert_eq!(
        serde_json::to_value(&receipt).unwrap(),
        serde_json::json!({
            "operation_id":"process-1", "expires_at_ms":123456
        })
    );
    assert!(
        serde_json::from_value::<HeartbeatOutput>(serde_json::json!({
            "operation_id":"process-1", "expires_at_ms":123456, "authority":{}
        }))
        .is_err()
    );
}

#[test]
fn a_caller_in_a_tool_call_is_not_offered_and_a_transport_replaces_it() {
    // An AI is never shown the field...
    for schema in [
        schemars::schema_for!(StartInput),
        schemars::schema_for!(ListInput),
        schemars::schema_for!(SendInput),
        schemars::schema_for!(ResizeInput),
        schemars::schema_for!(GetInput),
        schemars::schema_for!(ReadInput),
        schemars::schema_for!(WaitInput),
        schemars::schema_for!(crate::SearchStartInput),
        schemars::schema_for!(crate::SearchReadInput),
        schemars::schema_for!(crate::SearchStopInput),
        schemars::schema_for!(crate::SearchListInput),
    ] {
        let properties = &schema.as_value()["properties"];
        assert!(properties.get("caller").is_none(), "{properties}");
    }
    // ...but one could still send it, so every transport writes its own over it.
    let hub = Caller::hub("acct-1", "session-9");
    assert_eq!(hub.account, "hub:acct-1");
    let requests = [
        (
            "operation_start",
            serde_json::json!({"idempotency_key": "k", "executable": "x",
            "args": [], "deadline_ms": 1000, "caller": smuggled()}),
        ),
        (
            "operation_list",
            serde_json::json!({"offset": 0, "limit": 1, "caller": smuggled()}),
        ),
        (
            "operation_input",
            serde_json::json!({"operation_id": "o", "caller": smuggled()}),
        ),
        (
            "operation_resize",
            serde_json::json!({"operation_id": "o", "cols": 80, "rows": 24,
            "caller": smuggled()}),
        ),
        // Observing and stopping an operation is its account's alone too.
        (
            "operation_get",
            serde_json::json!({"operation_id": "o", "caller": smuggled()}),
        ),
        (
            "operation_cancel",
            serde_json::json!({"operation_id": "o", "caller": smuggled()}),
        ),
        (
            "operation_read",
            serde_json::json!({"operation_id": "o", "caller": smuggled()}),
        ),
        (
            "operation_wait",
            serde_json::json!({"operation_id": "o", "timeout_ms": 1, "caller": smuggled()}),
        ),
    ];
    for (method, params) in requests {
        let request = serde_json::json!({"method": method, "params": params});
        let mut body: RequestBody = serde_json::from_value(request).unwrap();
        assert_eq!(body.caller().unwrap().client, "forged");
        body.set_caller(&hub);
        assert_eq!(body.caller(), Some(&hub));
    }
    let file = serde_json::json!({"method": "file_info", "params": {"path": "/x"}});
    let mut read: RequestBody = serde_json::from_value(file).unwrap();
    read.set_caller(&hub);
    assert_eq!(
        read.caller(),
        None,
        "a request with no caller field stays as it is"
    );
}

/// `shell` names the shell a `command` runs in. Absent, it is not sent, so a broker from before
/// shell choice reads such a start as it always did.
#[test]
fn a_start_names_its_shell_only_when_it_has_one() {
    let start = serde_json::json!({"idempotency_key": "k", "command": "echo hi",
        "shell": "cmd", "deadline_ms": 1000});
    let input: StartInput = serde_json::from_value(start).unwrap();
    assert_eq!(input.shell.as_deref(), Some("cmd"));
    assert_eq!(serde_json::to_value(&input).unwrap()["shell"], "cmd");
    let plain = StartInput {
        shell: None,
        ..input
    };
    assert!(serde_json::to_value(&plain).unwrap().get("shell").is_none());
    let schema = schemars::schema_for!(StartInput);
    assert!(schema.as_value()["properties"]["shell"]["description"].is_string());
}
