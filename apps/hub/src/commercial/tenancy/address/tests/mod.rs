//! The address page and a space's own domain: the rules a domain and a session are held to
//! (`rules`), the DNS lookup against a stand-in resolver (`dns`), adding, checking, making live,
//! moving, replacing and removing a domain over HTTP on the test Postgres (`domains`), setting
//! its records through the space's own DNS connection against a stand-in provider (`provider`),
//! signing in on it (`handoff`), and all of it behind its release flag (`flags`). No real DNS, DNS provider or certificate authority is called.

pub(crate) mod dns;
mod domains;
mod flags;
mod handoff;
mod provider;
mod rules;

use std::net::Ipv4Addr;

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::lookup::service::Resolver;
use crate::commercial::tenancy::tests::{
    access::site_dir,
    hosted::{Hosted, Person, hosted_with},
};
use crate::deployment::dns::model::Address;

/// The suffix the test hub gives its addresses on.
pub(crate) const SUFFIX: &str = "hub.example.net";
/// The server's public address every space's domain points at.
pub(crate) const EDGE: Ipv4Addr = Ipv4Addr::new(203, 0, 113, 7);

/// A hosted hub on [`SUFFIX`] with two plans (Free gives no domain or username, Starter one of
/// each), its edge at [`EDGE`], and its DNS checks asked of `resolver`.
pub(crate) async fn hub(resolver: &dns::StandIn) -> Option<Hosted> {
    let hosted = hosted_with(None, |dir, _| {
        let site = site_dir(dir, "site", |value| {
            value["plans"] = json!([
                { "id": "free", "name": "Free", "price": "Free",
                  "limits": { "projects": 1, "usernames": 0, "domains": 0 } },
                { "id": "starter", "name": "Starter", "price": "Ask",
                  "limits": { "usernames": 1, "domains": 1 } }
            ]);
        });
        json!({
            "site": { "dir": site.to_string_lossy() },
            "tenancy": { "mode": "multi", "domains": [SUFFIX], "starts_per_hour": 100,
                         "anonymous_connect": true }
        })
    })
    .await?;
    hosted.hub.dns.point_at(Address {
        ipv4: Some(EDGE),
        ipv6: None,
    });
    (hosted.hub.domains).resolve_with(Resolver::new(vec![resolver.addr]));
    Some(hosted)
}

/// The tenant `person`'s token is for.
pub(crate) async fn tenant(hub: &Hosted, person: &Person) -> String {
    let grant = hub.accounts.verify_access(&person.token).await;
    grant.unwrap().unwrap().account.tenant
}

/// `person` is on the Starter plan.
pub(crate) async fn starter(hub: &Hosted, person: &Person) {
    let tenant = tenant(hub, person).await;
    (hub.accounts.set_plan(&tenant, "starter", "acct_operator"))
        .await
        .unwrap();
}

/// `GET path` with `cookie`, as if the request came to `host` (the hub's own when `None`).
pub(crate) async fn get(
    hub: &Hosted,
    path: &str,
    cookie: Option<&str>,
    host: Option<&str>,
) -> reqwest::Response {
    let mut request = hub.http.get(format!("{}{path}", hub.url));
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    if let Some(host) = host {
        request = request.header(header::HOST, host);
    }
    request.send().await.unwrap()
}

/// The address page's answer for `cookie` on `host`: status and body.
pub(crate) async fn address(hub: &Hosted, cookie: &str, host: Option<&str>) -> (StatusCode, Value) {
    let response = get(hub, "/api/v1/tenancy/address", Some(cookie), host).await;
    let status = response.status();
    (status, response.json().await.unwrap())
}

/// A change on the address page from this hub's own page: status and body.
pub(crate) async fn change(
    hub: &Hosted,
    cookie: &str,
    path: &str,
    body: Value,
) -> (StatusCode, Value) {
    let response = hub
        .http
        .post(format!("{}/api/v1/tenancy/address{path}", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status();
    (status, response.json().await.unwrap())
}

/// The refusal code of an answer.
pub(crate) fn code(body: &Value) -> &str {
    body["error"]["code"].as_str().unwrap_or_default()
}

/// The answer's domain `name`.
pub(crate) fn domain<'a>(answer: &'a Value, name: &str) -> &'a Value {
    let domains = answer["domains"]["domains"].as_array().unwrap();
    domains
        .iter()
        .find(|domain| domain["domain"] == name)
        .unwrap_or_else(|| panic!("no {name} in {answer}"))
}

/// The token a domain's TXT record is to hold.
pub(crate) fn token(answer: &Value, name: &str) -> String {
    let records = domain(answer, name)["records"].as_array().unwrap();
    records[0]["value"].as_str().unwrap().to_string()
}
