//! The connections screen's typed endpoints over HTTP, as the screen calls them: the list (every
//! service in the catalog, where an app calls, no key ever), adding (the key checked against the
//! service before anything is kept, sealed, shown only as its last four), removing, each change
//! recorded and audited; and the refusals: another site, no session, a service not offered, a
//! bad name or key, a key the service refuses, a connection that is not there.

use serde_json::{Value, json};

use super::{GOOD, connect, screen_list, screen_post, stand_in, tenant};
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};
use crate::connections::http::{CONNECTIONS_ADD, CONNECTIONS_LIST, CONNECTIONS_REMOVE};
use crate::connections::model::ADD_PATH;

/// A refusal's status and code, held to the endpoint's declared refusals and a `next`.
async fn refusal(response: reqwest::Response, declared: &[&str]) -> (u16, String) {
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap();
    let code = body["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(declared.contains(&code.as_str()), "{body}");
    assert!(
        body["error"]["next"]
            .as_str()
            .is_some_and(|next| !next.is_empty()),
        "{body}"
    );
    (status, code)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_person_connects_a_service_on_the_screen_and_its_key_is_never_shown_again() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let (url, seen) = stand_in().await;
    hub.hub
        .connections
        .as_ref()
        .expect("a hub with accounts holds connections")
        .send_everything_to(&url);
    let mut alice = hub.first_connect("Claude").await;
    let bob = hub.first_connect("Claude").await;

    // The list: nothing connected, every service offered with where its key is made, and where
    // an app calls. The You page leads here.
    let listed = screen_list(&hub, &alice.cookie).await;
    assert_eq!(listed.status(), 200);
    assert_eq!(listed.headers()["cache-control"], "no-store");
    let list: Value = listed.json().await.unwrap();
    assert_eq!(list["connections"], json!([]));
    let services = list["services"].as_array().unwrap();
    assert_eq!(services.len(), crate::connections::catalog::CATALOG.len());
    assert_eq!(services[0]["id"], "resend");
    assert_eq!(services[0]["keys_at"], "https://resend.com/api-keys");
    assert_eq!(
        list["call_url"],
        format!("{}/api/v1/connections/call", hub.url)
    );
    assert_eq!(list["keys_url"], format!("{}/app/keys", hub.url));
    let (_, me) = Hosted::text(hub.get("/app/me", Some(&alice.cookie)).await).await;
    assert!(me.contains(&format!("href=\"{ADD_PATH}\"")), "{me}");

    // Refused, and nothing kept: another site, no session, a service not offered, a bad name, a
    // key that is not one, a key the service refuses (its words, never the key).
    let add = json!({ "service": "resend", "key": GOOD });
    let cross = hub
        .http
        .post(format!("{}{}", hub.url, CONNECTIONS_ADD.path))
        .header(axum::http::header::COOKIE, &alice.cookie)
        .header(axum::http::header::ORIGIN, "https://elsewhere.example")
        .header("sec-fetch-site", "cross-site")
        .json(&add)
        .send()
        .await
        .unwrap();
    assert_eq!(
        refusal(cross, CONNECTIONS_ADD.refusals).await,
        (403, "not_from_this_hub".into())
    );
    let unsigned = hub
        .http
        .get(format!("{}{}", hub.url, CONNECTIONS_LIST.path))
        .header("sec-fetch-site", "same-origin")
        .send()
        .await
        .unwrap();
    assert_eq!(
        refusal(unsigned, CONNECTIONS_LIST.refusals).await,
        (401, "sign_in_required".into())
    );
    for (body, code) in [
        (json!({ "service": "evil", "key": GOOD }), "unknown_service"),
        (
            json!({ "service": "resend", "name": "Not A Name", "key": GOOD }),
            "invalid_name",
        ),
        (
            json!({ "service": "resend", "key": "short" }),
            "invalid_key",
        ),
        (
            json!({ "service": "resend", "key": "re_wrong_key_000" }),
            "key_refused",
        ),
        (
            json!({ "service": "resend", "secret": GOOD }),
            "invalid_request",
        ),
        // `request` is an AI's, asking `connection_add` where its request stands.
        (
            json!({ "service": "resend", "key": GOOD, "request": "in_1" }),
            "invalid_request",
        ),
    ] {
        let response = screen_post(&hub, &alice.cookie, CONNECTIONS_ADD.path, body.clone()).await;
        let status = response.status().as_u16();
        let text = response.text().await.unwrap();
        assert_eq!(status, 400, "{body}: {text}");
        assert!(text.contains(code), "{body}: {text}");
        assert!(!text.contains("re_wrong_key_000"), "{text}");
    }
    assert!(
        hub.accounts
            .connections(&tenant(&hub, &mut alice).await)
            .await
            .unwrap()
            .is_empty()
    );

    // Added: checked against the service, sealed, recorded, listed by its last four only.
    let added = screen_post(&hub, &alice.cookie, CONNECTIONS_ADD.path, add).await;
    assert_eq!(added.status(), 200);
    let text = added.text().await.unwrap();
    assert!(!text.contains(GOOD), "the key is never shown again: {text}");
    let changed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(changed["recorded"], "resend: resend");
    let row = &changed["list"]["connections"][0];
    assert_eq!(
        (
            row["name"].as_str(),
            row["hint"].as_str(),
            row["title"].as_str()
        ),
        (Some("resend"), Some("…3456"), Some("Resend (email)"))
    );
    assert!(row["last_used_at"].is_null());
    let checked = seen.0.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        (checked.0.as_str(), checked.1.as_str()),
        ("GET", "/domains")
    );
    let stored = hub
        .accounts
        .connections(&tenant(&hub, &mut alice).await)
        .await
        .unwrap();
    assert!(!stored[0].sealed_key.contains(GOOD));

    // Another account sees none of it, and cannot remove it.
    let theirs: Value = screen_list(&hub, &bob.cookie).await.json().await.unwrap();
    assert_eq!(theirs["connections"], json!([]));
    let not_theirs = screen_post(
        &hub,
        &bob.cookie,
        CONNECTIONS_REMOVE.path,
        json!({ "name": "resend" }),
    )
    .await;
    assert_eq!(
        refusal(not_theirs, CONNECTIONS_REMOVE.refusals).await,
        (404, "connection_not_found".into())
    );

    // Removed: gone from the list, and recorded.
    let removed = screen_post(
        &hub,
        &alice.cookie,
        CONNECTIONS_REMOVE.path,
        json!({ "name": "resend" }),
    )
    .await;
    assert_eq!(removed.status(), 200);
    let changed: Value = removed.json().await.unwrap();
    assert_eq!(changed["recorded"], "resend: removed");
    assert_eq!(changed["list"]["connections"], json!([]));
    assert_eq!(
        connect(&hub, &alice.cookie, "resend", "resend-two", GOOD).await,
        200
    );

    // Each change is one audit line, its outcome true, the key in none of them. Adding is the
    // action the tool `connection_add` also is, so it is written under the tool's name.
    let lines = hub.hub.audit.after(0, 1000).await.unwrap();
    let outcomes: Vec<(&str, &str, &str)> = lines
        .iter()
        .filter(|l| l.tool.starts_with("connection"))
        .map(|l| (l.tool.as_str(), l.broker.as_str(), l.outcome.as_str()))
        .collect();
    assert!(
        outcomes
            .iter()
            .all(|(tool, _, _)| *tool != CONNECTIONS_ADD.name)
    );
    for expected in [
        (CONNECTIONS_ADD.audit_name(), "resend", "key_refused"),
        (CONNECTIONS_ADD.audit_name(), "resend", "ok"),
        ("connections_remove", "resend", "connection_not_found"),
        ("connections_remove", "resend", "ok"),
        (CONNECTIONS_ADD.audit_name(), "resend-two", "ok"),
    ] {
        assert!(outcomes.contains(&expected), "{expected:?} in {outcomes:?}");
    }
    assert!(lines.iter().all(|l| !l.operation_id.contains(GOOD)));
}
