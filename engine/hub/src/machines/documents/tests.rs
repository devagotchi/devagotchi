//! The PDF tools' refusals: each carries its next step, and a hub with its own accounts
//! refuses them `not_granted` before anything reaches the machine (pattern D10, until DOC6).

use devagotchi_contracts::{BridgeError, REFUSAL_RENDER_TIMEOUT};
use rmcp::Json;
use serde_json::json;

use super::mcp::{NOT_GRANTED_NEXT, refused};
use crate::tenancy::tests::tenants::{hosted_with, refused as is_refused};

#[test]
fn every_refusal_says_what_to_do_next() {
    // The family's own codes keep the contracts' next step.
    let Json(timeout) = refused(Json(BridgeError::new(REFUSAL_RENDER_TIMEOUT, "late")));
    assert_eq!(timeout.code, REFUSAL_RENDER_TIMEOUT);
    assert!(
        timeout.next.as_deref().unwrap().contains("deadline_ms"),
        "{timeout:?}"
    );
    // The hub's `not_granted` says where the tools work instead.
    let Json(denied) = refused(Json(BridgeError::new("not_granted", "no")));
    assert_eq!(denied.code, "not_granted");
    assert_eq!(denied.message, "no");
    assert_eq!(denied.next.as_deref(), Some(NOT_GRANTED_NEXT));
    // A code nobody names a step for stays without one.
    let Json(other) = refused(Json(BridgeError::new("broker_offline", "gone")));
    assert_eq!(other.next, None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_account_hub_refuses_the_pdf_tools_before_the_machine_sees_them() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let mut person = hub.first_connect("Claude").await;
    let added = hub
        .call(&mut person, "machine_add", json!({ "name": "desk" }))
        .await;
    let added = &added["structuredContent"];
    let stored = added["manual"].as_str().unwrap();
    let stored = stored.split("--device ").nth(1).unwrap();
    let stored = stored.split(' ').next().unwrap().to_string();
    hub.enroll(&stored, added["code"].as_str().unwrap(), "desk-key")
        .await
        .unwrap();
    let mut calls = hub.hub.links.connect_for_test(&stored);

    for (tool, arguments) in [
        (
            "read_pdf",
            json!({ "machine": "desk", "path": "/tmp/a.pdf" }),
        ),
        (
            "write_pdf",
            json!({ "machine": "desk", "path": "/tmp/b.pdf", "markdown": "# B" }),
        ),
        (
            "edit_pdf",
            json!({
                "machine": "desk",
                "path": "/tmp/a.pdf",
                "operations": [{ "op": "rotate", "pages": [1], "degrees": 90 }]
            }),
        ),
    ] {
        let answer = hub.call(&mut person, tool, arguments).await;
        assert!(is_refused(&answer), "{tool}: {answer}");
        let refusal = &answer["structuredContent"];
        assert_eq!(refusal["code"], "not_granted", "{tool}: {answer}");
        assert_eq!(refusal["next"], NOT_GRANTED_NEXT, "{tool}: {answer}");
    }
    assert!(
        calls.try_recv().is_err(),
        "a refused document request reached the machine"
    );

    // Each refusal is in the audit, as it happened.
    let recorded = hub.hub.audit.after(0, 1000).await.unwrap();
    let documents: Vec<(&str, &str)> = recorded
        .iter()
        .filter(|entry| entry.tool.ends_with("_pdf"))
        .map(|entry| (entry.tool.as_str(), entry.outcome.as_str()))
        .collect();
    assert_eq!(
        documents,
        [
            ("read_pdf", "not_granted"),
            ("write_pdf", "not_granted"),
            ("edit_pdf", "not_granted"),
        ]
    );
}
