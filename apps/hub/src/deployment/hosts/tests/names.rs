//! A name added from Cloud Admin › Settings › Domains (any ending) loads every part under its
//! path at once, on a hub that refuses every name it does not hold; given a part, it opens that
//! part at its root. The list's refusals, its permission and its audit.

use axum::http::{StatusCode, header};
use serde_json::json;

use super::{at, get, location, operator, post, read};
use crate::commercial::tenancy::tests::hosted::{Hosted, hosted_with};

/// A hosted hub that routes by host (it lists a suffix for its spaces), so a name nobody holds
/// is refused; its app at `app.example.localhost`.
async fn routing() -> Option<(Hosted, String)> {
    let mut port = String::new();
    let hub = hosted_with(None, |_, url| {
        port = url.rsplit_once(':').unwrap().1.to_string();
        json!({
            "public_url": format!("http://app.example.localhost:{port}"),
            "tenancy": { "mode": "multi", "domains": ["hub.example.localhost"],
                "starts_per_hour": 100, "anonymous_connect": true }
        })
    })
    .await?;
    Some((hub, port))
}

#[tokio::test]
async fn a_name_added_from_the_list_loads_every_part_under_its_path() {
    let Some((hub, port)) = routing().await else {
        return;
    };
    let app = format!("app.example.localhost:{port}");
    let (_, cookie) = operator(&hub, &app, &at("app.example.localhost", &port)).await;
    let sh = format!("whatever-it-becomes.sh:{port}");
    // Not on the list: refused, every path.
    for path in ["/", "/auth/login", "/cloud"] {
        assert_eq!(
            get(&hub, &sh, path).await.status(),
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
    let origin = at("app.example.localhost", &port);
    let (status, added) = post(
        &hub,
        &app,
        &origin,
        &cookie,
        "/api/v1/hosts/add",
        json!({ "name": "Whatever-It-Becomes.SH" }),
    )
    .await;
    assert_eq!(status, 200, "{added}");
    assert_eq!(
        added["recorded"],
        "whatever-it-becomes.sh: every part under its path"
    );
    let listed = added["hosts"]["names"].as_array().unwrap();
    let entry = listed
        .iter()
        .find(|name| name["name"] == "whatever-it-becomes.sh")
        .expect("on the list");
    assert_eq!(entry["source"], "admin", "{entry}");
    assert_eq!(entry["part"], json!(null), "{entry}");

    // Every part, under its path, on the new name.
    for path in ["/", "/docs", "/auth/login", "/cloud"] {
        let answer = get(&hub, &sh, path).await;
        assert_eq!(answer.status(), StatusCode::OK, "{path}");
    }
    let ops = get(&hub, &sh, "/ops").await;
    assert_eq!(
        (ops.status(), location(&ops)),
        (StatusCode::SEE_OTHER, "/cloud".into())
    );
    let api = get(&hub, &sh, "/api/v1/identity/session").await;
    assert_eq!(api.status(), StatusCode::OK);
    let mcp = hub
        .http
        .post(format!("{}/mcp", hub.url))
        .header(header::HOST, &sh)
        .json(&json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}))
        .send()
        .await
        .unwrap();
    assert_eq!(mcp.status(), StatusCode::UNAUTHORIZED);

    // Given Cloud Admin, the name opens it at its root.
    let (status, moved) = post(
        &hub,
        &app,
        &origin,
        &cookie,
        "/api/v1/hosts/add",
        json!({ "name": "whatever-it-becomes.sh", "part": "ops" }),
    )
    .await;
    assert_eq!(status, 200, "{moved}");
    let root = get(&hub, &sh, "/").await;
    assert_eq!(
        (root.status(), location(&root)),
        (StatusCode::SEE_OTHER, "/cloud".into())
    );
}

#[tokio::test]
async fn the_list_refuses_what_it_cannot_hold_and_says_why() {
    let Some((hub, port)) = routing().await else {
        return;
    };
    let app = format!("app.example.localhost:{port}");
    let origin = at("app.example.localhost", &port);
    let (_, cookie) = operator(&hub, &app, &origin).await;
    for (body, code) in [
        (json!({ "name": "no dots here" }), "invalid_name"),
        (
            json!({ "name": "panel.example.sh", "part": "billing" }),
            "invalid_part",
        ),
        (
            json!({ "name": "203.0.113.9", "part": "ops" }),
            "address_takes_no_part",
        ),
        (
            json!({ "name": "quiet.hub.example.localhost" }),
            "name_is_a_space_address",
        ),
    ] {
        let (status, answer) = post(&hub, &app, &origin, &cookie, "/api/v1/hosts/add", body).await;
        assert_eq!(answer["error"]["code"], code, "{answer}");
        assert!(status == 400 || status == 409, "{status} {answer}");
    }
    // The install's names come back at every start; the name this page is open on stays.
    let (status, answer) = post(
        &hub,
        &app,
        &origin,
        &cookie,
        "/api/v1/hosts/remove",
        json!({ "name": "app.example.localhost" }),
    )
    .await;
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (409, Some("name_from_install"))
    );
    post(
        &hub,
        &app,
        &origin,
        &cookie,
        "/api/v1/hosts/add",
        json!({ "name": "other.example.sh" }),
    )
    .await;
    let other = format!("other.example.sh:{port}");
    let (_, here) = operator_again(&hub, &other, &at("other.example.sh", &port)).await;
    let (status, answer) = post(
        &hub,
        &other,
        &at("other.example.sh", &port),
        &here,
        "/api/v1/hosts/remove",
        json!({ "name": "other.example.sh" }),
    )
    .await;
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (409, Some("name_in_use")),
        "{answer}"
    );
    // From another name it goes, and the name is refused again.
    let (status, answer) = post(
        &hub,
        &app,
        &origin,
        &cookie,
        "/api/v1/hosts/remove",
        json!({ "name": "other.example.sh" }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(get(&hub, &other, "/").await.status(), StatusCode::NOT_FOUND);
    // Each change is in the audit, under its endpoint's name, with what it named and how it went.
    let lines: Vec<(String, String, String)> = hub
        .hub
        .audit
        .after(0, 1000)
        .await
        .unwrap()
        .into_iter()
        .filter(|entry| entry.tool.starts_with("hosts_"))
        .map(|entry| (entry.tool, entry.operation_id, entry.outcome))
        .collect();
    for line in [
        ("hosts_add", "no dots here", "invalid_name"),
        ("hosts_remove", "app.example.localhost", "name_from_install"),
        ("hosts_add", "other.example.sh", "ok"),
        ("hosts_remove", "other.example.sh", "name_in_use"),
        ("hosts_remove", "other.example.sh", "ok"),
    ] {
        let line = (line.0.to_string(), line.1.to_string(), line.2.to_string());
        assert!(lines.contains(&line), "{line:?} in {lines:?}");
    }
}

/// The operator of [`operator`], signing in again on `host`: the cookies that sign-in set there.
async fn operator_again(hub: &Hosted, host: &str, origin: &str) -> (u16, String) {
    let signed = hub
        .http
        .post(format!("{}/auth/password", hub.url))
        .header(header::HOST, host)
        .header(header::ORIGIN, origin)
        .form(&[
            ("email", "operator@example.com"),
            ("password", super::PASSWORD),
            ("return_to", "/cloud"),
        ])
        .send()
        .await
        .unwrap();
    let status = signed.status().as_u16();
    let session =
        crate::commercial::tenancy::tests::hosted::set_cookie(&signed, "dg_session").unwrap();
    let staff = crate::commercial::tenancy::tests::hosted::set_cookie(&signed, "dg_staff").unwrap();
    (status, format!("{session}; {staff}"))
}

#[tokio::test]
async fn only_staff_whose_role_allows_it_read_or_change_the_list() {
    let Some((hub, port)) = routing().await else {
        return;
    };
    let app = format!("app.example.localhost:{port}");
    // A customer, signed in: the empty answer an unknown path gets.
    let customer = hub
        .accounts
        .sign_up_password("customer@example.com", super::PASSWORD)
        .await
        .unwrap();
    let cookie = format!(
        "dg_session={}",
        hub.accounts.open_session(&customer.id, None).await.unwrap()
    );
    let (status, answer) = read(&hub, &app, &cookie, "/api/v1/hosts").await;
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (404, Some("not_found")),
        "{answer}"
    );
    // Signed out: told to sign in.
    let (status, answer) = read(&hub, &app, "", "/api/v1/hosts").await;
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (401, Some("sign_in_required"))
    );
}
