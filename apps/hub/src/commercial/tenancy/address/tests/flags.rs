//! A space's own domain behind its release flag, `tenancy.own_domains` (ADR 0027 point 1), both
//! ways, over HTTP on the test Postgres: off, the page's domains say `not_available` and every
//! domain endpoint answers it with the flag's words; on, as the plan says.

use axum::http::StatusCode;
use serde_json::json;

use super::dns::StandIn;
use super::{address, change, code, hub, starter};
use crate::commercial::tenancy::address::model::OWN_DOMAINS;
use crate::ops::flags::model::{Rule, Value};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_spaces_own_domain_is_not_available_while_its_flag_is_off_and_open_once_on() {
    let dns = StandIn::start().await;
    let Some(hub) = hub(&dns).await else { return };
    let alice = hub.first_connect("Claude").await;
    starter(&hub, &alice).await;
    let off = [Rule {
        when: Vec::new(),
        value: Value::Bool(false),
    }];
    hub.config
        .flags()
        .set("acct_operator", OWN_DOMAINS.key, &off)
        .await
        .unwrap();

    let (status, page) = address(&hub, &alice.cookie, None).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["domains"]["state"], "not_available", "{page}");
    assert_eq!(page["domains"]["limit"], json!(null), "{page}");
    // The username is not behind it.
    assert_ne!(page["username"]["state"], "not_available", "{page}");
    for (path, body) in [
        ("/domains", json!({ "domain": "spare-domain.com" })),
        ("/domains/check", json!({ "domain": "spare-domain.com" })),
        (
            "/domains/set",
            json!({ "domain": "spare-domain.com", "connection": "cf" }),
        ),
        ("/domains/remove", json!({ "domain": "spare-domain.com" })),
    ] {
        let (status, refused) = change(&hub, &alice.cookie, path, body).await;
        assert_eq!(
            (status, code(&refused)),
            (StatusCode::NOT_FOUND, "not_available"),
            "{path}: {refused}"
        );
        assert_eq!(refused["error"]["message"], OWN_DOMAINS.off, "{refused}");
    }

    // Back to what it ships with (on in this development build): the plan decides again.
    hub.config
        .flags()
        .set("acct_operator", OWN_DOMAINS.key, &[])
        .await
        .unwrap();
    let (_, page) = address(&hub, &alice.cookie, None).await;
    assert_eq!(page["domains"]["state"], "open", "{page}");
    let (status, added) = change(
        &hub,
        &alice.cookie,
        "/domains",
        json!({ "domain": "spare-domain.com" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{added}");
}
