//! Desktop Commander parity C10: a long session picks up new tools. The hub says it announces
//! tool list changes (`tools.listChanged`), and turning on an app's switch on the connected apps
//! screen tells that app's open session `notifications/tools/list_changed` on its stream, after
//! which its `tools/list` holds the tools the switch allows; the site changing tells it again.
//! On the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use std::time::Duration;

use axum::http::header;
use serde_json::{Value, json};

use super::consent::connect_with;
use crate::commercial::tenancy::tests::tenants::hosted_with;
use crate::identity::apps::http::{IDENTITY_APP_SCOPES_SET, IDENTITY_APPS_LIST};
use crate::identity::apps::model::ConnectedApps;
use crate::identity::model::Scope;

/// Read `response` until `wanted` is in it, for at most ten seconds: an answer or a stream of
/// server-sent events stays open, so its end is never waited for.
async fn read_until(response: &mut reqwest::Response, wanted: &str) -> (bool, String) {
    let mut heard = String::new();
    let found = tokio::time::timeout(Duration::from_secs(10), async {
        while let Some(chunk) = response.chunk().await.unwrap() {
            heard.push_str(&String::from_utf8_lossy(&chunk));
            if heard.contains(wanted) {
                return true;
            }
        }
        heard.contains(wanted)
    })
    .await;
    (found == Ok(true), heard)
}

fn names(listed: &Value) -> Vec<String> {
    listed["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("a tool list: {listed}"))
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn turning_on_an_apps_switch_tells_its_open_session_and_its_list_grows() {
    let hub = devagotchi_store::or_skip!(hosted_with(None, |_, _| json!({})));
    let (mut person, _) =
        connect_with(&hub, "Claude", "mcp offline_access", &[Scope::MachinesRun]).await;

    // The hub says, at initialize, that it announces changes to its tool list.
    let mut init = hub
        .http
        .post(format!("{}/mcp", hub.url))
        .bearer_auth(&person.token)
        .header(header::ACCEPT, "application/json, text/event-stream")
        .json(
            &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": { "name": "c10", "version": "1" } } }),
        )
        .send()
        .await
        .unwrap();
    let (answered, said) = read_until(&mut init, "\"listChanged\"").await;
    assert!(answered, "initialize said: {said}");
    assert!(
        said.contains("\"tools\":{\"listChanged\":true}"),
        "initialize said: {said}"
    );

    // The app's session, with Files off: no file tools.
    let before = hub.mcp(&mut person, "tools/list", json!({})).await;
    assert!(
        !names(&before).contains(&"read_file".to_string()),
        "{before}"
    );
    let session = person.session.clone().expect("the session is open");
    // Its stream, where the hub's own messages to the client arrive.
    let mut stream = hub
        .http
        .get(format!("{}/mcp", hub.url))
        .bearer_auth(&person.token)
        .header(header::ACCEPT, "text/event-stream")
        .header("mcp-session-id", &session)
        .send()
        .await
        .unwrap();
    assert_eq!(stream.status(), 200);

    // The person turns every switch on, from the connected apps screen.
    let apps: ConnectedApps = hub
        .http
        .get(format!("{}{}", hub.url, IDENTITY_APPS_LIST.path))
        .header(header::COOKIE, &person.cookie)
        .header(header::ACCEPT, "application/json")
        .header("sec-fetch-site", "same-origin")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let every = Scope::ALL.map(|scope| scope.as_str());
    let turned = hub
        .http
        .post(format!("{}{}", hub.url, IDENTITY_APP_SCOPES_SET.path))
        .header(header::COOKIE, &person.cookie)
        .header(header::ACCEPT, "application/json")
        .header(header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .json(&json!({ "id": apps.apps[0].id, "scopes": every }))
        .send()
        .await
        .unwrap();
    assert_eq!(turned.status(), 200);

    // The open session is told, on its stream, without asking.
    let (told, heard) = read_until(&mut stream, "notifications/tools/list_changed").await;
    assert!(told, "the session heard: {heard}");

    // Listing again, it has the tools the switch allows.
    let after = hub.mcp(&mut person, "tools/list", json!({})).await;
    assert!(names(&after).contains(&"read_file".to_string()), "{after}");
    assert!(hub.hub.sessions.open() >= 1);

    // The site changing (its offers may show or hide) tells every open session too.
    crate::clients::mcp::service::follow_site(hub.hub.sessions.clone(), hub.config.site_cell());
    hub.config.site_cell().set(hub.config.site());
    let (told, heard) = read_until(&mut stream, "notifications/tools/list_changed").await;
    assert!(told, "after the site changed, the session heard: {heard}");
}
