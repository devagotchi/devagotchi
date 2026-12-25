//! Connections' tests, a file per subject, on the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it), against a stand-in service that echoes what
//! it was sent, the key included, as a careless service might:
//!
//! - `screen`: the connections screen's endpoints: a person lists, adds (the key checked
//!   first, sealed, never shown again) and removes connections, from this hub's pages only.
//! - `agents`: an agent lists a connection and calls it through the hub, and its key never
//!   leaves the hub.
//! - `ask`: an AI starts adding a connection with `connection_add`, and only its person, on the
//!   hub's own page, gives the key; the key is in no answer, audit line or event.
//!
//! `apps/tests.rs` (an app's key calls only the connections it names), `email/tests.rs` and
//! the input page's (`crate::agenticff::input::tests`) use the same stand-in.

use std::sync::{Arc, Mutex};

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, Method, StatusCode, Uri},
};
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::Hosted;

mod agents;
mod ask;
mod screen;

pub(crate) const GOOD: &str = "re_good_key_123456";
/// A key that may only send email, as Resend makes them: every other call is refused 401
/// `restricted_api_key` (https://resend.com/docs/api-reference/errors).
pub(super) const SEND_ONLY: &str = "re_send_only_7890";
/// A subject the stand-in refuses, as Resend refuses an email (422, with its reason).
pub(super) const REFUSED_SUBJECT: &str = "please refuse this";

/// What the stand-in service was asked: method, path and query, and the key it was sent.
#[derive(Clone, Default)]
pub(crate) struct Seen(pub(crate) Arc<Mutex<Vec<(String, String, String)>>>);

async fn service(
    State(seen): State<Seen>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: String,
) -> (StatusCode, [(&'static str, &'static str); 1], String) {
    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    seen.0
        .lock()
        .unwrap()
        .push((method.to_string(), uri.to_string(), auth.clone()));
    let json = [("content-type", "application/json")];
    let sends = method == Method::POST && uri.path() == "/emails";
    if auth == format!("Bearer {SEND_ONLY}") && !sends {
        return (
            StatusCode::UNAUTHORIZED,
            json,
            json!({ "name": "restricted_api_key",
                    "message": "This API key is restricted to only send emails" })
            .to_string(),
        );
    }
    if auth != format!("Bearer {GOOD}") && auth != format!("Bearer {SEND_ONLY}") {
        return (
            StatusCode::UNAUTHORIZED,
            json,
            json!({ "message": "API key is invalid" }).to_string(),
        );
    }
    if sends && body.contains(REFUSED_SUBJECT) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            json,
            json!({ "name": "validation_error",
                    "message": "The example.com domain is not verified" })
            .to_string(),
        );
    }
    // It echoes what it was sent, the key included, as a careless service might.
    (
        StatusCode::OK,
        json,
        json!({ "id": "email_1", "path": uri.to_string(), "auth": auth, "body": body }).to_string(),
    )
}

pub(crate) async fn stand_in() -> (String, Seen) {
    let seen = Seen::default();
    let app = Router::new().fallback(service).with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, seen)
}

/// A change from the connections screen, as its `call()` posts it: the session's cookie, this
/// hub's origin, a same-origin fetch.
pub(crate) async fn screen_post(
    hub: &Hosted,
    cookie: &str,
    path: &str,
    body: Value,
) -> reqwest::Response {
    hub.http
        .post(format!("{}{path}", hub.url))
        .header(axum::http::header::COOKIE, cookie)
        .header(axum::http::header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .json(&body)
        .send()
        .await
        .unwrap()
}

/// The screen's list, a same-origin `GET`.
pub(super) async fn screen_list(hub: &Hosted, cookie: &str) -> reqwest::Response {
    hub.http
        .get(format!(
            "{}{}",
            hub.url,
            crate::connections::http::CONNECTIONS_LIST.path
        ))
        .header(axum::http::header::COOKIE, cookie)
        .header("sec-fetch-site", "same-origin")
        .send()
        .await
        .unwrap()
}

/// Connect `service` as `name` with `key` from the screen: the answer's status.
pub(crate) async fn connect(
    hub: &Hosted,
    cookie: &str,
    service: &str,
    name: &str,
    key: &str,
) -> u16 {
    let path = crate::connections::http::CONNECTIONS_ADD.path;
    screen_post(
        hub,
        cookie,
        path,
        json!({ "service": service, "name": name, "key": key }),
    )
    .await
    .status()
    .as_u16()
}

/// The tenant a person's account is in.
pub(crate) async fn tenant(
    hub: &Hosted,
    person: &mut crate::commercial::tenancy::tests::tenants::Person,
) -> String {
    let who: Value = hub.call(person, "whoami", json!({})).await;
    let subject_payload = devagotchi_mcp::outputs::payload_of(&who);
    let subject = subject_payload["subject"].as_str().unwrap().to_string();
    let store = hub.accounts.store();
    let mut connection = store.read().await.unwrap();
    store
        .tenant_of(
            &mut connection,
            crate::engine::store::Lookup::Account(&subject),
        )
        .await
        .unwrap()
        .expect("an account has a tenant")
}
