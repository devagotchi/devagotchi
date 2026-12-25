//! Setting a domain's records through the space's own connection to its DNS provider: a
//! stand-in Cloudflare (its API's paths and answers, `crate::deployment::dns::zone::cloudflare`) that mirrors
//! what it holds into the stand-in resolver, as Cloudflare's nameservers would. The records the
//! domain has of its own are replaced only when the person says so; the key never leaves the hub.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, put},
};
use serde_json::{Value, json};

use super::dns::StandIn;
use super::{EDGE, address, change, code, domain, hub, starter, tenant};
use crate::connections::{Connections, store::Held};

const KEY: &str = "cf-test-token-5f2a";

#[derive(Clone)]
struct Cloudflare {
    records: Arc<Mutex<Vec<Value>>>,
    dns: StandIn,
    named: Arc<Mutex<BTreeSet<String>>>,
}

impl Cloudflare {
    /// What the provider holds, answered by its nameservers.
    fn publish(&self) {
        let records = self.records.lock().unwrap();
        let mut named = self.named.lock().unwrap();
        named.extend(
            records
                .iter()
                .map(|r| r["name"].as_str().unwrap().to_string()),
        );
        for name in named.iter() {
            let of = |kind: &str| -> Vec<String> {
                (records.iter())
                    .filter(|r| r["name"] == name.as_str() && r["type"] == kind)
                    .map(|r| r["content"].as_str().unwrap().to_string())
                    .collect()
            };
            let ips: Vec<Ipv4Addr> = of("A").iter().map(|ip| ip.parse().unwrap()).collect();
            self.dns.a(name, &ips);
            let texts = of("TXT");
            self.dns
                .txt(name, &texts.iter().map(String::as_str).collect::<Vec<_>>());
        }
    }
}

fn ok(result: Value) -> Response {
    Json(json!({"success": true, "errors": [], "messages": [], "result": result})).into_response()
}

fn allowed(headers: &HeaderMap) -> Result<(), Response> {
    if headers.get("authorization").and_then(|v| v.to_str().ok()) == Some(&format!("Bearer {KEY}"))
    {
        return Ok(());
    }
    let refused =
        json!({"success": false, "errors": [{"code": 10000, "message": "Authentication error"}]});
    Err((StatusCode::FORBIDDEN, Json(refused)).into_response())
}

async fn zones(headers: HeaderMap, Query(query): Query<Vec<(String, String)>>) -> Response {
    if let Err(refused) = allowed(&headers) {
        return refused;
    }
    let name = query
        .iter()
        .find(|(k, _)| k == "name")
        .map(|(_, v)| v.as_str());
    match name {
        Some("spare-domain.com") => {
            ok(json!([{"id": "zone1", "name": "spare-domain.com", "status": "active"}]))
        }
        _ => ok(json!([])),
    }
}

async fn list(
    State(cf): State<Cloudflare>,
    headers: HeaderMap,
    Query(query): Query<Vec<(String, String)>>,
) -> Response {
    if let Err(refused) = allowed(&headers) {
        return refused;
    }
    let name = query
        .iter()
        .find(|(k, _)| k == "name")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let records = cf.records.lock().unwrap();
    ok(Value::Array(
        records
            .iter()
            .filter(|r| r["name"] == name.as_str())
            .cloned()
            .collect(),
    ))
}

async fn create(
    State(cf): State<Cloudflare>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(refused) = allowed(&headers) {
        return refused;
    }
    let record = {
        let mut records = cf.records.lock().unwrap();
        let record = json!({"id": format!("rec{}", records.len() + 1), "type": body["type"],
            "name": body["name"], "content": body["content"], "proxied": body["proxied"]});
        records.push(record.clone());
        record
    };
    cf.publish();
    ok(record)
}

async fn overwrite(
    State(cf): State<Cloudflare>,
    headers: HeaderMap,
    Path((_, id)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    if let Err(refused) = allowed(&headers) {
        return refused;
    }
    let record = json!({"id": id, "type": body["type"], "name": body["name"],
        "content": body["content"], "proxied": body["proxied"]});
    {
        let mut records = cf.records.lock().unwrap();
        records.retain(|r| r["id"] != id.as_str());
        records.push(record.clone());
    }
    cf.publish();
    ok(record)
}

async fn delete(
    State(cf): State<Cloudflare>,
    headers: HeaderMap,
    Path((_, id)): Path<(String, String)>,
) -> Response {
    if let Err(refused) = allowed(&headers) {
        return refused;
    }
    cf.records
        .lock()
        .unwrap()
        .retain(|r| r["id"] != id.as_str());
    cf.publish();
    ok(json!({"id": id}))
}

async fn stand_in(dns: &StandIn, holds: Vec<Value>) -> (String, Cloudflare) {
    let cf = Cloudflare {
        records: Arc::new(Mutex::new(holds)),
        dns: dns.clone(),
        named: Arc::default(),
    };
    cf.publish();
    let app = Router::new()
        .route("/zones", get(zones))
        .route("/zones/{zone}/dns_records", get(list).post(create))
        .route(
            "/zones/{zone}/dns_records/{id}",
            put(overwrite).delete(delete),
        )
        .with_state(cf.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base, cf)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_space_s_own_cloudflare_sets_its_records_and_replaces_its_old_ones_only_when_asked() {
    let dns = StandIn::start().await;
    let Some(hub) = hub(&dns).await else { return };
    // The domain serves the person's old site today.
    let (base, cf) = stand_in(
        &dns,
        vec![json!({"id": "old1", "type": "A", "name": "spare-domain.com", "content": "198.51.100.4", "proxied": false})],
    )
    .await;
    hub.hub.domains.send_zone_calls_to(&base);
    let alice = hub.first_connect("Claude").await;
    starter(&hub, &alice).await;
    let tenant = tenant(&hub, &alice).await;

    // Her own Cloudflare connection, made on her connections screen, and one to a service
    // that keeps no DNS.
    let connections = hub.hub.connections.clone().unwrap();
    for (name, service) in [("cf", "cloudflare"), ("mail", "resend")] {
        let sealed = connections
            .sealer()
            .seal(&Connections::sealed_as(&tenant, name), KEY);
        let held = Held::Sealed {
            key: &sealed,
            hint: "…5f2a",
        };
        (hub.accounts
            .save_connection(&tenant, "acct_alice", name, service, held))
        .await
        .unwrap();
    }
    let (_, added) = change(
        &hub,
        &alice.cookie,
        "/domains",
        json!({"domain": "spare-domain.com"}),
    )
    .await;
    let offered = &added["address"]["domains"]["connections"];
    assert_eq!(
        offered,
        &json!([{"name": "cf", "provider": "Cloudflare"}]),
        "{added}"
    );

    // What is there is hers: without her yes, nothing at all is changed.
    let set = |connection: &str, replace: bool| json!({"domain": "spare-domain.com", "connection": connection, "replace": replace});
    let (status, refused) = change(&hub, &alice.cookie, "/domains/set", set("cf", false)).await;
    assert_eq!(
        (status, code(&refused)),
        (StatusCode::CONFLICT, "records_in_the_way"),
        "{refused}"
    );
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("198.51.100.4"),
        "{refused}"
    );
    assert_eq!(cf.records.lock().unwrap().len(), 1);

    let (_, refused) = change(&hub, &alice.cookie, "/domains/set", set("mail", true)).await;
    assert_eq!(code(&refused), "dns_not_supported", "{refused}");
    let (_, refused) = change(&hub, &alice.cookie, "/domains/set", set("nobody", true)).await;
    assert_eq!(code(&refused), "connection_not_found", "{refused}");

    // With her yes: the TXT made, her A record pointed here, and live once DNS answers it.
    let (status, done) = change(&hub, &alice.cookie, "/domains/set", set("cf", true)).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    let recorded = done["recorded"].as_str().unwrap();
    assert!(
        recorded.contains("create TXT _hub-verify.spare-domain.com"),
        "{recorded}"
    );
    assert!(
        recorded.contains(&format!("update A 198.51.100.4 to A {EDGE}")),
        "{recorded}"
    );
    assert!(recorded.contains("spare-domain.com: live"), "{recorded}");
    assert_eq!(
        domain(&done["address"], "spare-domain.com")["live"],
        true,
        "{done}"
    );
    let held = cf.records.lock().unwrap().clone();
    assert_eq!(held.len(), 2, "{held:?}");

    // Set again: nothing to change.
    let (_, again) = change(&hub, &alice.cookie, "/domains/set", set("cf", false)).await;
    assert!(
        again["recorded"]
            .as_str()
            .unwrap()
            .contains("nothing to change"),
        "{again}"
    );

    // Her key is in no answer, and in no line of the audit.
    let (_, page) = address(&hub, &alice.cookie, None).await;
    for text in [page.to_string(), done.to_string(), again.to_string()] {
        assert!(!text.contains(KEY));
    }
    let lines = hub.hub.audit.after(0, 1000).await.unwrap();
    assert!(!format!("{lines:?}").contains(KEY));
}
