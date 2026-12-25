//! The app's AgenticFF over HTTP (`agenticff/app/http.rs`), as its screens call it: the person's
//! boards at a glance, a board's tickets, a ticket's story, a note and a close with its undo,
//! the approvals that wait and the steps approved ahead of time; each refused for another site,
//! a signed-out browser and someone without the board, with words that say what to do next; and
//! the ticket and approvals pages' buttons and the app's writing the same audit line. On the
//! test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`).

use axum::http::{StatusCode, header};
use serde_json::Value;

use crate::agenticff::NewTicket;
use crate::ui::web::tests::World;

mod approvals;
mod audited;
mod boards;
mod tickets;

const API: &str = "/api/v1/agenticff";

/// A read, as the app's page sends it (`site` is its `Sec-Fetch-Site`).
pub(super) async fn read(
    w: &World,
    path: &str,
    cookie: Option<&str>,
    site: &str,
) -> reqwest::Response {
    let mut request = w
        .http
        .get(format!("{}{API}{path}", w.url))
        .header("sec-fetch-site", site);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request.send().await.unwrap()
}

/// A change, as the app's page sends it: same-origin, with `origin` (this hub's, or not).
pub(super) async fn send(
    w: &World,
    path: &str,
    cookie: &str,
    origin: &str,
    body: Value,
) -> reqwest::Response {
    w.http
        .post(format!("{}{API}{path}", w.url))
        .header(header::COOKIE, cookie)
        .header(header::ORIGIN, origin)
        .header("sec-fetch-site", "same-origin")
        .json(&body)
        .send()
        .await
        .unwrap()
}

/// A press of one of the hub's own pages' buttons: a form from this hub's page.
pub(super) async fn press(
    w: &World,
    path: &str,
    cookie: &str,
    form: &[(&str, &str)],
) -> reqwest::Response {
    w.http
        .post(format!("{}{path}", w.url))
        .header(header::COOKIE, cookie)
        .header("sec-fetch-site", "same-origin")
        .form(form)
        .send()
        .await
        .unwrap()
}

pub(super) async fn ok(response: reqwest::Response) -> Value {
    let status = response.status();
    assert_eq!(response.headers()["cache-control"], "no-store");
    let body: Value = response.json().await.unwrap();
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

pub(super) async fn refusal(response: reqwest::Response, status: StatusCode, code: &str) -> Value {
    assert_eq!(response.headers()["cache-control"], "no-store", "{code}");
    let got = response.status();
    let body: Value = response.json().await.unwrap();
    assert_eq!(
        (got, body["error"]["code"].as_str()),
        (status, Some(code)),
        "{body}"
    );
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|m| !m.is_empty()),
        "{body}"
    );
    assert!(body["error"]["next"].as_str().is_some(), "{body}");
    body
}

pub(super) fn ticket(title: &str, priority: i64, depends_on: &[&str]) -> NewTicket {
    NewTicket {
        title: title.into(),
        priority: Some(priority),
        depends_on: depends_on.iter().map(|id| id.to_string()).collect(),
        ..NewTicket::default()
    }
}
