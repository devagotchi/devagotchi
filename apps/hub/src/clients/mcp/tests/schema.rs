//! The schemas of the hub's own tools: their answers' types held to what they write, and none
//! advertised (TOK2).

use crate::clients::mcp::schema::WhoAmI;

/// What `whoami` writes for an account with nothing optional set satisfies its answer type's
/// schema: every `required` property present (tests/clients_oauth.py once found one missing
/// through the MCP TypeScript SDK, while the schema was advertised).
#[test]
fn whoami_output_has_every_required_property() {
    let tool = crate::clients::mcp::typed_tools()
        .into_iter()
        .find(|tool| tool.name == "whoami")
        .expect("whoami is served");
    let schema = tool.output_schema.expect("whoami's answer has a type");
    let written = serde_json::to_value(WhoAmI {
        board_request_receipts: true,
        subject: "300000000000000001".into(),
        via: "hub".into(),
        name: None,
        org: None,
        provisional_until: None,
        agent: None,
        claim_code: None,
        provisional_warning: false,
        claim_url: None,
        tenant: None,
        access: None,
        waiting_since: None,
        access_note: None,
        plan: None,
        secure_url: None,
        scopes: None,
        scopes_missing: None,
        owner: false,
        human: false,
        brokers: Vec::new(),
        boards: Vec::new(),
        orgs: Vec::new(),
    })
    .unwrap();
    let required = schema["required"].as_array().expect("required properties");
    for property in required {
        let property = property.as_str().unwrap();
        assert!(
            written.get(property).is_some(),
            "whoami's schema requires {property}, which it leaves out"
        );
    }
    assert!(!required.iter().any(|p| p == "provisional_warning"));
    assert!(!required.iter().any(|p| p == "orgs"));
}

/// An answer is one JSON text block (`devagotchi_mcp::outputs`, TOK2): no tool advertises an
/// output schema, so none can refuse a field added later (claude.ai refused every `read_file`
/// the day `FileContent` gained `identity`, while one was advertised). Arguments stay closed.
#[test]
fn no_tool_advertises_an_output_schema_and_arguments_stay_closed() {
    for tool in crate::clients::mcp::tools() {
        assert_eq!(tool.output_schema, None, "{}", tool.name);
    }
    // `read_file` has no answer type of its own: it answers documents with page images (DOC7).
    assert!(crate::clients::mcp::output_schema::declared("read_file").is_none());
    assert!(crate::clients::mcp::output_schema::declared("get_file_info").is_some());
    let write_file = crate::clients::mcp::tools()
        .into_iter()
        .find(|tool| tool.name == "write_file")
        .expect("write_file is served");
    assert_eq!(
        write_file.input_schema["additionalProperties"], false,
        "arguments stay closed"
    );
}
