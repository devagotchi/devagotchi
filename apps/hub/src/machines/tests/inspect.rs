//! `machine_inspect` over HTTP on a hosted hub, on the test Postgres: a machine with its link
//! up and its broker silent is `link_up_broker_silent` in `machines` (`machines::readiness` asked it);
//! what its broker can do is the broker's to say, within 3 seconds, and every way it does not
//! is named and audited as it happened.

use std::{sync::Arc, time::Duration};

use devagotchi_contracts::{
    API_VERSION, BrokerCapabilities, RequestBody, ResponseBody, WireRequest, WireResponse,
};
use serde_json::{Value, json};
use tokio::{sync::mpsc::Receiver, task::JoinHandle};

use crate::{
    commercial::tenancy::tests::tenants::{Hosted, Person, hosted_with, refused},
    machines::link::Links,
};

type Calls = Receiver<(u64, WireRequest)>;

fn capabilities() -> BrokerCapabilities {
    BrokerCapabilities {
        api_version: API_VERSION,
        version: "test-1".into(),
        os: "linux".into(),
        arch: "aarch64".into(),
        exec_policy: "granted".into(),
        shell_commands: false,
        workspace_scope: "workspace".into(),
        supported_requests: vec!["broker_capabilities".into(), "operation_start".into()],
    }
}

async fn inspect(hub: &Hosted, person: &mut Person, machine: &str) -> Value {
    hub.call(person, "machine_inspect", json!({ "machine": machine }))
        .await
}

fn code(answer: &Value) -> String {
    assert!(refused(answer), "{answer}");
    devagotchi_mcp::outputs::payload_of(answer)["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// The machine's broker answering the next call it is sent with `answer`; the calls back after.
fn broker_answers(
    links: Arc<Links>,
    device: String,
    mut calls: Calls,
    answer: BrokerCapabilities,
) -> JoinHandle<Calls> {
    tokio::spawn(async move {
        let (id, asked) = calls.recv().await.unwrap();
        assert!(matches!(asked.request, RequestBody::BrokerCapabilities(_)));
        let response = WireResponse::Ok(ResponseBody::Capabilities(answer));
        links.answer_for_test(&device, id, response);
        calls
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn inspection_asks_the_broker_and_says_why_not_without_guessing() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let mut person = hub.first_connect("Claude").await;

    // A name the caller has no machine by.
    let answer = inspect(&hub, &mut person, "nowhere").await;
    assert_eq!(code(&answer), "unknown_broker");

    // Its own machine, joined, with no link running.
    let added = hub
        .call(&mut person, "machine_add", json!({ "name": "desk" }))
        .await;
    let added = &devagotchi_mcp::outputs::payload_of(&added);
    let stored = added["manual"].as_str().unwrap();
    let stored = stored.split("--device ").nth(1).unwrap();
    let stored = stored.split(' ').next().unwrap().to_string();
    hub.enroll(&stored, added["code"].as_str().unwrap(), "desk-key")
        .await
        .unwrap();
    let answer = inspect(&hub, &mut person, "desk").await;
    assert_eq!(code(&answer), "broker_offline");

    // Its link up and its broker silent: `machines` asked it (the probe, unanswered) and says
    // so, the inspection says unknown after its 3 seconds, and the link stays.
    let mut calls = hub.hub.links.connect_for_test(&stored);
    let listed = hub.call(&mut person, "machines", json!({})).await;
    let shown = &devagotchi_mcp::outputs::payload_of(&listed)["machines"][0];
    assert_eq!(shown["status"], "link_up_broker_silent", "{listed}");
    assert!(
        shown["next"].as_str().is_some_and(|next| !next.is_empty()),
        "{listed}"
    );
    let (_, probe) = calls.recv().await.unwrap();
    assert!(matches!(probe.request, RequestBody::BrokerCapabilities(_)));
    let began = std::time::Instant::now();
    let answer = inspect(&hub, &mut person, "desk").await;
    assert_eq!(code(&answer), "inspection_timeout");
    let waited = began.elapsed();
    assert!(
        waited >= Duration::from_secs(3) && waited < Duration::from_secs(10),
        "{waited:?}"
    );
    let (_, asked) = calls.recv().await.unwrap();
    assert!(matches!(asked.request, RequestBody::BrokerCapabilities(_)));
    assert!(hub.hub.links.connected(&stored));

    // Its broker answers: that answer, as it came, held to the tool's output schema.
    let links = hub.hub.links.clone();
    let broker = broker_answers(links.clone(), stored.clone(), calls, capabilities());
    let answer = inspect(&hub, &mut person, "desk").await;
    assert!(!refused(&answer), "{answer}");
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(&answer),
        serde_json::to_value(capabilities()).unwrap()
    );
    let calls = broker.await.unwrap();

    // A broker on another API version is not a ready one.
    let mut other = capabilities();
    other.api_version += 1;
    let broker = broker_answers(links, stored.clone(), calls, other);
    let answer = inspect(&hub, &mut person, "desk").await;
    assert_eq!(code(&answer), "api_version");
    broker.await.unwrap();

    // Every one is in the audit, as it happened, newest first for the caller; the chain holds.
    let recent = hub
        .call(
            &mut person,
            "get_recent_tool_calls",
            json!({ "tool": "machine_inspect", "max_results": 10 }),
        )
        .await;
    let outcomes_payload = devagotchi_mcp::outputs::payload_of(&recent);
    let outcomes: Vec<&str> = outcomes_payload["calls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|call| call["outcome"].as_str().unwrap())
        .collect();
    assert_eq!(
        outcomes,
        [
            "api_version",
            "ok",
            "inspection_timeout",
            "broker_offline",
            "unknown_broker"
        ],
        "{recent}"
    );
    let recorded = hub.hub.audit.after(0, 1000).await.unwrap();
    let inspections: Vec<(&str, &str)> = recorded
        .iter()
        .filter(|entry| entry.tool == "machine_inspect")
        .map(|entry| (entry.broker.as_str(), entry.outcome.as_str()))
        .collect();
    assert_eq!(
        inspections,
        [
            ("nowhere", "unknown_broker"),
            ("desk", "broker_offline"),
            ("desk", "inspection_timeout"),
            ("desk", "ok"),
            ("desk", "api_version"),
        ]
    );
    let chain = hub.hub.audit.verify().await.unwrap();
    assert!(chain.ok && chain.entries >= 5, "{chain:?}");
}
