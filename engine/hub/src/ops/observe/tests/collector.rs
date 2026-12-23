//! A stand-in for an OpenTelemetry Collector's OTLP/HTTP receiver: it takes what the hub sends to
//! `/v1/traces`, `/v1/metrics` and `/v1/logs` in protobuf, as a collector does, and keeps it for a
//! test to read, with the headers each export came with.

use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::post,
};
use opentelemetry_proto::tonic::collector::{
    logs::v1::{ExportLogsServiceRequest, ExportLogsServiceResponse},
    metrics::v1::{ExportMetricsServiceRequest, ExportMetricsServiceResponse},
    trace::v1::{ExportTraceServiceRequest, ExportTraceServiceResponse},
};
use opentelemetry_proto::tonic::common::v1::{AnyValue, KeyValue, any_value};
use prost::Message;

/// One span as the collector received it.
#[derive(Debug, Clone)]
pub struct Span {
    pub name: String,
    pub trace_id: String,
    pub span_id: String,
    pub parent_span_id: String,
    pub attributes: Vec<(String, String)>,
}

impl Span {
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// One log record: its body and the trace it was in.
#[derive(Debug, Clone)]
pub struct Log {
    pub body: String,
    pub trace_id: String,
}

/// A data point's attributes, as name and value.
pub type Point = Vec<(String, String)>;

#[derive(Debug, Default)]
pub struct Received {
    pub spans: Vec<Span>,
    /// The metrics' names, and each data point's attributes.
    pub metrics: Vec<(String, Vec<Point>)>,
    pub logs: Vec<Log>,
    /// Each export's headers, as `name: value`.
    pub headers: Vec<String>,
}

pub type Shared = Arc<Mutex<Received>>;

fn text(value: &Option<AnyValue>) -> String {
    match value.as_ref().and_then(|value| value.value.as_ref()) {
        Some(any_value::Value::StringValue(text)) => text.clone(),
        Some(any_value::Value::IntValue(number)) => number.to_string(),
        Some(any_value::Value::BoolValue(flag)) => flag.to_string(),
        Some(any_value::Value::DoubleValue(number)) => number.to_string(),
        _ => String::new(),
    }
}

fn pairs(attributes: &[KeyValue]) -> Vec<(String, String)> {
    attributes
        .iter()
        .map(|kv| (kv.key.clone(), text(&kv.value)))
        .collect()
}

fn kept(received: &Shared, headers: &HeaderMap) {
    let mut received = received.lock().unwrap();
    for (name, value) in headers {
        received
            .headers
            .push(format!("{name}: {}", value.to_str().unwrap_or("")));
    }
}

async fn traces(
    State(received): State<Shared>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    let Ok(request) = ExportTraceServiceRequest::decode(body) else {
        return (StatusCode::BAD_REQUEST, Vec::new());
    };
    kept(&received, &headers);
    let mut received = received.lock().unwrap();
    for scope in request.resource_spans.iter().flat_map(|r| &r.scope_spans) {
        for span in &scope.spans {
            received.spans.push(Span {
                name: span.name.clone(),
                trace_id: hex::encode(&span.trace_id),
                span_id: hex::encode(&span.span_id),
                parent_span_id: hex::encode(&span.parent_span_id),
                attributes: pairs(&span.attributes),
            });
        }
    }
    (
        StatusCode::OK,
        ExportTraceServiceResponse::default().encode_to_vec(),
    )
}

async fn metrics(
    State(received): State<Shared>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    use opentelemetry_proto::tonic::metrics::v1::metric::Data;
    let Ok(request) = ExportMetricsServiceRequest::decode(body) else {
        return (StatusCode::BAD_REQUEST, Vec::new());
    };
    kept(&received, &headers);
    let mut received = received.lock().unwrap();
    for scope in request
        .resource_metrics
        .iter()
        .flat_map(|r| &r.scope_metrics)
    {
        for metric in &scope.metrics {
            let points = match &metric.data {
                Some(Data::Histogram(histogram)) => histogram
                    .data_points
                    .iter()
                    .map(|point| pairs(&point.attributes))
                    .collect(),
                Some(Data::Sum(sum)) => sum
                    .data_points
                    .iter()
                    .map(|point| pairs(&point.attributes))
                    .collect(),
                Some(Data::Gauge(gauge)) => gauge
                    .data_points
                    .iter()
                    .map(|point| pairs(&point.attributes))
                    .collect(),
                _ => Vec::new(),
            };
            received.metrics.push((metric.name.clone(), points));
        }
    }
    (
        StatusCode::OK,
        ExportMetricsServiceResponse::default().encode_to_vec(),
    )
}

async fn logs(
    State(received): State<Shared>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    let Ok(request) = ExportLogsServiceRequest::decode(body) else {
        return (StatusCode::BAD_REQUEST, Vec::new());
    };
    kept(&received, &headers);
    let mut received = received.lock().unwrap();
    for scope in request.resource_logs.iter().flat_map(|r| &r.scope_logs) {
        for record in &scope.log_records {
            received.logs.push(Log {
                body: text(&record.body),
                trace_id: hex::encode(&record.trace_id),
            });
        }
    }
    (
        StatusCode::OK,
        ExportLogsServiceResponse::default().encode_to_vec(),
    )
}

/// The collector, listening on a free loopback port: its base address and what it received.
pub async fn start() -> (String, Shared) {
    let received = Shared::default();
    let app = Router::new()
        .route("/v1/traces", post(traces))
        .route("/v1/metrics", post(metrics))
        .route("/v1/logs", post(logs))
        .with_state(received.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, received)
}
