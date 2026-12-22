//! The service's names and the paths of its parts (ADR 0011), a file per subject: the rules a
//! path and a name are read by (`paths`), the server's IP address loading every part
//! (`address`), a name added from Cloud Admin (`names`), a part's own name only once proven
//! (`proof`), the AI address on the name it was given (`mcp`), a session per name and the
//! panel's own (`sessions`), the addresses each name's
//! documents give (`discovery`), the edge's certificate question (`tls_ask`). Over HTTP on the
//! test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it), as a browser and an AI app call it.

mod address;
mod discovery;
mod mcp;
mod names;
mod paths;
mod proof;
mod sessions;
mod tls_ask;

use axum::http::header;
use serde_json::{Value, json};

use super::model::{CertificateProof, DnsProof};
use super::proof::service::Found;
use crate::identity::accounts::roles::Role;
use crate::tenancy::tests::hosted::{Hosted, hosted_with, set_cookie};

const PASSWORD: &str = "a long enough password";

/// The server's public address in these tests (TEST-NET-3).
const IP: &str = "203.0.113.7";

/// A hosted hub whose app is `app.example.localhost`, with the site, sign-in, MCP, the API and
/// Cloud Admin given names of their own; requests reach it on loopback and name their host.
async fn hub() -> Option<(Hosted, String)> {
    let mut port = String::new();
    let hub = hosted_with(None, |_, url| {
        port = url.rsplit_once(':').unwrap().1.to_string();
        json!({
            "public_url": format!("http://app.example.localhost:{port}"),
            "hosts": { "site": "example.localhost", "auth": "auth.example.localhost",
                "mcp": "mcp.example.localhost", "api": "api.example.localhost",
                "ops": "ops.example.localhost" }
        })
    })
    .await?;
    Some((hub, port))
}

/// `name`'s address as a browser writes it.
fn at(name: &str, port: &str) -> String {
    format!("http://{name}:{port}")
}

async fn get(hub: &Hosted, host: &str, path: &str) -> reqwest::Response {
    hub.http
        .get(format!("{}{path}", hub.url))
        .header(header::HOST, host)
        .send()
        .await
        .unwrap()
}

fn location(response: &reqwest::Response) -> String {
    response.headers()[header::LOCATION]
        .to_str()
        .unwrap()
        .to_string()
}

/// Every name's check answers `dns` and `certificate` from now on, and the list is checked.
async fn checked(hub: &Hosted, names: &[&str], dns: DnsProof, certificate: CertificateProof) {
    for name in names {
        hub.hub.names.answer(
            name,
            Found {
                dns,
                certificate,
                message: None,
            },
        );
    }
    hub.hub.check_names(hub.accounts.store()).await.unwrap();
}

/// `name`, proven: its DNS here and a certificate a browser trusts.
async fn proven(hub: &Hosted, names: &[&str]) {
    checked(hub, names, DnsProof::Here, CertificateProof::Valid).await;
}

/// An operator of the hub, signed in with a password on `host` (with its port): the account, and
/// the cookies its sign-in set (the session's and the panel's), as one `Cookie` header.
async fn operator(hub: &Hosted, host: &str, origin: &str) -> (String, String) {
    let account = hub
        .accounts
        .sign_up_password("operator@example.com", PASSWORD)
        .await
        .unwrap();
    let link = hub
        .accounts
        .issue_role_link(Role::Operator, "server")
        .await
        .unwrap();
    hub.accounts
        .spend_role_link(&link, &account.id)
        .await
        .unwrap();
    hub.config.know_role(&account.id, Role::Operator, true);
    let signed = hub
        .http
        .post(format!("{}/auth/password", hub.url))
        .header(header::HOST, host)
        .header(header::ORIGIN, origin)
        .form(&[
            ("email", "operator@example.com"),
            ("password", PASSWORD),
            ("return_to", "/cloud"),
        ])
        .send()
        .await
        .unwrap();
    let session = set_cookie(&signed, "dg_session").expect("a session");
    let staff = set_cookie(&signed, "dg_staff").expect("the panel's session");
    (account.id, format!("{session}; {staff}"))
}

/// A JSON post to the hub's API on `host`, from its own page there.
async fn post(
    hub: &Hosted,
    host: &str,
    origin: &str,
    cookie: &str,
    path: &str,
    body: Value,
) -> (u16, Value) {
    let answer = hub
        .http
        .post(format!("{}{path}", hub.url))
        .header(header::HOST, host)
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = answer.status().as_u16();
    (status, answer.json().await.unwrap_or(Value::Null))
}

/// A JSON read of the hub's API on `host`, from its own page there.
async fn read(hub: &Hosted, host: &str, cookie: &str, path: &str) -> (u16, Value) {
    let answer = hub
        .http
        .get(format!("{}{path}", hub.url))
        .header(header::HOST, host)
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    let status = answer.status().as_u16();
    (status, answer.json().await.unwrap_or(Value::Null))
}
