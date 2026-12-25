//! The first accounts over HTTP, the whole router as it serves (ADR 0020, POA&M 87): the claim, the
//! master account, sign-up with and without an invite, the welcome link of a customer staff added,
//! the profile gate and the offer to make the same login elsewhere. A file per subject; on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`).

mod admission;
mod claim;
mod claim_mail;
mod propagation;
mod reset;
mod sign_up;
mod welcome;

use reqwest::header;
use serde_json::Value;

use crate::commercial::tenancy::tests::tenants::Hosted;

/// A call as the hub's own page makes it: its status, its body and the cookies it set, as one
/// `Cookie` header's worth (`name=value; …`).
pub(super) struct Answer {
    pub status: u16,
    pub body: Value,
    pub cookies: String,
}

/// `method` `path` with `body` (a post) from the hub's own page, as `cookie`.
pub(super) async fn call(
    hub: &Hosted,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
    cookie: Option<&str>,
) -> Answer {
    let mut request = hub
        .http
        .request(method, format!("{}{path}", hub.url))
        .header("sec-fetch-site", "same-origin")
        .header(header::ORIGIN, &hub.url);
    if let Some(body) = body {
        request = request.json(&body);
    }
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    let cookies = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .filter_map(|value| value.split(';').next())
        .filter(|pair| !pair.ends_with('='))
        .collect::<Vec<_>>()
        .join("; ");
    let body = response.json().await.unwrap_or(Value::Null);
    Answer {
        status,
        body,
        cookies,
    }
}

pub(super) async fn get(hub: &Hosted, path: &str, cookie: Option<&str>) -> Answer {
    call(hub, reqwest::Method::GET, path, None, cookie).await
}

pub(super) async fn post(hub: &Hosted, path: &str, body: Value, cookie: Option<&str>) -> Answer {
    call(hub, reqwest::Method::POST, path, Some(body), cookie).await
}

/// The refusal code of an answer, or empty.
pub(super) fn code(answer: &Answer) -> &str {
    answer.body["error"]["code"].as_str().unwrap_or_default()
}

/// The hub's owner as the claim's second step sends them: what staff need, no age.
pub(super) fn operator(username: &str, email: &str) -> Value {
    serde_json::json!({
        "username": username,
        "email": email,
        "first_name": "Ada",
        "last_name": "Lovelace",
        "password": "a long and unusual passphrase",
    })
}

/// A person as the forms send them.
pub(super) fn person(username: &str, email: &str, age: &str) -> Value {
    serde_json::json!({
        "username": username,
        "email": email,
        "first_name": "Ada",
        "last_name": "Lovelace",
        "password": "a long and unusual passphrase",
        "age": age,
    })
}
