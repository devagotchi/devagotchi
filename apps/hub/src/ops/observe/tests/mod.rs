//! The observe tests: a request's trace, metrics and logs as a collector receives them (a stand-in
//! of one, `collector`), the export a connected provider names, the labels' bounds, a request's
//! trace as the hub keeps it (`traces`), and Cloud Admin › Service's gates (`service_pages`).

mod collector;
mod envelope;
mod service_pages;
mod traces;

use std::collections::BTreeMap;

use serde_json::json;

use super::export::service as export;
use super::model::{self, Export};
use super::service;
use crate::engine::config::HubConfig;

fn config() -> HubConfig {
    HubConfig::parse(
        &json!({
            "listen": "127.0.0.1:1", "public_url": "http://127.0.0.1:9",
            "auth": {"mode": "dev", "tokens_file": std::env::temp_dir().join("tokens.json")},
            "brokers": [], "grants": []
        })
        .to_string(),
    )
    .unwrap()
}

/// A request's trace reaches the collector: the HTTP span with its route template, continuing a
/// trusted caller's `traceparent`, whose trace id is the request's id; the MCP call's span under
/// its request's; the RED and tool metrics with bounded labels; the call's log line in its trace;
/// and every export with the headers the export names.
#[tokio::test]
async fn a_request_s_trace_spans_metrics_and_logs_reach_a_collector() {
    let dir = tempfile::tempdir().unwrap();
    let (base, received) = collector::start().await;
    let export = Export {
        endpoint: base,
        headers: vec![("x-collector-key".into(), "k-123".into())],
        sample: 1.0,
        from: "test".into(),
    };
    let providers = export::providers(
        &export,
        opentelemetry_sdk::metrics::SdkMeterProvider::builder(),
    )
    .unwrap();
    opentelemetry::global::set_text_map_propagator(
        opentelemetry_sdk::propagation::TraceContextPropagator::new(),
    );
    // Level 1 on: the flag's answer, as the levels hand it to the export.
    export::set_on(true);
    let subscriber = service::registry_with(export::layers(&config(), &providers));
    let _default = tracing::subscriber::set_default(subscriber);
    // With a single scoped subscriber in the process, tracing asks only the thread a callsite is
    // first reached on whether it is wanted, and another test's thread (with none) says no for
    // good. A second one, kept alive, makes it ask every subscriber.
    let _second = tracing::Dispatch::new(tracing_subscriber::registry());
    tracing::callsite::rebuild_interest_cache();
    service::install(&opentelemetry::metrics::MeterProvider::meter(
        &providers.1,
        service::SCOPE,
    ));
    let Some(url) = crate::agenticff::tests::serving::hub(dir.path()).await else {
        return;
    };

    // A trusted caller (this machine's loopback) names the trace; the hub continues it.
    let trace = "4bf92f3577b34da6a3ce929d0e0e4736";
    let answer = reqwest::Client::new()
        .get(format!("{url}/healthz"))
        .header("traceparent", format!("00-{trace}-00f067aa0ba902b7-01"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        answer.headers()["x-request-id"],
        trace,
        "the request's id is its trace's"
    );
    let result =
        crate::agenticff::tests::serving::tool(&url, "tok-member", "whoami", json!({})).await;
    assert!(result.is_object(), "{result}");

    let flushed = tokio::task::spawn_blocking(move || {
        providers.0.force_flush().unwrap();
        providers.1.force_flush().unwrap();
        providers.2.force_flush().unwrap();
        providers
    })
    .await
    .unwrap();
    let received = received.lock().unwrap();
    let spans = &received.spans;
    let health = spans
        .iter()
        .find(|span| span.attribute("http.route") == Some("/healthz"))
        .unwrap_or_else(|| panic!("no /healthz span: {spans:#?}"));
    assert_eq!(health.trace_id, trace);
    assert_eq!(
        health.parent_span_id, "00f067aa0ba902b7",
        "it continues the caller's span"
    );
    assert_eq!(health.name, "GET /healthz");
    assert_eq!(health.attribute("http.response.status_code"), Some("200"));
    assert_eq!(health.attribute("request_id"), Some(trace));
    let tool = spans
        .iter()
        .find(|span| span.name == "tools/call whoami")
        .unwrap_or_else(|| panic!("no MCP span: {spans:#?}"));
    let request = spans
        .iter()
        .find(|span| span.span_id == tool.parent_span_id)
        .unwrap_or_else(|| panic!("the MCP span has no request above it: {spans:#?}"));
    assert_eq!(request.trace_id, tool.trace_id);
    assert_eq!(request.attribute("http.request.method"), Some("POST"));
    let outcome = if result["isError"] == true {
        "error"
    } else {
        "ok"
    };
    assert_eq!(
        tool.attribute("outcome"),
        Some(outcome),
        "as the call answered: {result}"
    );
    for span in spans {
        let path = span.attribute("url.path");
        assert!(path.is_none(), "a span never holds a raw path: {span:?}");
    }

    let metric = |name: &str| {
        received
            .metrics
            .iter()
            .filter(|(metric, _)| metric == name)
            .flat_map(|(_, points)| points.clone())
            .collect::<Vec<_>>()
    };
    let routes: Vec<String> = metric(model::HTTP_SERVER)
        .iter()
        .flat_map(|point| {
            point
                .iter()
                .filter(|(key, _)| key == "http.route")
                .map(|(_, v)| v.clone())
        })
        .collect();
    assert!(routes.contains(&"/healthz".to_string()), "{routes:?}");
    assert!(
        metric(model::HTTP_SERVER).iter().flatten().all(|(key, _)| [
            "http.route",
            "http.request.method",
            "http.response.status_code",
            "error.type"
        ]
        .contains(&key.as_str())),
        "only bounded labels on a metric"
    );
    let tools = metric(model::MCP_TOOL);
    assert!(
        tools
            .iter()
            .any(|point| point.contains(&("tool".into(), "whoami".into()))),
        "{tools:?}"
    );
    let logs = &received.logs;
    assert!(
        logs.iter()
            .any(|log| log.body == "call" && log.trace_id == tool.trace_id),
        "the call's line is in its trace: {logs:#?}"
    );
    assert!(
        received
            .headers
            .iter()
            .any(|header| header == "x-collector-key: k-123"),
        "{:?}",
        received.headers
    );
    drop(received);
    flushed.0.shutdown().unwrap();
}

#[test]
fn a_connected_provider_s_export_is_its_entry_filled_with_its_credentials() {
    let honeycomb =
        devagotchi_providers::find(devagotchi_providers::Kind::Telemetry, "honeycomb").unwrap();
    let credentials: BTreeMap<String, String> = [
        ("api_host".to_string(), "api.eu1.honeycomb.io".to_string()),
        ("ingest_key".to_string(), "hc-key".to_string()),
    ]
    .into();
    let export = Export::from_provider(honeycomb, &credentials, 0.1).unwrap();
    assert_eq!(export.endpoint, "https://api.eu1.honeycomb.io");
    assert_eq!(
        export.url("traces"),
        "https://api.eu1.honeycomb.io/v1/traces"
    );
    assert!(
        export
            .headers
            .contains(&("x-honeycomb-team".to_string(), "hc-key".to_string())),
        "{:?}",
        export.headers
    );
    assert!(
        !format!("{export:?}").contains("hc-key"),
        "a key is never printed"
    );
    let otlp = devagotchi_providers::find(devagotchi_providers::Kind::Telemetry, "otlp").unwrap();
    let collector: BTreeMap<String, String> =
        [("collector".to_string(), "otel.example.com:4318".to_string())].into();
    let export = Export::from_provider(otlp, &collector, 1.0).unwrap();
    assert_eq!(export.url("logs"), "https://otel.example.com:4318/v1/logs");
    assert!(export.headers.is_empty());
    let missing = Export::from_provider(honeycomb, &BTreeMap::new(), 0.1).unwrap_err();
    assert!(missing.contains("has no"), "{missing}");
    // Every telemetry entry of the catalog is one the hub can export to.
    for provider in devagotchi_providers::all()
        .iter()
        .filter(|provider| provider.kind == devagotchi_providers::Kind::Telemetry)
    {
        let values: BTreeMap<String, String> = provider
            .credentials
            .iter()
            .map(|credential| (credential.id.clone(), format!("{}.example", credential.id)))
            .collect();
        let export = Export::from_provider(provider, &values, 0.1);
        assert!(export.is_ok(), "{}: {export:?}", provider.id);
    }
}

#[test]
fn a_label_is_a_bounded_code_and_errors_are_everything_but_ok() {
    assert_eq!(model::code("not_granted"), "not_granted");
    assert_eq!(model::code("Not Granted!"), model::OTHER);
    assert_eq!(model::code(&"x".repeat(49)), model::OTHER);
    assert_eq!(model::domain("account.claim_code"), "account");
    assert_eq!(model::domain("read_file"), "mcp");
    assert_eq!(model::domain("Bad Prefix.x"), model::OTHER);
    assert!(model::is_error("key_denied") && !model::is_error("ok") && !model::is_error("running"));
}
