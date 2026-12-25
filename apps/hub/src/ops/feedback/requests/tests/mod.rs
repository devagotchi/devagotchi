//! The requests' tests, a file per subject: a visitor's request from the site's page, kept, refused
//! and held to the hour's limits (`ask`), and Cloud Admin › Requests: who may read, answer and
//! close them, the audit chain and the emails (`staff`). Over HTTP as the router serves them, on a
//! hosted hub on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it), with a stand-in
//! mail server where a test reads what was sent.

mod ask;
mod staff;

use reqwest::header;
use serde_json::{Value, json};

use crate::clients::notify::mail::tests::stand_in::smtp::{self, Stub};
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};

/// The hub's owner address, where a new request is emailed.
pub(super) const OWNER: &str = "owner@hub.test";

/// A hosted hub; with `mail`, one that sends through that stand-in and names its owner address.
pub(super) async fn hub(mail: Option<&Stub>) -> Option<Hosted> {
    let url = mail.map(|stub| stub.url.clone());
    let hub = hosted_with(None, move |dir, _| match url {
        Some(url) => {
            let password = dir.join("smtp-password");
            std::fs::write(&password, "mail-pass\n").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&password, std::fs::Permissions::from_mode(0o600))
                    .unwrap();
            }
            json!({ "auth": { "email": { "smtp_url": url, "password_file": password.to_string_lossy(),
                                         "from": "Hub <hub@hub.test>" } } })
        }
        None => json!({}),
    })
    .await?;
    if mail.is_some() {
        hub.accounts
            .save_hub_settings(
                "server",
                &[("identity.owner_email".to_string(), OWNER.to_string())],
            )
            .await
            .unwrap();
        crate::ops::settings::store::apply_saved(&hub.config, &hub.accounts)
            .await
            .unwrap();
    }
    Some(hub)
}

/// A stand-in mail server.
pub(super) async fn mail() -> Stub {
    smtp::start("hub").await
}

/// What the stand-in received, once `count` messages are in (or ten seconds pass).
pub(super) async fn received(stub: &Stub, count: usize) -> Vec<smtp::Received> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while stub.received.lock().unwrap().len() < count && std::time::Instant::now() < deadline {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    stub.received.lock().unwrap().clone()
}

/// The form as a visitor fills it.
pub(super) fn filled<'a>(
    kind: &'a str,
    name: &'a str,
    message: &'a str,
) -> Vec<(&'a str, &'a str)> {
    vec![
        ("kind", kind),
        ("name", name),
        ("email", "ada@example.org"),
        ("message", message),
        ("company", "Analytical Engines"),
        ("builds", "With Claude"),
        ("leave_empty", ""),
    ]
}

/// The form posted from the site's own page: its status, where it went and the page it answered.
pub(super) async fn send(hub: &Hosted, form: &[(&str, &str)]) -> (u16, String, String) {
    let response = hub.form("/expert", None, form).await;
    let status = response.status().as_u16();
    let location = response
        .headers()
        .get(header::LOCATION)
        .map(|value| value.to_str().unwrap().to_string())
        .unwrap_or_default();
    (status, location, response.text().await.unwrap())
}

/// `email`'s account holding the built-in role `role`, signed in: its id and its cookies (its
/// session and the panel's beside it, ADR 0011).
pub(super) async fn holding(hub: &Hosted, email: &str, role: &str) -> (String, String) {
    let account = hub
        .accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    hub.accounts
        .authz()
        .grant(&account.id, role, "server", None)
        .await
        .unwrap();
    let cookie = format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(&account.id, None).await.unwrap(),
        hub.accounts.open_staff_session(&account.id).await.unwrap()
    );
    (account.id, cookie)
}

/// What Cloud Admin › Requests reads, as this hub's own page asks (`cookie` None: signed out).
pub(super) async fn list(hub: &Hosted, cookie: Option<&str>) -> (u16, Value) {
    let mut request = hub
        .http
        .get(format!("{}/api/v1/feedback/requests", hub.url))
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A change posted to `/api/v1/feedback/requests/<path>` from `origin`.
pub(super) async fn change_from(
    hub: &Hosted,
    path: &str,
    cookie: &str,
    origin: &str,
    body: Value,
) -> (u16, Value) {
    let response = hub
        .http
        .post(format!("{}/api/v1/feedback/requests/{path}", hub.url))
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A change from this hub's own page.
pub(super) async fn change(hub: &Hosted, path: &str, cookie: &str, body: Value) -> (u16, Value) {
    change_from(hub, path, cookie, &hub.url.clone(), body).await
}

/// Refused with `status` and `code`, leading back to Cloud Admin › Requests.
pub(super) fn refused(answer: &(u16, Value), status: u16, code: &str) {
    let (got, body) = answer;
    assert_eq!(*got, status, "{body}");
    assert_eq!(body["error"]["code"], code, "{body}");
    assert!(
        !body["error"]["message"].as_str().unwrap().is_empty(),
        "{body}"
    );
}

/// The latest events of the hub's home tenant: where requests are audited.
pub(super) async fn chain(hub: &Hosted) -> Vec<(String, String, String)> {
    let home = hub.accounts.home_tenant().await.unwrap();
    hub.accounts
        .events(&home, 50)
        .await
        .unwrap()
        .into_iter()
        .map(|event| (event.actor, event.event, event.detail))
        .collect()
}
