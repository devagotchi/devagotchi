//! Every module's declaration is whole and true of the hub it is plugged into, and staff read the
//! list with each one's switch and health.

use std::collections::BTreeSet;

use serde_json::Value;

use super::service::CORE;
use crate::commercial::tenancy::web::tests::operator::{hub_on, operator_cookie};

#[test]
fn each_module_is_declared_once_and_says_what_it_is() {
    let mut keys = BTreeSet::new();
    for module in CORE {
        assert!(keys.insert(module.key), "{} is declared twice", module.key);
        assert!(
            module
                .key
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b == b'_'),
            "{}",
            module.key
        );
        assert!(
            !module.title.is_empty() && module.holds.ends_with('.'),
            "{}: a title, and a sentence on what it does",
            module.key
        );
        if let Some(flag) = module.switch {
            assert_eq!(flag.owner(), module.key, "{} owns its switch", module.key);
        }
        for screen in module.screens {
            assert!(screen.path.starts_with('/'), "{}", screen.path);
        }
    }
}

/// A module's switch closes every endpoint it has: none is left open beside it.
#[test]
fn every_endpoint_of_a_module_with_a_switch_is_behind_it() {
    for module in CORE {
        let Some(flag) = module.switch else { continue };
        for endpoint in module.api.iter().flat_map(|(_, endpoints)| *endpoints) {
            assert_eq!(endpoint.flag(), Some(flag.key), "{}", endpoint.name);
        }
    }
}

#[test]
fn every_tool_a_module_names_is_one_the_hub_serves() {
    let served = crate::engine::api::tool_inputs();
    for module in CORE {
        for tool in module.tools {
            assert!(served.contains_key(*tool), "{}: {tool}", module.key);
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_read_the_modules_with_their_health_and_a_customer_does_not() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let read = async |cookie: Option<&str>| {
        let mut request = hub
            .http
            .get(format!("{}{}", hub.url, super::http::MODULES_LIST.path))
            .header("sec-fetch-site", "same-origin");
        if let Some(cookie) = cookie {
            request = request.header(reqwest::header::COOKIE, cookie);
        }
        let answer = request.send().await.unwrap();
        (
            answer.status().as_u16(),
            answer.json::<Value>().await.unwrap(),
        )
    };
    let (status, listed) = read(Some(&owner)).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["can_change"], true);
    let modules = listed["modules"].as_array().unwrap();
    assert_eq!(modules.len(), CORE.len());
    // Every table a module says is its own is there.
    let mut connection = hub.accounts.store().read().await.unwrap();
    for module in CORE {
        for table in module.tables {
            let there: Option<String> = sqlx::query_scalar("SELECT to_regclass($1)::text")
                .bind(table)
                .fetch_one(&mut *connection)
                .await
                .unwrap();
            assert!(there.is_some(), "{}: {table}", module.key);
        }
    }
    let connections = &modules[0];
    assert_eq!(connections["key"], "connections");
    assert_eq!(connections["on"], true);
    assert_eq!(connections["switch"], "connections.on");
    assert_eq!(connections["custom_rules"], false);
    assert_eq!(connections["health"]["condition"], "working", "{listed}");
    let (status, _) = read(None).await;
    assert!(status == 401 || status == 404, "{status}");
}
