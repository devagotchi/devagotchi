//! Both actual routers must expose the same machine contract.
use serde_json::Value;

fn input(tool: &rmcp::model::Tool) -> Value {
    let mut value = Value::Object(tool.input_schema.as_ref().clone());
    value.as_object_mut().unwrap().remove("title");
    if let Some(properties) = value.get_mut("properties").and_then(Value::as_object_mut) {
        properties.remove("machine");
        if matches!(
            tool.name.as_ref(),
            "write_file"
                | "edit_file"
                | "move_file"
                | "delete_file"
                | "create_directory"
                | "read_pdf"
                | "write_pdf"
                | "edit_pdf"
                | "write_xlsx"
                | "edit_xlsx"
                | "write_docx"
                | "edit_docx"
        ) {
            // The account hub binds durable retry identity; local direct IPC has no admission.
            properties.remove("idempotency_key");
        }
        if tool.name == "run" {
            // Root steps are the hub's: a person approves them there with a passkey (C6).
            properties.remove("as_root");
        }
    }
    if let Some(required) = value.get_mut("required").and_then(Value::as_array_mut) {
        required.retain(|p| p != "machine");
    }
    if value["required"].as_array().is_some_and(Vec::is_empty) {
        value.as_object_mut().unwrap().remove("required");
    }
    if value
        .get("properties")
        .and_then(Value::as_object)
        .is_some_and(serde_json::Map::is_empty)
    {
        value.as_object_mut().unwrap().remove("properties");
    }
    value
}

/// Local tools the hub does not serve yet: none. The PDF tools reached the hub with the
/// documents plan's DOC5 (`.ai/machines/archive/documents-plan.md`). This list only shrinks (G12).
const HUB_LATER: [&str; 0] = [];

#[test]
fn every_local_tool_has_the_same_contract_and_words_on_the_hub() {
    let local = devagotchi_mcp::local_tools();
    let hub = crate::clients::mcp::tools();
    for tool in &local {
        if HUB_LATER.contains(&tool.name.as_ref()) {
            assert!(
                !hub.iter().any(|t| t.name == tool.name),
                "{} is on the hub now: take it off HUB_LATER",
                tool.name
            );
            continue;
        }
        let name = if tool.name == "broker_capabilities" {
            "machine_inspect"
        } else {
            tool.name.as_ref()
        };
        let remote = hub
            .iter()
            .find(|t| t.name == name)
            .unwrap_or_else(|| panic!("missing hub tool {name}"));
        assert_eq!(tool.description, remote.description, "{name}: description");
        let mut a = tool.annotations.clone().unwrap();
        let mut b = remote.annotations.clone().unwrap();
        a.title = None;
        b.title = None;
        assert_eq!(
            serde_json::to_value(a).unwrap(),
            serde_json::to_value(b).unwrap(),
            "{name}: hints"
        );
        assert_eq!(input(tool), input(remote), "{name}: input");
    }
    for (name, _) in devagotchi_contracts::describe::BROKER_TOOLS {
        assert!(
            local.iter().any(|t| t.name == *name),
            "missing local tool {name}"
        );
    }
}

#[test]
fn hosted_heartbeat_has_only_operation_identity_and_requires_run_scope() {
    let tools = crate::clients::mcp::tools();
    let tool = tools
        .iter()
        .find(|tool| tool.name == "operation_heartbeat")
        .unwrap();
    let properties = tool.input_schema["properties"].as_object().unwrap();
    assert_eq!(properties.len(), 2);
    assert!(properties.contains_key("machine"));
    assert!(properties.contains_key("operation_id"));
    assert_eq!(tool.input_schema["additionalProperties"], false);
    assert_eq!(
        crate::identity::accounts::api_keys::scope_for("operation_heartbeat"),
        Some(crate::identity::accounts::api_keys::Scope::MachinesRun)
    );
    assert!(
        !devagotchi_mcp::local_tools()
            .iter()
            .any(|tool| tool.name == "operation_heartbeat")
    );
}
