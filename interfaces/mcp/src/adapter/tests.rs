use super::*;

/// What an AI reads from the stdio adapter (its instructions, and every tool as
/// `tools/list` describes it) names no other product.
#[test]
fn the_adapter_names_no_other_product() {
    let adapter = BridgeAdapter::new(PathBuf::from("/nonexistent/broker.sock"));
    let mut texts = vec![adapter.get_info().instructions.unwrap_or_default()];
    for tool in BridgeAdapter::router().list_all() {
        texts.push(serde_json::to_string(&tool).unwrap());
    }
    assert!(texts.len() > 1);
    for text in texts {
        let lower = text.to_lowercase();
        for name in ["desktop commander", "desktopcommander", "desktop-commander"] {
            assert!(!lower.contains(name), "{name} in {text}");
        }
    }
}

/// An answer is one JSON text block (`crate::outputs`): no tool declares an output schema,
/// so none can refuse a field added later, and every tool's arguments stay closed.
#[test]
fn no_tool_declares_an_output_schema_and_every_input_is_closed() {
    for tool in BridgeAdapter::router().list_all() {
        assert_eq!(tool.output_schema, None, "{}", tool.name);
        if tool.input_schema.get("properties").is_some() {
            assert_eq!(
                tool.input_schema["additionalProperties"], false,
                "{}: arguments stay closed",
                tool.name
            );
        }
    }
}

#[test]
fn every_local_tool_follows_the_pattern() {
    assert_eq!(
        crate::pattern::check_tools(&crate::local_tools()),
        Vec::<String>::new()
    );
    assert_eq!(
        crate::pattern::check_instructions(INSTRUCTIONS, &crate::local_tools()),
        Vec::<String>::new()
    );
}

/// What `devagotchi mcp`'s tool list and instructions cost an AI before its first call
/// (token economy, TOK1): the baseline only shrinks (G12).
const BUDGET: devagotchi_contracts::ListCost = devagotchi_contracts::ListCost {
    tools: 41,
    tools_bytes: 56_738,
    instructions_bytes: 887,
    text_tokens: 14_407,
};

#[test]
fn the_tool_list_stays_within_its_budget() {
    let measured = crate::cost::tool_list(&BridgeAdapter::router().list_all(), INSTRUCTIONS);
    println!("devagotchi mcp tool list: {measured:?}");
    assert_eq!(
        crate::pattern::check_budget(&measured, &BUDGET),
        Vec::<String>::new()
    );
}
