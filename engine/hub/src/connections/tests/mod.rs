//! Connections' tests, a file per subject, on the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it), against a stand-in service that echoes what
//! it was sent, the key included, as a careless service might:
//!
//! - `agents`: a person adds a connection; an agent lists it and calls it through the hub, and
//!   its key never leaves the hub.
//! - `apps`: an app's server code calls a connection with an API key that names it, and only
//!   that one.

use std::sync::{Arc, Mutex};

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, Method, StatusCode, Uri},
};
use serde_json::{Value, json};

use crate::tenancy::tests::tenants::Hosted;

mod agents;
mod apps;
mod email;

pub(super) const GOOD: &str = "re_good_key_123456";
/// A key that may only send email, as Resend makes them: every other call is refused 401
/// `restricted_api_key` (https://resend.com/docs/api-reference/errors).
pub(super) const SEND_ONLY: &str = "re_send_only_7890";
/// A subject the stand-in refuses, as Resend refuses an email (422, with its reason).
pub(super) const REFUSED_SUBJECT: &str = "please refuse this";

/// What the stand-in service was asked: method, path and query, and the key it was sent.
#[derive(Clone, Default)]
pub(super) struct Seen(pub(super) Arc<Mutex<Vec<(String, String, String)>>>);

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

pub(super) async fn stand_in() -> (String, Seen) {
    let seen = Seen::default();
    let app = Router::new().fallback(service).with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, seen)
}

/// The tenant a person's account is in.
pub(super) async fn tenant(
    hub: &Hosted,
    person: &mut crate::tenancy::tests::tenants::Person,
) -> String {
    let who: Value = hub.call(person, "whoami", json!({})).await;
    let subject_payload = devagotchi_mcp::outputs::payload_of(&who);
    let subject = subject_payload["subject"].as_str().unwrap().to_string();
    let store = hub.accounts.store();
    let mut connection = store.read().await.unwrap();
    store
        .tenant_of(&mut connection, crate::store::Lookup::Account(&subject))
        .await
        .unwrap()
        .expect("an account has a tenant")
}
