//! Adding a connection is one action with an AI's tool and a person's page (agentic factory
//! flow F4): the AI's `connection_add` holds no key and answers `needs_input` with the hub's
//! page; the person, signed in, types the key there; the AI's next call sees the connection and
//! the key only as `{field, set: true, label, set_at}`. The key is a sentinel searched for in
//! every answer, audit line, event and stored request; the screen's button, the tool and the
//! page write the action's one line.

use serde_json::{Value, json};

use super::{GOOD, connect, stand_in, tenant};
use crate::commercial::tenancy::tests::tenants::{Hosted, Person, hosted_with, refused};
use crate::connections::http::CONNECTIONS_ADD;

/// The key the person types: a sentinel no answer, line or event may hold.
const SENTINEL: &str = GOOD;

/// The person's answer from the page, as `call()` posts it: its answer's text.
async fn type_key(hub: &Hosted, person: &Person, id: &str, key: &str) -> (u16, String) {
    let response = hub
        .http
        .post(format!(
            "{}{}",
            hub.url,
            crate::agenticff::input::http::INPUT_SUBMIT.path
        ))
        .header(axum::http::header::COOKIE, &person.cookie)
        .header(axum::http::header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .json(&json!({ "id": id, "answers": { "key": key } }))
        .send()
        .await
        .unwrap();
    Hosted::text(response).await
}

/// One `connection_add` call: the whole result (to search) and its payload.
async fn add(hub: &Hosted, person: &mut Person, arguments: Value, said: &mut String) -> Value {
    let answer = hub.call(person, "connection_add", arguments).await;
    assert!(!refused(&answer), "{answer}");
    said.push_str(&answer.to_string());
    devagotchi_mcp::outputs::payload_of(&answer)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_ai_starts_adding_a_connection_and_only_its_person_gives_the_key() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let (url, _) = stand_in().await;
    let connections = hub.hub.connections.as_ref().expect("a hub with accounts");
    connections.send_everything_to(&url);
    let mut alice = hub.first_connect("Claude").await;
    let mut said = String::new();

    // The tool takes no key: its schema has none, and an AI that sends one is refused.
    let listed = hub.mcp(&mut alice, "tools/list", json!({})).await;
    let tool = listed["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "connection_add")
        .expect("the hub serves connection_add")
        .clone();
    let fields = tool["inputSchema"]["properties"].as_object().unwrap();
    let mut names: Vec<&str> = fields.keys().map(String::as_str).collect();
    names.sort();
    assert_eq!(names, ["name", "reference", "request", "service"]);
    assert!(
        !listed.to_string().contains("\"secret\""),
        "no tool takes a secret"
    );
    let sent_a_key = hub
        .call(
            &mut alice,
            "connection_add",
            json!({ "service": "resend", "key": SENTINEL }),
        )
        .await;
    assert!(refused(&sent_a_key), "{sent_a_key}");

    // Asked: needs_input, the page on this hub, the key a secret question.
    let needs = add(&hub, &mut alice, json!({ "service": "resend" }), &mut said).await;
    assert_eq!(needs["code"], "needs_input");
    let id = needs["request"].as_str().unwrap().to_string();
    assert_eq!(needs["next"], format!("{}/input?request={id}", hub.url));
    assert_eq!(needs["needs"][0]["field"], "key");
    assert_eq!(needs["needs"][0]["class"], "secret");

    // Asked again with its id before the person answers: waiting, the same request and page.
    let waiting = json!({ "service": "resend", "request": id });
    let still = add(&hub, &mut alice, waiting.clone(), &mut said).await;
    assert_eq!(
        (still["code"].as_str(), still["request"].as_str()),
        (Some("needs_input"), Some(id.as_str()))
    );
    assert_eq!(still["next"], needs["next"]);

    // The person types the key on the page: checked, sealed, the connection added.
    let (status, text) = type_key(&hub, &alice, &id, SENTINEL).await;
    assert_eq!(status, 200, "{text}");
    said.push_str(&text);

    // The AI's next call sees the connection, and the key only as set; the same again.
    let added = add(&hub, &mut alice, waiting.clone(), &mut said).await;
    let mut keys: Vec<&str> = added
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort();
    assert_eq!(keys, ["connection", "recorded", "secrets"], "{added}");
    assert_eq!(added["connection"]["name"], "resend");
    assert_eq!(added["connection"]["service"], "resend");
    assert_eq!(added["recorded"], "resend: resend");
    let secret = added["secrets"][0].as_object().unwrap();
    let mut seen: Vec<&str> = secret.keys().map(String::as_str).collect();
    seen.sort();
    assert_eq!(seen, ["field", "label", "set", "set_at"]);
    assert_eq!(
        (secret["field"].as_str(), secret["set"].as_bool()),
        (Some("key"), Some(true))
    );
    assert_eq!(secret["label"], "Resend (email) key");
    let again = add(&hub, &mut alice, waiting, &mut said).await;
    assert_eq!(again, added, "asking again changes nothing");

    // Asked for a name it holds a key for: the page says the key is kept, and an empty answer
    // keeps it, set when it was first set.
    let kept = add(&hub, &mut alice, json!({ "service": "resend" }), &mut said).await;
    let kept_id = kept["request"].as_str().unwrap().to_string();
    let page: Value = hub
        .http
        .get(format!("{}/api/v1/input/{kept_id}", hub.url))
        .header(axum::http::header::COOKIE, &alice.cookie)
        .header("sec-fetch-site", "same-origin")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(page["questions"][0]["kept"], true, "{page}");
    let (status, text) = type_key(&hub, &alice, &kept_id, "").await;
    assert_eq!(status, 200, "{text}");
    said.push_str(&text);
    let unchanged = add(
        &hub,
        &mut alice,
        json!({ "service": "resend", "request": kept_id }),
        &mut said,
    )
    .await;
    assert_eq!(unchanged["recorded"], "resend: resend, its key kept");
    assert_eq!(
        unchanged["secrets"][0]["set_at"],
        added["secrets"][0]["set_at"]
    );

    // The screen's button adds one too.
    assert_eq!(
        connect(&hub, &alice.cookie, "resend", "resend-two", SENTINEL).await,
        200
    );

    // The sentinel is in no answer, no audit line, no event and no stored request; the key
    // is kept only sealed.
    assert!(!said.contains(SENTINEL), "{said}");
    let lines = hub.hub.audit.after(0, 10_000).await.unwrap();
    assert!(!format!("{lines:?}").contains(SENTINEL));
    let tenant = tenant(&hub, &mut alice).await;
    let events = hub.accounts.events(&tenant, 1000).await.unwrap();
    assert!(!format!("{events:?}").contains(SENTINEL));
    assert!(events.iter().any(|event| event.event == "input.answered"));
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT concat_ws(' ', given, needs, answer, summary) FROM devagotchi.input_requests",
    )
    .fetch_all(hub.accounts.store().admin())
    .await
    .unwrap();
    assert!(
        rows.len() >= 2 && rows.iter().all(|row| !row.contains(SENTINEL)),
        "{rows:?}"
    );
    let stored = hub.accounts.connections(&tenant).await.unwrap();
    assert!(stored.iter().all(|row| !row.sealed_key.contains(SENTINEL)));

    // One action, one name: the button, the tool and the page each write `connection_add`,
    // the connection's name and its service, by the person's session or the AI's token. Each
    // line says what its call did, so one connection added is one `ok`: asking is
    // `needs_input`, the AI finding the person's answer is `answered`.
    assert_eq!(CONNECTIONS_ADD.audit_name(), "connection_add");
    assert!(lines.iter().all(|line| line.tool != CONNECTIONS_ADD.name));
    let ours: Vec<_> = lines
        .iter()
        .filter(|line| line.tool == "connection_add")
        .map(|line| {
            (
                line.broker.as_str(),
                line.operation_id.as_str(),
                line.via.as_str(),
                line.outcome.as_str(),
            )
        })
        .collect();
    let token = ours[0].2;
    let session = ours
        .iter()
        .find(|line| line.2 != token)
        .expect("the page's line")
        .2;
    assert_eq!(
        ours,
        [
            ("", "", token, "invalid_arguments"), // refused before it ran
            ("resend", "resend", token, "needs_input"), // asked
            ("resend", "resend", token, "needs_input"), // still waiting
            ("resend", "resend", session, "ok"),  // the page: the key typed
            ("resend", "resend", token, "answered"), // added, seen
            ("resend", "resend", token, "answered"), // the same again
            ("resend", "resend", token, "needs_input"), // asked for the same name
            ("resend", "resend", session, "ok"),  // the page: the key kept
            ("resend", "resend", token, "answered"), // kept, seen
            ("resend-two", "resend", session, "ok"), // the screen's button
        ]
    );
    let subjects: std::collections::BTreeSet<&str> = lines
        .iter()
        .filter(|line| line.tool == "connection_add")
        .map(|line| line.subject.as_str())
        .collect();
    assert_eq!(subjects.len(), 1, "one person, by either driver");
    assert!(hub.hub.audit.verify().await.unwrap().ok);
}
