//! The add-a-machine screen's typed API over HTTP, as the screen calls it: adding a machine
//! from the hub's own page gives `machine_add`'s lines and is audited; the readiness poll walks
//! not joined, joined and not connected, online while its broker answers, and connected with its
//! broker silent; and the refusals: another site, no session, a bad name. Another person's poll
//! for the same name learns nothing. The screen's button and the AI's tool write the same audit
//! line (F3). On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`).

use axum::http::header;
use serde_json::{Value, json};

use super::readiness::answers_the_probe;
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with, refused};
use crate::machines::http::{MACHINES_ADD, MACHINES_READY_GET};
use crate::machines::model::{MachineReady, ReadyState};

/// The add, as `call()` posts it from the screen; `from_page: false` is another site's.
async fn add(
    hub: &Hosted,
    cookie: Option<&str>,
    from_page: bool,
    body: Value,
) -> reqwest::Response {
    let mut request = hub
        .http
        .post(format!("{}{}", hub.url, MACHINES_ADD.path))
        .header(header::ACCEPT, "application/json")
        .json(&body);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request = if from_page {
        request
            .header(header::ORIGIN, &hub.url)
            .header("sec-fetch-site", "same-origin")
    } else {
        request
            .header(header::ORIGIN, "https://elsewhere.example")
            .header("sec-fetch-site", "cross-site")
    };
    request.send().await.unwrap()
}

/// The readiness poll, a same-origin `GET` from the screen.
async fn ready(hub: &Hosted, cookie: &str, name: &str) -> MachineReady {
    let response = hub
        .http
        .get(format!(
            "{}{}",
            hub.url,
            MACHINES_READY_GET.path.replace("{name}", name)
        ))
        .header(header::COOKIE, cookie)
        .header(header::ACCEPT, "application/json")
        .header("sec-fetch-site", "same-origin")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["cache-control"], "no-store");
    response.json().await.unwrap()
}

async fn refusal(response: reqwest::Response) -> (u16, String) {
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap();
    let code = body["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(MACHINES_ADD.refusals.contains(&code.as_str()), "{body}");
    assert!(
        body["error"]["next"]
            .as_str()
            .is_some_and(|next| !next.is_empty()),
        "{body}"
    );
    (status, code)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_machine_added_on_the_screen_is_watched_until_its_broker_answers() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let person = hub.first_connect("Claude").await;
    let cookie = person.cookie.clone();

    // Refused: another site, no session, a name the hub does not take.
    let body = json!({ "name": "desk" });
    assert_eq!(
        refusal(add(&hub, Some(&cookie), false, body.clone()).await).await,
        (403, "not_from_this_hub".into())
    );
    assert_eq!(
        refusal(add(&hub, None, true, body.clone()).await).await,
        (401, "sign_in_required".into())
    );
    assert_eq!(
        refusal(add(&hub, Some(&cookie), true, json!({ "name": "-no-" })).await).await,
        (400, "invalid_name".into())
    );

    // Added: the lines machine_add gives, with no secret in the one a person runs.
    let added = add(&hub, Some(&cookie), true, body).await;
    assert_eq!(added.status(), 200);
    let added: Value = added.json().await.unwrap();
    let linux = added["linux"].as_str().unwrap();
    assert!(linux.ends_with("/add/desk | sh"), "{added}");
    assert!(
        added["windows"].as_str().unwrap().contains("/add/desk.ps1"),
        "{added}"
    );
    assert_eq!(added["approve"], format!("{}/device", hub.url));
    let audited = hub.hub.audit.after(0, 1000).await.unwrap();
    assert_eq!(
        audited
            .iter()
            .filter(|entry| entry.tool == "machine_add" && entry.outcome == "ok")
            .count(),
        1
    );

    // Not joined yet: what to do next.
    let now = ready(&hub, &cookie, "desk").await;
    assert_eq!(now.state, ReadyState::NotEnrolled);
    assert!(now.next.is_some());

    // Joined, no link: offline.
    let stored = added["manual"].as_str().unwrap();
    let stored = stored.split("--device ").nth(1).unwrap();
    let stored = stored.split(' ').next().unwrap().to_string();
    hub.enroll(&stored, added["code"].as_str().unwrap(), "desk-key")
        .await
        .unwrap();
    assert_eq!(
        ready(&hub, &cookie, "desk").await.state,
        ReadyState::Offline
    );

    // Its link up and its broker answering: online, nothing left to do.
    let links = hub.hub.links.clone();
    let calls = links.connect_for_test(&stored);
    let broker = answers_the_probe(links.clone(), stored.clone(), calls);
    let online = ready(&hub, &cookie, "desk").await;
    assert_eq!(online.state, ReadyState::Online, "{online:?}");
    assert_eq!(online.next, None);
    let mut calls = broker.await.unwrap();

    // Its broker silent: said so, with what to do.
    let silent = ready(&hub, &cookie, "desk").await;
    assert_eq!(silent.state, ReadyState::LinkUpBrokerSilent);
    assert!(silent.next.is_some());
    calls.recv().await.unwrap();

    // Someone else asking after the same name learns nothing about this one.
    let other = hub.first_connect("Codex").await;
    assert_eq!(
        ready(&hub, &other.cookie, "desk").await.state,
        ReadyState::NotEnrolled
    );
}

/// F3: the screen's button (`machines_add`, from the person's browser session) and the AI's
/// tool (`machine_add`, with the AI's token) are one action, so each call writes the same audit
/// line: the tool's name, no place, the machine's name as the hub keeps it (trimmed and
/// lowercase) as its target, and `ok` or the refusal's code. The actor is the caller each
/// driver knows.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_button_and_the_tool_write_the_same_audit_line() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let mut person = hub.first_connect("Claude").await;
    let cookie = person.cookie.clone();
    let tool = MACHINES_ADD.ai.tool().expect("machines_add is a tool").tool;
    assert_eq!(
        (tool, MACHINES_ADD.audit_name()),
        ("machine_add", "machine_add")
    );
    let start = hub
        .hub
        .audit
        .after(0, 1000)
        .await
        .unwrap()
        .last()
        .map_or(0, |entry| entry.seq);

    // The button: a name the hub keeps, then one it refuses.
    let pressed = add(&hub, Some(&cookie), true, json!({ "name": " Desk " })).await;
    assert_eq!(pressed.status(), 200);
    assert_eq!(
        refusal(add(&hub, Some(&cookie), true, json!({ "name": "-no-" })).await).await,
        (400, "invalid_name".into())
    );
    // The tool: the same two.
    let called = hub
        .call(&mut person, tool, json!({ "name": " Laptop " }))
        .await;
    assert!(!refused(&called), "{called}");
    let wrong = hub.call(&mut person, tool, json!({ "name": "-NO-" })).await;
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(&wrong)["code"],
        "invalid_name",
        "{wrong}"
    );

    let lines: Vec<_> = hub
        .hub
        .audit
        .after(start, 1000)
        .await
        .unwrap()
        .into_iter()
        .filter(|entry| ["desk", "laptop", "-no-"].contains(&entry.operation_id.as_str()))
        .collect();
    let seen: Vec<_> = lines
        .iter()
        .map(|entry| {
            (
                entry.tool.as_str(),
                entry.broker.as_str(),
                entry.operation_id.as_str(),
                entry.outcome.as_str(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("machine_add", "", "desk", "ok"),
            ("machine_add", "", "-no-", "invalid_name"),
            ("machine_add", "", "laptop", "ok"),
            ("machine_add", "", "-no-", "invalid_name"),
        ]
    );
    // Who: the same person, by their browser's session on the button's lines and by their AI's
    // token on the tool's.
    let callers: Vec<_> = lines
        .iter()
        .map(|entry| (entry.subject.as_str(), entry.via.as_str()))
        .collect();
    let (session, token) = (callers[0], callers[2]);
    assert_eq!(session.0, token.0, "{callers:?}");
    assert_ne!(session.1, token.1, "{callers:?}");
    assert_eq!(callers, [session, session, token, token]);
    assert!(hub.hub.audit.verify().await.unwrap().ok);
}

/// The hub's other two doors to the same action, the account page's form (`POST
/// /machines/add`) and a signed-in app's `POST /api/v1/machines`, write the action's one line
/// too: one action is one line, whichever door it came through.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_page_form_and_an_apps_post_write_the_actions_line() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let person = hub.first_connect("Claude").await;
    let start = hub
        .hub
        .audit
        .after(0, 1000)
        .await
        .unwrap()
        .last()
        .map_or(0, |entry| entry.seq);

    let (status, page) = Hosted::text(
        hub.form("/machines/add", Some(&person.cookie), &[("name", "Studio")])
            .await,
    )
    .await;
    assert_eq!(status, 200, "{page}");
    let posted = hub
        .http
        .post(format!("{}/api/v1/machines", hub.url))
        .bearer_auth(&person.token)
        .json(&json!({ "name": "rig" }))
        .send()
        .await
        .unwrap();
    assert_eq!(posted.status(), 201);

    let seen: Vec<_> = hub
        .hub
        .audit
        .after(start, 1000)
        .await
        .unwrap()
        .into_iter()
        .filter(|entry| ["studio", "rig"].contains(&entry.operation_id.as_str()))
        .map(|entry| (entry.tool, entry.broker, entry.operation_id, entry.outcome))
        .collect();
    let line = |name: &str| {
        (
            "machine_add".into(),
            String::new(),
            name.into(),
            "ok".into(),
        )
    };
    assert_eq!(seen, [line("studio"), line("rig")]);
    assert!(hub.hub.audit.verify().await.unwrap().ok);
}
