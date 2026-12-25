//! Readiness (desktop-commander-parity P11): a machine is `online` only when its broker answers
//! the capability probe in time; with its link up and its broker silent it says so, with what
//! to do; without a link it is `offline`. The judging is checked on its own, then each state as
//! `machines` reports it on a hosted hub, on the test Postgres.

use std::sync::Arc;

use devagotchi_contracts::{
    API_VERSION, BridgeError, BrokerCapabilities, RequestBody, ResponseBody, WireRequest,
    WireResponse,
};
use serde_json::{Value, json};
use tokio::sync::mpsc::Receiver;

use crate::commercial::tenancy::tests::tenants::{Hosted, Person, hosted_with};
use crate::machines::link::Links;
use crate::machines::readiness::{
    LINK_UP_BROKER_SILENT, ONLINE, Ready, SILENT_NEXT, SILENT_NOTE, judged,
};

fn capabilities() -> BrokerCapabilities {
    BrokerCapabilities {
        api_version: API_VERSION,
        version: "test-1".into(),
        os: "linux".into(),
        arch: "x86_64".into(),
        exec_policy: "granted".into(),
        shell_commands: false,
        workspace_scope: "workspace".into(),
        supported_requests: vec!["broker_capabilities".into()],
    }
}

#[test]
fn only_the_brokers_own_capabilities_make_a_linked_machine_online() {
    assert_eq!(
        judged(Some(Ok(ResponseBody::Capabilities(capabilities())))).status,
        ONLINE
    );
    for silent in [
        None,
        Some(Err(BridgeError::new("shutting_down", "closing"))),
        Some(Err(BridgeError::new("link_busy", "full"))),
    ] {
        assert_eq!(judged(silent), Ready::SILENT);
    }
    assert_eq!(Ready::SILENT.status, LINK_UP_BROKER_SILENT);
    assert_eq!(Ready::SILENT.note, Some(SILENT_NOTE));
    assert_eq!(Ready::SILENT.next, Some(SILENT_NEXT));
}

/// `name`, added and enrolled by `person`: the name it is stored under.
pub(super) async fn enrolled(hub: &Hosted, person: &mut Person, name: &str) -> String {
    let added = hub
        .call(person, "machine_add", json!({ "name": name }))
        .await;
    let added = devagotchi_mcp::outputs::payload_of(&added);
    let stored = added["manual"].as_str().unwrap();
    let stored = stored.split("--device ").nth(1).unwrap();
    let stored = stored.split(' ').next().unwrap().to_string();
    hub.enroll(
        &stored,
        added["code"].as_str().unwrap(),
        &format!("{name}-key"),
    )
    .await
    .unwrap();
    stored
}

/// The broker behind `device`'s link answering the next probe it is sent; the calls back after.
pub(super) fn answers_the_probe(
    links: Arc<Links>,
    device: String,
    mut calls: Receiver<(u64, WireRequest)>,
) -> tokio::task::JoinHandle<Receiver<(u64, WireRequest)>> {
    tokio::spawn(async move {
        let (id, asked) = calls.recv().await.unwrap();
        assert!(matches!(asked.request, RequestBody::BrokerCapabilities(_)));
        let answer = WireResponse::Ok(ResponseBody::Capabilities(capabilities()));
        links.answer_for_test(&device, id, answer);
        calls
    })
}

async fn shown(hub: &Hosted, person: &mut Person) -> Value {
    let listed = hub.call(person, "machines", json!({})).await;
    devagotchi_mcp::outputs::payload_of(&listed)["machines"][0].clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn machines_says_online_only_while_the_broker_answers() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let mut person = hub.first_connect("Claude").await;
    let stored = enrolled(&hub, &mut person, "desk").await;

    // Enrolled, no link: offline, and nothing was asked.
    let desk = shown(&hub, &mut person).await;
    assert_eq!(desk["status"], "offline", "{desk}");
    assert!(desk.get("next").is_none(), "{desk}");

    // Its link up and its broker answering the probe: online.
    let links = hub.hub.links.clone();
    let calls = links.connect_for_test(&stored);
    let broker = answers_the_probe(links.clone(), stored.clone(), calls);
    let desk = shown(&hub, &mut person).await;
    assert_eq!(desk["status"], "online", "{desk}");
    assert!(desk.get("note").is_none(), "{desk}");
    let mut calls = broker.await.unwrap();

    // The same link, its broker silent: said so within the probe's bound, with what to do.
    let began = std::time::Instant::now();
    let desk = shown(&hub, &mut person).await;
    assert!(
        began.elapsed() < std::time::Duration::from_secs(6),
        "{:?}",
        began.elapsed()
    );
    assert_eq!(desk["status"], LINK_UP_BROKER_SILENT, "{desk}");
    assert_eq!(desk["note"], SILENT_NOTE);
    assert_eq!(desk["next"], SILENT_NEXT);
    let (_, probe) = calls.recv().await.unwrap();
    assert!(matches!(probe.request, RequestBody::BrokerCapabilities(_)));
    assert!(links.connected(&stored), "a silent broker keeps its link");
}
