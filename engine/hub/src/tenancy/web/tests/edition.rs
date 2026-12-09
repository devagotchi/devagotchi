//! An edition's operator page asks the hub through its handle (`extensions::HubHandle`,
//! increment 363, cloud edition C18): mounted with `mount_with`, its route learns who the
//! signed-in operator is and what every tenant used, and answers in the hub's own page;
//! anyone else gets the empty 404 an unknown path gets. On the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderMap, StatusCode},
    routing::get,
};
use serde_json::json;

use super::operator::operator_cookie;
use crate::extensions::{Extensions, HubHandle, RouteMount};
use crate::tenancy::tests::tenants::{Hosted, hosted_with_edition};

/// An edition's page: the operator's id and how many tenants the usage lists.
struct Edition;

impl RouteMount for Edition {
    fn mount_with(&self, router: Router, hub: HubHandle) -> Router {
        router.route(
            "/edition/usage",
            get(move |headers: HeaderMap| {
                let hub = hub.clone();
                async move {
                    let Some(operator) = hub.operator(&headers).await else {
                        return HubHandle::hidden();
                    };
                    let usage = hub.usage(7).await.unwrap();
                    let body = format!(
                        "<h1>Edition</h1><p id=\"who\">{}</p><p id=\"tenants\">{}</p>",
                        HubHandle::escape(&operator),
                        usage.tenants.len()
                    );
                    HubHandle::page(StatusCode::OK, "Edition", &body)
                }
            }),
        )
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_editions_page_asks_the_hub_who_the_operator_is_and_what_everyone_used() {
    let stores: Vec<Option<String>> = crate::store::testing::empty_postgres()
        .await
        .into_iter()
        .map(Some)
        .collect();
    for store in stores {
        let edition = Extensions::core().with_routes(Arc::new(Edition));
        let hub = or_skip!(hosted_with_edition(
            store.as_deref(),
            |_, _| json!({ "operators": ["github:42"] }),
            edition
        ));
        asks(hub).await;
    }
}

async fn asks(hub: Hosted) {
    let operator = operator_cookie(&hub).await;
    let mut person = hub.first_connect("Claude").await;
    hub.call(&mut person, "whoami", json!({})).await;
    hub.hub.analytics.as_ref().unwrap().flush().await;

    let (status, html) = Hosted::text(hub.get("/edition/usage", Some(&operator)).await).await;
    assert_eq!(status, 200, "{html}");
    let operator_id = hub.config.owner_id().unwrap();
    for expected in [
        "<h1>Edition</h1>",
        &format!("<p id=\"who\">{operator_id}</p>"),
        "<p id=\"tenants\">1</p>",
        "<!doctype html>",
    ] {
        assert!(
            html.to_lowercase().contains(&expected.to_lowercase()),
            "{expected:?} in {html}"
        );
    }
    let (missing, _) = Hosted::text(hub.get("/no-such-page", None).await).await;
    for cookie in [None, Some(person.cookie.as_str())] {
        let (status, body) = Hosted::text(hub.get("/edition/usage", cookie).await).await;
        assert_eq!((status, body.is_empty()), (missing, true), "{cookie:?}");
    }
}
