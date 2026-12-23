//! `/.well-known/devagotchi.json`: which hub this is, read by the plugin before it signs in.

use serde_json::Value;

use super::discovery::{get, hosted};

#[tokio::test]
async fn a_hosted_hub_says_it_is_the_cloud_where_to_sign_in_and_whether_anyone_may_sign_up() {
    let hub = or_skip!(hosted());
    let (status, kind, body) = get(&hub, "/.well-known/devagotchi.json").await;
    assert_eq!(status, 200);
    assert_eq!(kind, "application/json");
    let card: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(card["schema"], "devagotchi.hub/v1");
    assert_eq!(card["edition"], "cloud");
    let url = card["url"].as_str().unwrap();
    assert_eq!(card["mcp"], format!("{url}/mcp"));
    assert_eq!(card["sign_in"], format!("{url}/auth/login"));
    assert!(
        matches!(
            card["sign_up"].as_str(),
            Some("open" | "early_access" | "closed")
        ),
        "{card}"
    );
    // Claimed or set at deploy, it offers no claim; unclaimed, only its own claim page.
    assert!(
        card["claim"].is_null() || card["claim"] == format!("{url}/claim"),
        "{card}"
    );
    assert!(!card["name"].as_str().unwrap_or_default().is_empty());
    // Unclaimed, it says beside `claim` what an AI does with the link, and never carries the code.
    if !card["claim"].is_null() {
        let said = card["claim_ai"].as_str().unwrap_or_default();
        assert!(
            said.contains("paste it to the person")
                && said.contains("one hour")
                && said.contains("not a secret")
                && said.contains("claim-link --new"),
            "{card}"
        );
        assert!(
            !body.contains("/claim#"),
            "the code is never in this document"
        );
    }
}
