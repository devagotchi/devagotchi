use super::{CARDS, MIME, read, resources, with_card};

#[test]
fn every_card_is_a_listed_mcp_app_whose_page_is_whole() {
    let listed = resources();
    assert_eq!(listed.len(), CARDS.len());
    for (card, resource) in CARDS.iter().zip(&listed) {
        assert_eq!(resource.uri, card.uri);
        assert_eq!(resource.mime_type.as_deref(), Some(MIME));
        let read = read(card.uri, "https://hub.example/").expect(card.uri);
        let page = serde_json::to_value(&read.contents[0]).unwrap();
        assert_eq!(page["mimeType"], MIME);
        let text = page["text"].as_str().unwrap();
        // Its style and bridge are in it, the hub's address is a JSON string, nothing is left
        // to fill and nothing is fetched from anywhere.
        assert!(
            text.contains("ui/initialize") && text.contains("--accent: #a8370b"),
            "{}",
            card.uri
        );
        assert!(
            text.contains(r#"const HUB = "https://hub.example";"#),
            "{}",
            card.uri
        );
        assert!(!text.contains("{{"), "{}", card.uri);
        for remote in [
            "src=\"http",
            "href=\"http",
            "@import",
            "fetch(",
            "XMLHttpRequest",
        ] {
            assert!(!text.contains(remote), "{} {remote}", card.uri);
        }
    }
    assert!(read("ui://hub/nothing", "https://hub.example").is_none());
}

#[test]
fn a_hub_address_cannot_break_out_of_its_string_or_its_script() {
    let read = read(CARDS[0].uri, "https://x.example/\";alert(1);</script><b>").unwrap();
    let text = serde_json::to_value(&read.contents[0]).unwrap()["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        text.contains(r#"const HUB = "https://x.example/\";alert(1);\u003c/script>\u003cb>";"#),
        "{text}"
    );
    assert_eq!(text.matches("</script>").count(), 1, "{text}");
}

#[test]
fn the_tools_a_card_draws_name_it_and_the_rest_are_unchanged() {
    let tool = |name: &'static str| {
        rmcp::model::Tool::new(name, "", std::sync::Arc::new(serde_json::Map::new()))
    };
    let machines = serde_json::to_value(with_card(tool("machines"))).unwrap();
    assert_eq!(machines["_meta"]["ui"]["resourceUri"], "ui://hub/machines");
    assert_eq!(
        machines["_meta"]["openai/outputTemplate"],
        "ui://hub/machines"
    );
    let usage = serde_json::to_value(with_card(tool("get_usage_stats"))).unwrap();
    assert_eq!(usage["_meta"]["ui"]["resourceUri"], "ui://hub/usage");
    for asking in ["request_access", "approval_request", "connection_add"] {
        let tool = serde_json::to_value(with_card(tool(asking))).unwrap();
        assert_eq!(
            tool["_meta"]["ui"]["resourceUri"], "ui://hub/ask",
            "{asking}"
        );
    }
    let run = serde_json::to_value(with_card(tool("run"))).unwrap();
    assert!(run.get("_meta").is_none(), "{run}");
}
