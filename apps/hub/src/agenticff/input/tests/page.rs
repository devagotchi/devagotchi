//! The page's endpoints over HTTP, as the page calls them (`call()`: the session's cookie, this
//! hub's origin, a same-origin fetch): the request as its person reads it, and its answer; and
//! every refusal, each with its `next`: signed out, another site, another account, a missing
//! or refused answer (nothing kept, nothing echoed), answered already, past its time.

use serde_json::{Value, json};

use crate::agenticff::input::http::{INPUT_GET, INPUT_SUBMIT};
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with, refused};
use crate::connections::tests::{GOOD, stand_in, tenant};

/// The request `id` as the page reads it, with `cookie` (none: signed out) from `site`.
async fn read(hub: &Hosted, cookie: Option<&str>, id: &str, site: &str) -> reqwest::Response {
    let mut request = hub
        .http
        .get(format!("{}/api/v1/input/{id}", hub.url))
        .header("sec-fetch-site", site);
    if let Some(cookie) = cookie {
        request = request.header(axum::http::header::COOKIE, cookie);
    }
    request.send().await.unwrap()
}

/// An answer as the page posts it, from `origin` (`None`: this hub).
async fn answer(
    hub: &Hosted,
    cookie: &str,
    body: Value,
    origin: Option<&str>,
) -> reqwest::Response {
    let (origin, site) = match origin {
        None => (hub.url.as_str(), "same-origin"),
        Some(other) => (other, "cross-site"),
    };
    hub.http
        .post(format!("{}{}", hub.url, INPUT_SUBMIT.path))
        .header(axum::http::header::COOKIE, cookie)
        .header(axum::http::header::ORIGIN, origin)
        .header("sec-fetch-site", site)
        .json(&body)
        .send()
        .await
        .unwrap()
}

/// A refusal's status, code and `next`, the code one its endpoint declares; and its text,
/// which never holds the key.
async fn refusal(response: reqwest::Response, declared: &[&str]) -> (u16, String, String) {
    let status = response.status().as_u16();
    let text = response.text().await.unwrap();
    assert!(!text.contains(GOOD), "{text}");
    let body: Value = serde_json::from_str(&text).unwrap();
    let code = body["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(declared.contains(&code.as_str()), "{body}");
    let next = body["error"]["next"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(!next.is_empty(), "{body}");
    (status, code, next)
}

/// Alice's AI asks for her Resend key: the request's id.
async fn asked(
    hub: &Hosted,
    person: &mut crate::commercial::tenancy::tests::tenants::Person,
) -> String {
    let answer = hub
        .call(person, "connection_add", json!({ "service": "resend" }))
        .await;
    assert!(!refused(&answer), "{answer}");
    let needs = devagotchi_mcp::outputs::payload_of(&answer);
    needs["request"].as_str().unwrap().to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn only_the_account_it_was_made_for_answers_a_request_on_this_hubs_page() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let (url, seen) = stand_in().await;
    let connections = hub.hub.connections.as_ref().expect("a hub with accounts");
    connections.send_everything_to(&url);
    let mut alice = hub.first_connect("Claude").await;
    let mut bob = hub.first_connect("Claude").await;
    let id = asked(&hub, &mut alice).await;
    let good = json!({ "id": id, "answers": { "key": GOOD } });

    // Signed out: sign in, then back to this request's page.
    let (status, code, next) = refusal(
        read(&hub, None, &id, "same-origin").await,
        INPUT_GET.refusals,
    )
    .await;
    assert_eq!((status, code.as_str()), (401, "sign_in_required"));
    assert_eq!(
        next,
        format!("/auth/login?return_to=%2Finput%3Frequest%3D{id}")
    );

    // Another site: refused on both, before anything is read or kept.
    let cross = read(&hub, Some(&alice.cookie), &id, "cross-site").await;
    assert_eq!(
        refusal(cross, INPUT_GET.refusals).await.1,
        "not_from_this_hub"
    );
    let cross = answer(
        &hub,
        &alice.cookie,
        good.clone(),
        Some("https://elsewhere.example"),
    )
    .await;
    assert_eq!(
        refusal(cross, INPUT_SUBMIT.refusals).await.1,
        "not_from_this_hub"
    );

    // Another account, signed in on this hub with the link (the phishing case): refused on
    // both, and nothing is kept for either account.
    let theirs = read(&hub, Some(&bob.cookie), &id, "same-origin").await;
    let (status, code, _) = refusal(theirs, INPUT_GET.refusals).await;
    assert_eq!((status, code.as_str()), (403, "input_not_yours"));
    let theirs = answer(&hub, &bob.cookie, good.clone(), None).await;
    let (status, code, _) = refusal(theirs, INPUT_SUBMIT.refusals).await;
    assert_eq!((status, code.as_str()), (403, "input_not_yours"));
    for person in [&mut alice, &mut bob] {
        let kept = hub.accounts.connections(&tenant(&hub, person).await).await;
        assert!(kept.unwrap().is_empty());
    }
    assert!(seen.0.lock().unwrap().is_empty(), "no key was checked");

    // Alice reads it: what answering does, who asked, the question; never a key.
    let shown = read(&hub, Some(&alice.cookie), &id, "same-origin").await;
    assert_eq!(shown.status(), 200);
    assert_eq!(shown.headers()["cache-control"], "no-store");
    let shown: Value = shown.json().await.unwrap();
    assert_eq!(shown["summary"], "Connect Resend (email) as resend");
    assert_eq!(shown["asked_by"], "Claude");
    assert_eq!(
        shown["questions"],
        json!([{ "field": "key", "class": "secret", "question": "Your Resend (email) key",
                 "choices": [], "hint": "re_…", "link": "https://resend.com/api-keys",
                 "kept": false }])
    );

    // Answers that keep nothing: none, a field it does not ask, the parser's own (whose words
    // could quote the key, so they are not sent back), a key the service refuses.
    for (body, code) in [
        (json!({ "id": id, "answers": {} }), "input_missing"),
        (
            json!({ "id": id, "answers": { "key": " " } }),
            "input_missing",
        ),
        (
            json!({ "id": id, "answers": { "key": GOOD, "owner": "me" } }),
            "invalid_request",
        ),
        (json!({ "id": id, "answers": GOOD }), "invalid_request"),
        (
            json!({ "id": id, "answers": { "key": "re_wrong_key_000" } }),
            "key_refused",
        ),
    ] {
        let response = answer(&hub, &alice.cookie, body.clone(), None).await;
        let (status, refused_as, _) = refusal(response, INPUT_SUBMIT.refusals).await;
        assert_eq!((status, refused_as.as_str()), (400, code), "{body}");
    }
    let kept = hub
        .accounts
        .connections(&tenant(&hub, &mut alice).await)
        .await;
    assert!(kept.unwrap().is_empty());

    // Answered: the connection added, the key only as set, the request answered.
    let done = answer(&hub, &alice.cookie, good.clone(), None).await;
    assert_eq!(done.status(), 200);
    let text = done.text().await.unwrap();
    assert!(!text.contains(GOOD), "{text}");
    let done: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(done["recorded"], "resend: resend");
    assert_eq!(done["secrets"][0]["field"], "key");
    assert_eq!(done["secrets"][0]["set"], true);
    assert_eq!(done["secrets"][0]["label"], "Resend (email) key");
    let stored = hub
        .accounts
        .connections(&tenant(&hub, &mut alice).await)
        .await
        .unwrap();
    assert_eq!(stored.len(), 1);
    assert!(!stored[0].sealed_key.contains(GOOD));

    // Answered already: both refuse it.
    let again = read(&hub, Some(&alice.cookie), &id, "same-origin").await;
    let (status, code, _) = refusal(again, INPUT_GET.refusals).await;
    assert_eq!((status, code.as_str()), (409, "input_answered"));
    let again = answer(&hub, &alice.cookie, good.clone(), None).await;
    let (status, code, _) = refusal(again, INPUT_SUBMIT.refusals).await;
    assert_eq!((status, code.as_str()), (409, "input_answered"));

    // Past its time: both refuse it, and nothing is kept.
    let late = asked(&hub, &mut alice).await;
    sqlx::query("UPDATE devagotchi.input_requests SET expires_at = 1 WHERE id = $1")
        .bind(&late)
        .execute(hub.accounts.store().admin())
        .await
        .unwrap();
    let ended = read(&hub, Some(&alice.cookie), &late, "same-origin").await;
    let (status, code, _) = refusal(ended, INPUT_GET.refusals).await;
    assert_eq!((status, code.as_str()), (410, "input_expired"));
    let body = json!({ "id": late, "answers": { "key": GOOD } });
    let ended = answer(&hub, &alice.cookie, body, None).await;
    let (status, code, _) = refusal(ended, INPUT_SUBMIT.refusals).await;
    assert_eq!((status, code.as_str()), (410, "input_expired"));
}
