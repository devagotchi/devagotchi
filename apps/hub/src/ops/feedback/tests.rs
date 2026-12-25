//! Feedback: the address a draft goes to and how the page opens it, the summary naming only
//! what the hub serves, and the page's endpoint and the tool answering one draft, the person's
//! own, over HTTP and MCP as a browser and an AI call them. On the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use std::collections::{BTreeMap, BTreeSet};

use axum::http::header;
use serde_json::{Value, json};

use super::http::FEEDBACK_GET;
use super::model::{FeedbackKind, check_address, kind_of};
use super::service::summary;
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with, refused};

#[test]
fn feedback_goes_to_an_https_address_or_one_email_and_the_page_knows_how_to_open_it() {
    for good in [
        "https://github.com/devagotchi/devagotchi/issues/new",
        "https://forms.example.com/feedback",
        "mailto:you@example.com",
        "mailto:first.last+hub@mail.example.org",
    ] {
        assert_eq!(check_address(good), Ok(()), "{good}");
    }
    for bad in [
        "http://example.com/feedback",
        "javascript:alert(1)",
        "you@example.com",
        "mailto:",
        "mailto:you",
        "mailto:a@b.com?cc=other@example.com",
        "https://",
        "https://example.com/a b",
    ] {
        assert!(check_address(bad).is_err(), "{bad}");
    }
    assert_eq!(
        kind_of("https://github.com/devagotchi/devagotchi/issues/new"),
        FeedbackKind::Github
    );
    assert_eq!(kind_of("mailto:you@example.com"), FeedbackKind::Email);
    assert_eq!(kind_of("https://github.com/devagotchi"), FeedbackKind::Web);
}

#[test]
fn the_summary_names_only_tools_the_hub_serves_and_says_what_failed() {
    let served: BTreeSet<String> = ["read_file", "run"].map(String::from).into();
    let calls: BTreeMap<String, (u64, u64)> = [
        ("read_file".to_string(), (12, 1)),
        ("run".to_string(), (3, 0)),
        ("rm -rf /home/sam".to_string(), (1, 1)),
    ]
    .into();
    let machines: BTreeMap<String, u64> = [("linux-x86_64".to_string(), 2)].into();
    let text = summary(
        "main-abc1234 on linux-aarch64, self-hosted",
        &machines,
        &calls,
        &served,
    );
    assert_eq!(
        text,
        "Hub: main-abc1234 on linux-aarch64, self-hosted\nMachines: 2 linux-x86_64\nMy calls in the last 7 days: read_file 12 (1 failed), run 3"
    );
    let none = summary(
        "dev on windows-x86_64, hosted",
        &BTreeMap::new(),
        &BTreeMap::new(),
        &served,
    );
    assert!(
        none.ends_with("Machines: none\nMy calls in the last 7 days: none"),
        "{none}"
    );
}

/// The draft as the feedback page reads it: a same-origin `GET` with the browser's session.
async fn read(hub: &Hosted, cookie: Option<&str>, site: &str) -> reqwest::Response {
    let mut request = hub
        .http
        .get(format!("{}{}", hub.url, FEEDBACK_GET.path))
        .header(header::ACCEPT, "application/json")
        .header("sec-fetch-site", site);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request.send().await.unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_page_and_the_tool_give_a_person_their_own_draft_and_send_nothing() {
    let hub = devagotchi_store::or_skip!(hosted_with(None, |_, _| json!({})));
    let mut sam = hub.first_connect("Claude").await;
    let mut kim = hub.first_connect("ChatGPT").await;
    let added = hub
        .call(&mut sam, "machine_add", json!({ "name": "laptop" }))
        .await;
    assert!(!refused(&added), "{added}");
    for _ in 0..3 {
        hub.call(&mut kim, "machines", json!({})).await;
    }
    // Sam's own machine, on Windows on Arm, which Kim's summary never counts.
    let who = devagotchi_mcp::outputs::payload_of(&hub.call(&mut sam, "whoami", json!({})).await);
    let sam_id = who["subject"].as_str().unwrap().to_string();
    let code = hub
        .devices
        .issue_owned_code(&sam_id, "sams-pc", [9; 16], 16)
        .await
        .unwrap();
    hub.devices
        .enroll("sams-pc", &code, "ab", false)
        .await
        .unwrap();
    hub.devices
        .said_platform("sams-pc", Some("windows-aarch64"))
        .await
        .unwrap();

    let answer = read(&hub, Some(&sam.cookie), "same-origin").await;
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.headers()["cache-control"], "no-store");
    let draft: Value = answer.json().await.unwrap();
    assert_eq!(
        draft["address"], "https://github.com/devagotchi/devagotchi/issues/new",
        "the site's issues, until the owner sets an address"
    );
    assert_eq!(draft["kind"], "github");
    assert_eq!(draft["link"], format!("{}/feedback", hub.url));
    let summary = draft["summary"].as_str().unwrap();
    assert!(summary.contains("machine_add 1"), "{summary}");
    assert!(summary.contains("Machines: 1 windows-aarch64"), "{summary}");
    assert!(
        !summary.contains("machines 3"),
        "never another person's calls: {summary}"
    );
    assert!(summary.contains(", hosted"), "{summary}");

    // The tool is the same action: the person's AI gets the same draft, with the page to hand over.
    let tool = hub.call(&mut sam, "give_feedback", json!({})).await;
    assert!(!refused(&tool), "{tool}");
    let from_tool = devagotchi_mcp::outputs::payload_of(&tool);
    assert_eq!(from_tool["link"], draft["link"], "{tool}");
    assert_eq!(from_tool["address"], draft["address"]);

    // The owner's address, once set on /admin, is where it goes, and the page opens an email.
    hub.accounts
        .save_hub_settings(
            "owner",
            &[("feedback.address".into(), "mailto:hub@example.com".into())],
        )
        .await
        .unwrap();
    crate::ops::settings::store::apply_saved(&hub.config, &hub.accounts)
        .await
        .unwrap();
    let set: Value = read(&hub, Some(&kim.cookie), "same-origin")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(
        (set["address"].as_str(), set["kind"].as_str()),
        (Some("mailto:hub@example.com"), Some("email"))
    );
    let kims = set["summary"].as_str().unwrap();
    assert!(kims.contains("machines 3"), "{set}");
    assert!(
        kims.contains("Machines: none"),
        "never another person's machines: {set}"
    );

    // Signed out, or from another site: refused, each saying what to do next.
    for (cookie, site, status, code) in [
        (None, "same-origin", 401, "sign_in_required"),
        (
            Some(sam.cookie.as_str()),
            "cross-site",
            403,
            "not_from_this_hub",
        ),
    ] {
        let answer = read(&hub, cookie, site).await;
        assert_eq!(answer.status(), status);
        let body: Value = answer.json().await.unwrap();
        assert_eq!(body["error"]["code"], code);
        assert!(FEEDBACK_GET.refusals.contains(&code));
        assert!(!body["error"]["next"].as_str().unwrap().is_empty());
    }
}
