//! Cloud Admin › Site's tests, a file per subject: the words' and codes' rules (`rules`, no
//! store), a page's words as its head and the sitemap serve them and as restored (`pages`), the
//! verification codes and what search engines read (`search`), and who may see and change it
//! (`permissions`). Over HTTP as the router serves them, on a hosted hub run by `github:42` with
//! the built-in site, on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

mod pages;
mod permissions;
mod rules;
mod search;

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};

/// Where the built-in site's pages are (`site.json` names its domain).
pub(super) const SITE: &str = "https://devagotchi.com";

/// A hosted hub run by `github:42`, with the built-in site.
pub(super) async fn world() -> Option<Hosted> {
    hosted_with(None, |_, _| json!({ "operators": ["github:42"] })).await
}

/// The operator signed in, as their browser's cookie.
pub(super) async fn operator(hub: &Hosted) -> String {
    crate::commercial::tenancy::web::tests::operator::operator_cookie(hub).await
}

/// `email`'s account holding the built-in role `role`, signed in: its cookie.
pub(super) async fn holding(hub: &Hosted, email: &str, role: &str) -> String {
    let accounts = &hub.accounts;
    let account = accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    accounts
        .authz()
        .grant(&account.id, role, "server", None)
        .await
        .unwrap();
    format!(
        "dg_session={}; dg_staff={}",
        accounts.open_session(&account.id, None).await.unwrap(),
        accounts.open_staff_session(&account.id).await.unwrap()
    )
}

/// A public page's body.
pub(super) async fn page(hub: &Hosted, path: &str) -> String {
    let response = hub
        .http
        .get(format!("{}{path}", hub.url))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200, "{path}");
    response.text().await.unwrap()
}

/// What `/api/v1/site/<path>` answers, as this hub's own page asks.
pub(super) async fn read(hub: &Hosted, path: &str, cookie: &str) -> (u16, Value) {
    let response = hub
        .http
        .get(format!("{}/api/v1/site/{path}", hub.url))
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A change posted to `/api/v1/site/<path>` from `origin`, as a browser sends it: same-origin from
/// this hub's own page, cross-site from any other.
pub(super) async fn post_from(
    hub: &Hosted,
    path: &str,
    cookie: &str,
    origin: &str,
    body: Value,
) -> (u16, Value) {
    let response = hub
        .http
        .post(format!("{}/api/v1/site/{path}", hub.url))
        .header(header::ORIGIN, origin)
        .header(
            "sec-fetch-site",
            if origin == hub.url {
                "same-origin"
            } else {
                "cross-site"
            },
        )
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A change from this hub's own page.
pub(super) async fn post(hub: &Hosted, path: &str, cookie: &str, body: Value) -> (u16, Value) {
    post_from(hub, path, cookie, &hub.url.clone(), body).await
}

/// Refused with `code` and `status`.
pub(super) fn refused(answer: &(u16, Value), status: u16, code: &str) {
    let (got, body) = answer;
    assert_eq!(*got, status, "{body}");
    assert_eq!(body["error"]["code"], code, "{body}");
    assert!(
        !body["error"]["message"].as_str().unwrap().is_empty(),
        "{body}"
    );
}

/// The content of the head's `<meta {kind}="{key}" content="…">`, if it has one.
pub(super) fn meta<'a>(html: &'a str, kind: &str, key: &str) -> Option<&'a str> {
    let head = html.split("</head>").next()?;
    let open = format!("<meta {kind}=\"{key}\" content=\"");
    let rest = head.split(&open).nth(1)?;
    rest.split('"').next()
}

/// The page's `<title>`.
pub(super) fn title(html: &str) -> &str {
    html.split("<title>")
        .nth(1)
        .and_then(|rest| rest.split("</title>").next())
        .unwrap_or_default()
}

/// The latest events of the hub's home tenant: where the site's changes are audited.
pub(super) async fn chain(hub: &Hosted) -> Vec<(String, String)> {
    let accounts = &hub.accounts;
    let home = accounts.home_tenant().await.unwrap();
    accounts
        .events(&home, 50)
        .await
        .unwrap()
        .into_iter()
        .map(|event| (event.event, event.detail))
        .collect()
}
