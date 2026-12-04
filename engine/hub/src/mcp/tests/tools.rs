//! Every hub tool follows `.ai/patterns/mcp-tools.md` (`check_tools`): no exceptions since B4.
#[test]
fn every_hub_tool_follows_the_pattern() {
    let tools = crate::mcp::tools();
    let mut broken = devagotchi_mcp::pattern::check_tools(&tools);
    // The instructions with the offers shown and hidden (D8).
    let site = crate::site::builtin();
    for offered in [true, false] {
        let said = crate::mcp::handler::instructions(&site, "https://hub.example.org", offered);
        broken.extend(devagotchi_mcp::pattern::check_instructions(&said, &tools));
    }
    assert!(
        broken.is_empty(),
        "every hub tool follows .ai/patterns/mcp-tools.md:\n  {}",
        broken.join("\n  ")
    );
}

/// What the hub's tool list and instructions cost an AI before its first call, with every
/// tool listed and the offers shown (token economy, TOK1): the baseline only shrinks (G12).
/// It grew once, by `diagnostics_get` alone (703 bytes), the tool the dev build and
/// diagnostics spec's D6 adds, approved by the operator on 2026-12-02.
const BUDGET: devagotchi_contracts::ListCost = devagotchi_contracts::ListCost {
    tools: 92,
    tools_bytes: 123_675,
    instructions_bytes: 1_958,
    text_tokens: 31_407,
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
