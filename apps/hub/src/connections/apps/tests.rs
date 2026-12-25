//! Apps call through the hub (connections gateway X3), over HTTP as an app's server code calls
//! it: an API key reaches only the connections it names; a key that names none reaches none; a
//! browser's session is never a credential, from this site or another, and no CORS preflight
//! is answered; the service's key never appears in an answer or an audit row, and neither does
//! the API key.

use axum::http::header;
use serde_json::{Value, json};

use super::http::CONNECTIONS_CALL;
use crate::commercial::tenancy::tests::tenants::{Hosted, Person, hosted_with};
use crate::connections::tests::{GOOD, connect, stand_in, tenant};

/// A key made on the keys page, as a person makes one: the secret shown once.
pub(in crate::connections) async fn key(
    hub: &Hosted,
    person: &Person,
    fields: &[(&str, &str)],
) -> String {
    let mut form = vec![("hours", "24")];
    form.extend_from_slice(fields);
    let made = hub.form("/app/keys", Some(&person.cookie), &form).await;
    assert_eq!(made.status(), 200);
    let html = made.text().await.unwrap();
    let start = html.find("dgk_").expect("the key is on the page");
    html[start..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        .collect()
}

/// The call, as an app's server code sends it: a bearer key and JSON, no cookie, no origin.
pub(in crate::connections) async fn call(
    hub: &Hosted,
    key: Option<&str>,
    body: Value,
) -> reqwest::Response {
    let mut request = hub
        .http
        .post(format!("{}{}", hub.url, CONNECTIONS_CALL.path))
        .json(&body);
    if let Some(key) = key {
        request = request.bearer_auth(key);
    }
    request.send().await.unwrap()
}

/// A refusal's status and code, held to the endpoint's declared refusals and a `next`.
async fn refusal(response: reqwest::Response) -> (u16, String) {
    let status = response.status().as_u16();
    assert!(
        response
            .headers()
            .get("access-control-allow-origin")
            .is_none()
    );
    let body: Value = response.json().await.unwrap();
    let code = body["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(CONNECTIONS_CALL.refusals.contains(&code.as_str()), "{body}");
    assert!(
        body["error"]["next"]
            .as_str()
            .is_some_and(|n| !n.is_empty()),
        "{body}"
    );
    (status, code)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_app_key_calls_only_the_connections_it_names() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let (url, seen) = stand_in().await;
    hub.hub
        .connections
        .as_ref()
        .expect("a hub with accounts holds connections")
        .send_everything_to(&url);
    let mut alice = hub.first_connect("Claude").await;
    let bob = hub.first_connect("Claude").await;
    for name in ["resend", "other"] {
        assert_eq!(
            connect(&hub, &alice.cookie, "resend", name, GOOD).await,
            200,
            "{name}"
        );
    }

    // The keys page offers the account's connections; one key names resend only, another
    // names none (it may read boards, and call nothing).
    let (_, page) = Hosted::text(hub.get("/app/keys", Some(&alice.cookie)).await).await;
    assert!(
        page.contains("name=\"connection\" value=\"resend\""),
        "{page}"
    );
    let app = key(
        &hub,
        &alice,
        &[("name", "lovable"), ("connection", "resend")],
    )
    .await;
    let tools = key(&hub, &alice, &[("name", "tools"), ("scope", "boards.read")]).await;
    let (_, page) = Hosted::text(hub.get("/app/keys", Some(&alice.cookie)).await).await;
    assert!(page.contains("Connections: resend"), "{page}");
    assert!(page.contains("Connections: none"), "{page}");

    // Named: the call reaches the service with its key, and the key comes back redacted.
    let sent = json!({ "connection": "resend", "method": "POST", "path": "/emails",
                       "body": { "to": "someone@example.com", "subject": "Hi" } });
    let called = call(&hub, Some(&app), sent.clone()).await;
    assert_eq!(called.status(), 200);
    assert_eq!(called.headers()["cache-control"], "no-store");
    assert!(
        called
            .headers()
            .get("access-control-allow-origin")
            .is_none()
    );
    let text = called.text().await.unwrap();
    assert!(!text.contains(GOOD) && !text.contains(&app), "{text}");
    let answer: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(answer["status"], 200, "{answer}");
    assert_eq!(answer["body"]["auth"], "Bearer [redacted]");
    let reached = seen.0.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        (reached.1.as_str(), reached.2),
        ("/emails", format!("Bearer {GOOD}"))
    );

    // Refused before anything is sent: another connection, a key that names none, no key,
    // an unknown key, a browser's session from another site or this one, a path off the
    // service, a call that is not the call's shape.
    let before = seen.0.lock().unwrap().len();
    let other = json!({ "connection": "other", "method": "GET", "path": "/domains" });
    assert_eq!(
        refusal(call(&hub, Some(&app), other).await).await,
        (403, "key_limited".into())
    );
    assert_eq!(
        refusal(call(&hub, Some(&tools), sent.clone()).await).await,
        (403, "key_limited".into())
    );
    assert_eq!(
        refusal(call(&hub, None, sent.clone()).await).await,
        (401, "key_required".into())
    );
    assert_eq!(
        refusal(call(&hub, Some("dgk_not_a_key"), sent.clone()).await).await,
        (401, "key_required".into())
    );
    for (origin, site) in [
        ("https://elsewhere.example", "cross-site"),
        (hub.url.as_str(), "same-origin"),
    ] {
        let browser = hub
            .http
            .post(format!("{}{}", hub.url, CONNECTIONS_CALL.path))
            .header(header::COOKIE, &alice.cookie)
            .header(header::ORIGIN, origin)
            .header("sec-fetch-site", site)
            .json(&sent)
            .send()
            .await
            .unwrap();
        assert_eq!(
            refusal(browser).await,
            (401, "key_required".into()),
            "{site}"
        );
    }
    let preflight = hub
        .http
        .request(
            reqwest::Method::OPTIONS,
            format!("{}{}", hub.url, CONNECTIONS_CALL.path),
        )
        .header(header::ORIGIN, "https://elsewhere.example")
        .header("access-control-request-method", "POST")
        .header(
            "access-control-request-headers",
            "authorization, content-type",
        )
        .send()
        .await
        .unwrap();
    assert!(!preflight.status().is_success(), "{}", preflight.status());
    assert!(
        preflight
            .headers()
            .get("access-control-allow-origin")
            .is_none()
    );
    let away = json!({ "connection": "resend", "method": "GET", "path": "//evil.example/x" });
    assert_eq!(
        refusal(call(&hub, Some(&app), away).await).await,
        (400, "invalid".into())
    );
    let unknown = json!({ "connection": "resend", "method": "GET", "path": "/x", "key": GOOD });
    assert_eq!(
        refusal(call(&hub, Some(&app), unknown).await).await,
        (400, "invalid_request".into())
    );
    assert_eq!(
        seen.0.lock().unwrap().len(),
        before,
        "none of those reached anything"
    );

    // Another account's key that names the same connection reaches only its own account's,
    // which it does not have.
    let theirs = key(&hub, &bob, &[("name", "theirs"), ("connection", "resend")]).await;
    assert_eq!(
        refusal(call(&hub, Some(&theirs), sent.clone()).await).await,
        (404, "not_found".into())
    );
    assert_eq!(seen.0.lock().unwrap().len(), before);

    // Over MCP the key calls no connection: there, connections stay closed to keys.
    let mut as_key = Person {
        cookie: String::new(),
        token: app.clone(),
        session: None,
    };
    let mcp = hub.call(&mut as_key, "connection_call", sent.clone()).await;
    assert!(
        crate::commercial::tenancy::tests::tenants::refused(&mcp),
        "{mcp}"
    );

    // One audit line per call the key made, the key's id leading the target; the service's
    // key and the API key are in none of them.
    let account = tenant(&hub, &mut alice).await;
    let keys = hub
        .accounts
        .keys(&account, &alice_account(&hub, &mut alice).await)
        .await;
    let id = keys
        .unwrap()
        .into_iter()
        .find(|k| k.name == "lovable")
        .expect("the app's key")
        .id;
    let lines: Vec<_> = hub
        .hub
        .audit
        .after(0, 1000)
        .await
        .unwrap()
        .into_iter()
        .filter(|line| line.tool == CONNECTIONS_CALL.name)
        .collect();
    let outcomes: Vec<(&str, &str, &str)> = lines
        .iter()
        .map(|l| {
            (
                l.broker.as_str(),
                l.operation_id.as_str(),
                l.outcome.as_str(),
            )
        })
        .collect();
    assert!(
        outcomes.contains(&("resend", format!("{id}: POST /emails 200").as_str(), "ok")),
        "{outcomes:?}"
    );
    assert!(
        outcomes.contains(&(
            "other",
            format!("{id}: GET /domains").as_str(),
            "key_limited"
        )),
        "{outcomes:?}"
    );
    for line in &lines {
        for secret in [GOOD, app.as_str(), tools.as_str(), theirs.as_str()] {
            assert!(
                ![&line.subject, &line.operation_id, &line.broker]
                    .iter()
                    .any(|f| f.contains(secret)),
                "{line:?}"
            );
        }
    }
    assert!(hub.hub.audit.verify().await.unwrap().ok);
}

/// The account a person's AI acts for.
async fn alice_account(hub: &Hosted, person: &mut Person) -> String {
    let who = hub.call(person, "whoami", json!({})).await;
    devagotchi_mcp::outputs::payload_of(&who)["subject"]
        .as_str()
        .unwrap()
        .to_string()
}
