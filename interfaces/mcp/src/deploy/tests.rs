use rmcp::model::{ClientCapabilities, ClientConfig, ExtensionCapabilities, Implementation};
use serde_json::json;

use super::{APP_ONLY, DeployAdapter, INSTRUCTIONS, VIEWED, renders_views};

fn client(extension: bool) -> ClientConfig {
    let mut capabilities = ClientCapabilities::default();
    if extension {
        let mut extensions = ExtensionCapabilities::new();
        let settings = json!({ "mimeTypes": [devagotchi_deploy::view::MIME] });
        extensions.insert(
            devagotchi_deploy::view::EXTENSION.to_string(),
            settings.as_object().unwrap().clone(),
        );
        capabilities.extensions = Some(extensions);
    }
    ClientConfig::new(capabilities, Implementation::new("test-client", "1"))
}

#[test]
fn every_deploy_tool_follows_the_pattern() {
    let tools = crate::deploy_tools();
    assert_eq!(crate::pattern::check_tools(&tools), Vec::<String>::new());
    assert_eq!(
        crate::pattern::check_instructions(INSTRUCTIONS, &tools),
        Vec::<String>::new()
    );
    for tool in &tools {
        assert!(
            tool.name.starts_with("deploy_"),
            "{}: domain first (ADR 0024)",
            tool.name
        );
    }
}

/// What `devagotchi mcp --deploy`'s list and instructions cost an AI before its first call, as
/// a client that renders views lists them (the most): the baseline only shrinks (G12).
const BUDGET: devagotchi_contracts::ListCost = devagotchi_contracts::ListCost {
    tools: 10,
    tools_bytes: 8_584,
    instructions_bytes: 647,
    text_tokens: 2_308,
};

#[test]
fn the_deploy_tool_list_stays_within_its_budget() {
    let measured = crate::cost::tool_list(&crate::deploy_tools(), INSTRUCTIONS);
    println!("devagotchi mcp --deploy tool list: {measured:?}");
    assert_eq!(
        crate::pattern::check_budget(&measured, &BUDGET),
        Vec::<String>::new()
    );
}

#[test]
fn the_views_own_tools_are_listed_only_to_a_client_that_renders_views_and_hidden_from_its_model() {
    let plain = DeployAdapter::listed(false);
    assert!(
        plain
            .iter()
            .all(|tool| !APP_ONLY.contains(&tool.name.as_ref()))
    );
    let renders = DeployAdapter::listed(true);
    for name in APP_ONLY {
        let tool = renders.iter().find(|tool| tool.name == name).unwrap();
        let meta = serde_json::to_value(tool.meta.as_ref().unwrap()).unwrap();
        assert_eq!(meta["ui"]["visibility"], json!(["app"]), "{name}");
    }
    for name in VIEWED {
        let tool = plain.iter().find(|tool| tool.name == name).unwrap();
        let meta = serde_json::to_value(tool.meta.as_ref().unwrap()).unwrap();
        assert_eq!(
            meta["ui"]["resourceUri"],
            devagotchi_deploy::view::VIEW_URI,
            "{name}"
        );
    }
    let others = plain
        .iter()
        .filter(|tool| !VIEWED.contains(&tool.name.as_ref()));
    for tool in others {
        assert!(tool.meta.is_none(), "{} draws no view", tool.name);
    }
}

#[test]
fn a_client_renders_views_when_it_declares_the_extension_at_initialize_or_on_the_request() {
    assert!(renders_views(Some(&client(true)), None));
    assert!(!renders_views(Some(&client(false)), None));
    assert!(!renders_views(None, None));
    let mut meta = rmcp::model::RequestMetaObject::default();
    meta.insert(
        "io.modelcontextprotocol/clientCapabilities".to_string(),
        json!({ "extensions": { devagotchi_deploy::view::EXTENSION: {} } }),
    );
    assert!(renders_views(Some(&client(false)), Some(&meta)));
}

#[test]
fn the_view_resource_is_the_built_view_or_says_it_is_missing() {
    let resource = super::adapter::resource();
    assert_eq!(resource.uri, devagotchi_deploy::view::VIEW_URI);
    assert_eq!(
        resource.mime_type.as_deref(),
        Some(devagotchi_deploy::view::MIME)
    );
    assert!(super::adapter::read("ui://devagotchi/other").is_err());
    match (
        devagotchi_deploy::view::html(),
        super::adapter::read(devagotchi_deploy::view::VIEW_URI),
    ) {
        (Some(html), Ok(read)) => {
            let contents = serde_json::to_value(&read.contents[0]).unwrap();
            assert_eq!(contents["mimeType"], devagotchi_deploy::view::MIME);
            assert_eq!(contents["text"], html);
            assert_eq!(
                contents["_meta"]["ui"]["csp"],
                json!({}),
                "the view asks nothing of anywhere"
            );
        }
        (None, Err(error)) => assert!(error.message.contains("no deploy view")),
        (html, read) => panic!(
            "the view is {:?} but its read is {read:?}",
            html.map(str::len)
        ),
    }
}
