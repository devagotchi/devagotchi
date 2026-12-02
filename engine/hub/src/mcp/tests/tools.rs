//! Every hub tool follows `.ai/patterns/mcp-tools.md` (`check_tools`): no exceptions since B4.
#[test]
fn every_hub_tool_follows_the_pattern() {
    let broken = devagotchi_mcp::pattern::check_tools(&crate::mcp::tools());
    assert!(
        broken.is_empty(),
        "every hub tool follows .ai/patterns/mcp-tools.md:\n  {}",
        broken.join("\n  ")
    );
}

/// What the hub's tool list and instructions cost an AI before its first call, with every
/// tool listed and the offers shown (token economy, TOK1): the baseline only shrinks (G12).
const BUDGET: devagotchi_contracts::ListCost = devagotchi_contracts::ListCost {
    tools: 91,
    tools_bytes: 311_197,
    instructions_bytes: 5_118,
    text_tokens: 79_077,
};

#[test]
fn the_tool_list_stays_within_its_budget() {
    let site = crate::site::builtin();
    let measured = devagotchi_mcp::cost::tool_list(
        &crate::mcp::tools(),
        &crate::mcp::handler::instructions(&site, "https://hub.example.org", true),
    );
    println!("hub tool list: {measured:?}");
    assert_eq!(
        devagotchi_mcp::pattern::check_budget(&measured, &BUDGET),
        Vec::<String>::new()
    );
}
