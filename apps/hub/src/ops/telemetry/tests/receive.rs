//! The receiving hub keeps a report that checks out and refuses anything else. On the test
//! Postgres.

use serde_json::{Value, json};

use super::super::model::make;
use super::super::*;
use super::{made, making, tools};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_receiving_hub_keeps_a_report_that_checks_out_and_refuses_anything_else() {
    use crate::commercial::tenancy::tests::tenants::hosted_with;
    let hub = devagotchi_store::or_skip!(hosted_with(None, |_, _| {
        json!({ "telemetry": { "receive": true } })
    }));
    let post = |body: String| {
        hub.http
            .post(format!("{}/api/v1/telemetry/reports", hub.url))
            .header("content-type", "application/json")
            .body(body)
            .send()
    };
    let today = day_of(crate::engine::system::now_secs());
    let report = make(
        model::Making {
            id: "cd".repeat(16),
            ..making(&today, 0, 3 * DAY)
        },
        &made(),
        &tools(),
    );
    let body = serde_json::to_string(&report).unwrap();
    assert_eq!(post(body.clone()).await.unwrap().status(), 204);
    assert_eq!(
        post(body.clone()).await.unwrap().status(),
        204,
        "a repeat replaces"
    );
    let mut extra: Value = serde_json::from_str(&body).unwrap();
    extra["hostname"] = json!("laptop-of-sam");
    let mut outside = report.clone();
    outside.machines.insert("laptop-of-sam".into(), 1);
    let mut old = report.clone();
    old.day = "2020-01-01".into();
    for refused in [
        extra.to_string(),
        serde_json::to_string(&outside).unwrap(),
        serde_json::to_string(&old).unwrap(),
        "not json".into(),
    ] {
        assert_eq!(post(refused).await.unwrap().status(), 400);
    }
    let received = store::received(hub.hub.audit.store(), "2000-01-01")
        .await
        .unwrap();
    assert_eq!(received.len(), 1);
    assert!(
        !received[0].1.contains("127.0.0.1"),
        "never the sender's address"
    );
    let totals = http::totals(&received);
    assert_eq!(totals.reports, 1);
    assert_eq!(totals.clients.get("claude"), Some(&7));
    // Kept with the install it came from, for Cloud Admin's Installs.
    let install: Option<String> =
        sqlx::query_scalar("SELECT install FROM telemetry_received WHERE id = $1")
            .bind("cd".repeat(16))
            .fetch_one(hub.hub.audit.store().admin())
            .await
            .unwrap();
    assert_eq!(install, super::ORIGIN.hub);

    // A hub that does not receive answers as for an unknown path.
    let other = devagotchi_store::or_skip!(hosted_with(None, |_, _| json!({})));
    let answer = other
        .http
        .post(format!("{}/api/v1/telemetry/reports", other.url))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), 404);
}

/// POA&M 192: an install that names no report address of its own sends to the site's
/// `links.telemetry`, which is the hosted service's own receiver: `https://` its site's domain at
/// the path a receiving hub takes reports on, under the API, which every name answers and none
/// sends on. The hosted edition receiving, reached by that name, keeps a report sent there.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_default_report_address_is_where_the_hosted_service_receives() {
    use crate::commercial::tenancy::tests::tenants::hosted_with;
    use crate::deployment::hosts::paths::model::{Part, home, sent_on};
    let site = crate::site::builtin();
    let domain = site.info.product.domain.clone();
    let default = site
        .link("telemetry")
        .expect("the built-in site names one")
        .to_string();
    let uri: axum::http::Uri = default.parse().unwrap();
    assert_eq!(
        (uri.scheme_str(), uri.host(), uri.path()),
        (
            Some("https"),
            Some(domain.as_str()),
            super::super::web::REPORTS
        ),
        "{default}"
    );
    assert_eq!(home(uri.path()), Some(Part::Api));
    assert_eq!(sent_on(uri.path()), None, "never sent on to another name");
    assert_eq!(endpoint(&super::config_without_endpoint()), Some(default));

    let hub = devagotchi_store::or_skip!(hosted_with(None, |_, _| {
        json!({
            "telemetry": { "receive": true },
            "hosts": { "site": domain, "auth": format!("auth.{domain}"),
                "mcp": format!("mcp.{domain}"), "api": format!("api.{domain}") }
        })
    }));
    let today = day_of(crate::engine::system::now_secs());
    let report = make(
        model::Making {
            id: "ef".repeat(16),
            ..making(&today, 0, 3 * DAY)
        },
        &made(),
        &tools(),
    );
    let answer = hub
        .http
        .post(format!("{}{}", hub.url, uri.path()))
        .header(axum::http::header::HOST, &domain)
        .header("content-type", "application/json")
        .body(serde_json::to_string(&report).unwrap())
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), 204, "{}", answer.text().await.unwrap());
}
