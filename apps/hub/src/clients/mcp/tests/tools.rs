//! Every hub tool follows `.ai/clients/patterns/mcp-tools.md` (`check_tools`): no exceptions since B4.
#[test]
fn every_hub_tool_follows_the_pattern() {
    let tools = crate::clients::mcp::tools();
    let mut broken = devagotchi_mcp::pattern::check_tools(&tools);
    // The instructions with the offers shown and hidden (D8).
    let site = crate::site::builtin();
    for offered in [true, false] {
        let said =
            crate::clients::mcp::handler::instructions(&site, "https://hub.example.org", offered);
        broken.extend(devagotchi_mcp::pattern::check_instructions(&said, &tools));
    }
    assert!(
        broken.is_empty(),
        "every hub tool follows .ai/clients/patterns/mcp-tools.md:\n  {}",
        broken.join("\n  ")
    );
}

/// What the hub's tool list and instructions cost an AI before its first call, with every
/// tool listed and the offers shown (token economy, TOK1): the baseline only shrinks (G12).
/// It grew once, by `diagnostics_get` alone (703 bytes), the tool the dev build and
/// diagnostics spec's D6 adds, approved by the operator on 2026-12-02. It grew again by
/// `email_send` alone (977 bytes), the typed email tool the operator asked for in the
/// connections gateway's X4 (2026-12-03), after `connections` and `connection_call` were cut
/// to make room (236 bytes). `connection_add` (agentic factory flow F4, 1,146 bytes) came in
/// within it: the `machine` and `project` field docs every machine and board tool repeats, and
/// its own words, were cut to make room. `give_feedback` (parity A9) came in within it too, and
/// `operation_hand_off` (parity C8): the lexicon tools' enum options were described twice, in
/// the schema and in the description, and now only in the description. `file_copy` (parity C7)
/// too, and the list shrank: seven contract enums told their options in the field's doc and
/// again on each option. `ai_cli_install` (launch L15) added a tool, and the list still shrank:
/// `lexicon_handoff` takes Clyffy's bundle as JSON, read as the bundle on arrival, so the
/// bundle's whole schema is no longer in every AI's list.
const BUDGET: devagotchi_contracts::ListCost = devagotchi_contracts::ListCost {
    tools: 98,
    tools_bytes: 121_625,
    instructions_bytes: 1_958,
    text_tokens: 30_895,
};

#[test]
fn the_tool_list_stays_within_its_budget() {
    let site = crate::site::builtin();
    let measured = devagotchi_mcp::cost::tool_list(
        &crate::clients::mcp::tools(),
        &crate::clients::mcp::handler::instructions(&site, "https://hub.example.org", true),
    );
    println!("hub tool list: {measured:?}");
    assert_eq!(
        devagotchi_mcp::pattern::check_budget(&measured, &BUDGET),
        Vec::<String>::new()
    );
}
