//! Telemetry: what a report may carry and never carries, the pass from the chain to a sent
//! report against a real local receiver, off meaning nothing kept or sent, and the receiving
//! hub refusing anything outside the schema. The store tests run on the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use serde_json::json;

use super::model::{Made, Making, this_host};
use crate::ops::audit::AuditEntry;

mod install_id;
mod installs;
mod pass;
mod receive;
mod report;

/// What a person or their AI typed, read or named: none of it may reach a report.
pub(super) const SENTINELS: [&str; 5] = [
    "/home/sam/secret.txt",
    "rm -rf",
    "sam@example.com",
    "laptop-of-sam",
    "300000000000000001",
];

/// The origin a test's reports come from: an install id, an edition, a build and its channel.
pub(super) static ORIGIN: std::sync::LazyLock<devagotchi_contracts::Origin> =
    std::sync::LazyLock::new(|| devagotchi_contracts::Origin {
        hub: Some("0123456789abcdef0123456789abcdef".into()),
        edition: Some(devagotchi_contracts::Edition::SelfHosted),
        build: "main-9e38f47".into(),
        channel: "main".into(),
    });

/// A report of `day` made at `now` by a hub that first started at `started`.
pub(super) fn making(day: &str, started: u64, now: u64) -> Making<'_> {
    Making {
        id: "ab".repeat(16),
        day,
        now,
        origin: &ORIGIN,
        host: this_host(started, now),
    }
}

pub(super) fn tools() -> BTreeSet<String> {
    ["read_file", "run"].map(String::from).into()
}

pub(super) fn made() -> Made {
    let count = |kind: &str, key: &str, count: u64| (kind.to_string(), key.to_string(), count);
    Made {
        counts: vec![
            count("call", "read_file ok", 12),
            count("call", "read_file /home/sam/secret.txt", 1),
            count("call", "rm -rf /", 2),
            count("call", "laptop-of-sam ok", 1),
            count("call", "link.connect ok", 3),
            count("account", "300000000000000001", 5),
            count("account", "sam@example.com", 1),
            count("client", "claude", 7),
            count("client", "sam@example.com", 1),
            count("plugin", "0.1.0", 3),
            count("plugin", "rm -rf", 1),
        ],
        machines: [
            ("linux-x86_64".to_string(), 2),
            ("laptop-of-sam".to_string(), 1),
        ]
        .into(),
        boards: 2,
    }
}

/// A receiver on this machine that keeps what it is sent, answering `status`.
pub(super) async fn receiver(status: u16) -> (String, Arc<Mutex<Vec<String>>>, Arc<Mutex<u16>>) {
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let answer = Arc::new(Mutex::new(status));
    let (kept, said) = (bodies.clone(), answer.clone());
    let app = axum::Router::new().route(
        "/api/v1/telemetry/reports",
        axum::routing::post(move |body: String| {
            let (kept, said) = (kept.clone(), said.clone());
            async move {
                kept.lock().unwrap().push(body);
                axum::http::StatusCode::from_u16(*said.lock().unwrap()).unwrap()
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!(
        "http://{}/api/v1/telemetry/reports",
        listener.local_addr().unwrap()
    );
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, bodies, answer)
}

pub(super) fn config(endpoint: &str) -> crate::engine::config::HubConfig {
    crate::engine::config::HubConfig::parse(
        &json!({
            "listen": "127.0.0.1:1",
            "public_url": "http://127.0.0.1:1",
            "auth": { "mode": "hub" },
            "brokers": [],
            "grants": [],
            "telemetry": { "endpoint": endpoint }
        })
        .to_string(),
    )
    .unwrap()
}

/// A hub whose deploy names no report address: it sends where its site says.
pub(super) fn config_without_endpoint() -> crate::engine::config::HubConfig {
    crate::engine::config::HubConfig::parse(
        &json!({
            "listen": "127.0.0.1:1",
            "public_url": "http://127.0.0.1:1",
            "auth": { "mode": "hub" },
            "brokers": [],
            "grants": []
        })
        .to_string(),
    )
    .unwrap()
}

pub(super) async fn line(
    audit: &crate::ops::audit::Audit,
    subject: &str,
    tool: &str,
    outcome: &str,
) {
    audit
        .record(&AuditEntry {
            subject,
            via: "hub",
            tool,
            broker: "laptop-of-sam",
            operation_id: "",
            outcome,
        })
        .await
        .unwrap();
}
