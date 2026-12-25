//! The app's phone notifications (`notify/http.rs`): the opt-in reads, keeps and tests through
//! the same paths as the approvals page, refuses the same people, and says why in words.

use std::sync::{Arc, Mutex};

use aws_lc_rs::{
    agreement::{ECDH_P256, PrivateKey},
    rand::{SecureRandom, SystemRandom},
};
use axum::{extract::State, http::StatusCode, routing::post};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::header;
use serde_json::{Value, json};

use crate::ui::web::tests::{OWNER, World, world};

fn get(w: &World, cookie: Option<&str>, site: &str) -> reqwest::RequestBuilder {
    let mut request = w
        .http
        .get(format!("{}/api/v1/notify/push", w.url))
        .header("sec-fetch-site", site);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request
}

/// A change, as the app's own page sends it: this hub's origin, same-origin.
fn change(w: &World, path: &str, cookie: &str, origin: &str) -> reqwest::RequestBuilder {
    w.http
        .post(format!("{}{path}", w.url))
        .header(header::COOKIE, cookie)
        .header(header::ORIGIN, origin)
        .header("sec-fetch-site", "same-origin")
}

async fn refusal(response: reqwest::Response, status: StatusCode, code: &str) -> Value {
    assert_eq!(response.status(), status, "{code}");
    assert_eq!(response.headers()["cache-control"], "no-store");
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["error"]["code"], code, "{body}");
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|m| !m.is_empty()),
        "{body}"
    );
    assert!(body["error"]["next"].as_str().is_some(), "{body}");
    body
}

/// The person turns notifications on in the app and proves them with a test: the key comes
/// from the hub, the subscription is kept as the page script keeps it (so the phone count
/// rises), the test reaches that phone, and an AI, another hub's page, a signed-out browser or
/// an account that gets no approvals is refused with what to do next.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_app_turns_on_a_phones_notifications_and_proves_them_with_a_test() {
    type Seen = Arc<Mutex<Vec<Vec<u8>>>>;
    let seen: Seen = Arc::default();
    async fn receive(State(seen): State<Seen>, body: axum::body::Bytes) -> StatusCode {
        seen.lock().unwrap().push(body.to_vec());
        StatusCode::CREATED
    }
    let service = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", service.local_addr().unwrap());
    let app = axum::Router::new()
        .route("/push/phone", post(receive))
        .with_state(seen.clone());
    tokio::spawn(async move { axum::serve(service, app).await.unwrap() });

    let w = or_skip!(world());
    let owner = w.sign_in("tok-owner").await;
    let key = w.hub.push.as_ref().unwrap().public_key.clone();

    // What the browser needs: the hub notifies, its key, no phone yet.
    let read = get(&w, Some(&owner), "same-origin").send().await.unwrap();
    assert_eq!(read.status(), StatusCode::OK);
    assert_eq!(read.headers()["cache-control"], "no-store");
    let answer: Value = read.json().await.unwrap();
    assert_eq!(
        answer,
        json!({"available": true, "public_key": key, "phones": 0})
    );

    // Refused: another site's page, a signed-out browser, an account that gets no approvals.
    refusal(
        get(&w, Some(&owner), "cross-site").send().await.unwrap(),
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
    )
    .await;
    let signed_out = refusal(
        get(&w, None, "same-origin").send().await.unwrap(),
        StatusCode::UNAUTHORIZED,
        "sign_in_required",
    )
    .await;
    assert!(
        signed_out["error"]["next"]
            .as_str()
            .unwrap()
            .starts_with("/auth/login")
    );
    let other = w.sign_in("tok-other").await;
    refusal(
        get(&w, Some(&other), "same-origin").send().await.unwrap(),
        StatusCode::FORBIDDEN,
        "not_a_person",
    )
    .await;

    // The test needs a phone first, and says so.
    refusal(
        change(&w, "/api/v1/notify/push/test", &owner, &w.url)
            .send()
            .await
            .unwrap(),
        StatusCode::CONFLICT,
        "no_phone",
    )
    .await;

    let phone = PrivateKey::generate(&ECDH_P256).unwrap();
    let mut auth = [0u8; 16];
    SystemRandom::new().fill(&mut auth).unwrap();
    let b64 = |b: &[u8]| URL_SAFE_NO_PAD.encode(b);
    let subscription = json!({"endpoint": format!("{base}/push/phone"),
        "keys": {"p256dh": b64(phone.compute_public_key().unwrap().as_ref()), "auth": b64(&auth)}});

    // A change only from this hub's own page; a subscription a browser would not make is refused.
    refusal(
        change(
            &w,
            "/api/v1/notify/push/subscribe",
            &owner,
            "https://elsewhere.example",
        )
        .json(&subscription)
        .send()
        .await
        .unwrap(),
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
    )
    .await;
    let mut short = subscription.clone();
    short["keys"]["auth"] = json!(b64(&[1, 2, 3]));
    refusal(
        change(&w, "/api/v1/notify/push/subscribe", &owner, &w.url)
            .json(&short)
            .send()
            .await
            .unwrap(),
        StatusCode::BAD_REQUEST,
        "bad_subscription",
    )
    .await;
    refusal(
        change(&w, "/api/v1/notify/push/subscribe", &owner, &w.url)
            .json(&json!({"endpoint": "x"}))
            .send()
            .await
            .unwrap(),
        StatusCode::BAD_REQUEST,
        "invalid_request",
    )
    .await;

    // Kept, as the page script keeps it: the answer counts the phone.
    let kept = change(&w, "/api/v1/notify/push/subscribe", &owner, &w.url)
        .json(&subscription)
        .send()
        .await
        .unwrap();
    assert_eq!(kept.status(), StatusCode::OK);
    let answer: Value = kept.json().await.unwrap();
    assert_eq!(answer["phones"], 1, "{answer}");
    let devices = w.hub.push.as_ref().unwrap().devices();
    let mine = devices.push_for(OWNER).await.unwrap();
    assert_eq!(mine.len(), 1);
    assert!(mine[0].endpoint.ends_with("/push/phone"));

    // The test reaches the phone, as the approvals page's test does.
    let tested = change(&w, "/api/v1/notify/push/test", &owner, &w.url)
        .send()
        .await
        .unwrap();
    assert_eq!(tested.status(), StatusCode::OK);
    let tested: Value = tested.json().await.unwrap();
    assert_eq!(tested, json!({"phones": 1}));
    for _ in 0..100 {
        if !seen.lock().unwrap().is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1, "the test approval was pushed to the phone");
    let payload: Value = serde_json::from_slice(&crate::clients::notify::push::decrypt(
        &phone, &auth, &seen[0],
    ))
    .unwrap();
    assert_eq!(payload["title"], "Approval needed");

    // Turned off: forgotten at once, so the count falls; another person cannot forget it, and
    // forgetting one already gone answers the same.
    let endpoint = json!({"endpoint": format!("{base}/push/phone")});
    let other_off = change(&w, "/api/v1/notify/push/unsubscribe", &other, &w.url)
        .json(&endpoint)
        .send()
        .await
        .unwrap();
    assert_eq!(
        other_off.status(),
        StatusCode::FORBIDDEN,
        "only people get pushes"
    );
    assert_eq!(devices.push_for(OWNER).await.unwrap().len(), 1);
    assert!(
        !devices
            .drop_push_of("someone-else", &format!("{base}/push/phone"))
            .await
            .unwrap(),
        "a subscription is only its own person's to forget"
    );
    assert_eq!(devices.push_for(OWNER).await.unwrap().len(), 1);
    for _ in 0..2 {
        let off = change(&w, "/api/v1/notify/push/unsubscribe", &owner, &w.url)
            .json(&endpoint)
            .send()
            .await
            .unwrap();
        assert_eq!(off.status(), StatusCode::OK);
        let answer: Value = off.json().await.unwrap();
        assert_eq!(answer["phones"], 0, "{answer}");
    }
    assert!(devices.push_for(OWNER).await.unwrap().is_empty());
}
