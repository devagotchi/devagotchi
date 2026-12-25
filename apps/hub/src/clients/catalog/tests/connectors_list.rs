use devagotchi_connectors as connectors;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn it_gives_every_client_this_hubs_address_with_nothing_left_to_fill() {
    let hub = or_skip!(crate::commercial::tenancy::tests::tenants::hosted_with(
        None,
        |_, _| { serde_json::json!({}) }
    ));
    let address = format!("{}/mcp", hub.url);
    let response = hub
        .get(super::super::http::CONNECTORS_LIST.path, None)
        .await;
    assert_eq!(response.status(), 200);
    assert_eq!(
        response.headers()["cache-control"],
        "public, max-age=300",
        "the answer depends only on the catalog and the hub's address"
    );
    let answer: serde_json::Value = response.json().await.unwrap();
    assert_eq!(answer["schema"], connectors::ANSWER_SCHEMA);
    assert_eq!(answer["mcp_url"], address);
    let list = answer["connectors"].as_array().unwrap();
    assert_eq!(list.len(), connectors::all().len());
    let codex = list.iter().find(|c| c["id"] == "codex-cli").unwrap();
    assert_eq!(codex["proof"], "ci");
    assert!(
        codex["command"].as_str().unwrap().contains(&address),
        "{codex}"
    );
    let claude = list.iter().find(|c| c["id"] == "claude-code").unwrap();
    let steps = claude["plugin"]["steps"].as_array().unwrap();
    assert!(
        steps
            .iter()
            .any(|step| step == &format!("Hub address, when it asks: {}", hub.url)),
        "{claude}"
    );
    let text = answer.to_string();
    for placeholder in ["{url}", "{name}", "{hub}"] {
        assert!(!text.contains(placeholder), "{placeholder} left in {text}");
    }
}
