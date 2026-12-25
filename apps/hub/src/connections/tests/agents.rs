//! Agents call through the hub, against a stand-in service: a person connects a service, an
//! agent lists it and calls it with `connection_call`, the key reaches the service and never
//! comes back, a call cannot leave the service, another account cannot see or use it, and
//! removing it ends it.

use serde_json::json;

use super::{GOOD, connect, screen_post, stand_in, tenant};
use crate::commercial::tenancy::tests::tenants::{hosted_with, refused};
use crate::connections::http::CONNECTIONS_REMOVE;

async fn run(store: Option<&str>) {
    let hub = or_skip!(hosted_with(store, |_, _| json!({})));
    let (url, seen) = stand_in().await;
    hub.hub
        .connections
        .as_ref()
        .expect("a hub with accounts holds connections")
        .send_everything_to(&url);
    let mut alice = hub.first_connect("Claude").await;
    let mut bob = hub.first_connect("Claude").await;

    // Nothing connected: the agent is told where a person adds one.
    let none = hub.call(&mut alice, "connections", json!({})).await;
    let listed = devagotchi_mcp::outputs::payload_of(&none);
    assert_eq!(listed["connections"], json!([]));
    assert_eq!(listed["add_at"], format!("{}/connections", hub.url));

    // The person connects Resend on the screen (`screen.rs` holds the screen to its rules).
    assert_eq!(connect(&hub, &alice.cookie, "resend", "", GOOD).await, 200);

    // The agent sees the connection by name, never the key.
    let listed = hub.call(&mut alice, "connections", json!({})).await;
    assert!(!refused(&listed), "{listed}");
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(&listed)["connections"][0]["name"],
        "resend"
    );
    assert!(!listed.to_string().contains(GOOD));

    // And calls it: the key reaches the service, and is taken out of what comes back.
    let called = hub
        .call(
            &mut alice,
            "connection_call",
            json!({ "connection": "resend", "method": "post", "path": "/emails",
                    "query": { "dry run": "yes" },
                    "body": { "to": "jesse@example.com", "subject": "Hi" } }),
        )
        .await;
    assert!(!refused(&called), "{called}");
    let answer = &devagotchi_mcp::outputs::payload_of(&called);
    assert_eq!(answer["status"], 200, "{answer}");
    assert_eq!(answer["body"]["auth"], "Bearer [redacted]");
    assert_eq!(answer["body"]["path"], "/emails?dry+run=yes");
    // One audit line, outcome `ok`; the method, path and the service's status in the target
    // (AU1: a call made is never counted a failure).
    let whoami = hub.call(&mut alice, "whoami", json!({})).await;
    let subject_payload = devagotchi_mcp::outputs::payload_of(&whoami);
    let subject = subject_payload["subject"].as_str().unwrap().to_string();
    let (lines, matched) = hub
        .hub
        .audit
        .calls_of(&subject, Some("connection_call"), None, None, 10)
        .await
        .unwrap();
    assert_eq!(matched, 1, "{lines:?}");
    assert_eq!(
        (
            lines[0].outcome.as_str(),
            lines[0].operation_id.as_str(),
            lines[0].broker.as_str()
        ),
        ("ok", "POST /emails 200", "resend")
    );
    assert!(
        answer["body"]["body"]
            .as_str()
            .unwrap()
            .contains("jesse@example.com")
    );
    assert!(!called.to_string().contains(GOOD), "{called}");
    let sent = seen.0.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        sent,
        (
            "POST".into(),
            "/emails?dry+run=yes".into(),
            format!("Bearer {GOOD}")
        )
    );
    assert!(
        hub.accounts
            .connections(&tenant(&hub, &mut alice).await)
            .await
            .unwrap()[0]
            .last_used_at
            .is_some()
    );

    // A call cannot leave the service, nor use a method it does not have.
    let before = seen.0.lock().unwrap().len();
    for (method, path) in [
        ("GET", "https://evil.example/steal"),
        ("GET", "//evil.example/steal"),
        ("GET", "/../steal"),
        ("GET", "/x?key=1"),
        ("CONNECT", "/emails"),
    ] {
        let out = hub
            .call(
                &mut alice,
                "connection_call",
                json!({ "connection": "resend", "method": method, "path": path }),
            )
            .await;
        assert!(refused(&out), "{method} {path}: {out}");
    }
    assert_eq!(
        seen.0.lock().unwrap().len(),
        before,
        "none of those reached anything"
    );

    // Another account sees none of it and cannot use it.
    let theirs = hub.call(&mut bob, "connections", json!({})).await;
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(&theirs)["connections"],
        json!([])
    );
    let use_it = hub
        .call(
            &mut bob,
            "connection_call",
            json!({ "connection": "resend", "method": "GET", "path": "/domains" }),
        )
        .await;
    assert!(refused(&use_it), "{use_it}");

    // Removed: gone from the page and from the agent.
    let removed = screen_post(
        &hub,
        &alice.cookie,
        CONNECTIONS_REMOVE.path,
        json!({ "name": "resend" }),
    )
    .await;
    assert_eq!(removed.status(), 200);
    let gone = hub
        .call(
            &mut alice,
            "connection_call",
            json!({ "connection": "resend", "method": "GET", "path": "/domains" }),
        )
        .await;
    assert!(refused(&gone), "{gone}");
    assert!(
        hub.accounts
            .connections(&tenant(&hub, &mut alice).await)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_connection_is_called_through_the_hub_and_its_key_never_leaves_it() {
    run(None).await;
}
