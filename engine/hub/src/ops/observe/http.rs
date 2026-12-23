//! Every HTTP request, measured once at the edge of the router ([`requests`], the outermost
//! layer): its id, its span, its route template ([`route`], inside the router, where the route
//! is known), the id in the response, and `http.server.request.duration`.
//!
//! The id is a trusted caller's (a proxy `tenancy.trusted_proxies` names, or this machine's own
//! loopback): its `x-request-id`, else its W3C `traceparent`'s trace, which the request's span
//! then continues. Anyone else's are ignored. Without one, the id is the new trace's own id when
//! traces are exported, so a log line's `request_id` finds its trace, else a fresh one. Inside the
//! request it is the call every log line and every machine hop carries
//! (`devagotchi_diagnostics::trace`). A span holds the route template, never the path: a path may
//! carry a link's secret (`/go/<token>`, `/join/<code>`).

use std::net::SocketAddr;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use axum::extract::{ConnectInfo, MatchedPath, Request, State};
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;
use devagotchi_contracts::{TraceContext, valid_request_id};
use opentelemetry::trace::{TraceContextExt, TraceId};
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::AppState;

/// The header that carries a request's id, both ways.
pub const REQUEST_ID: &str = "x-request-id";

/// A request's id, for whatever serves it (the MCP dispatcher carries it into its call).
#[derive(Debug, Clone)]
pub struct RequestId(pub String);

/// A request's span, for work that runs on another task (an MCP session's) to sit under it.
#[derive(Debug, Clone)]
pub struct RequestSpan(pub tracing::Span);

/// The route template the router matched, filled in by [`route`] for [`requests`].
#[derive(Debug, Clone, Default)]
struct Route(Arc<OnceLock<String>>);

/// Whether `request` came from a caller whose ids are believed.
fn trusted(state: &AppState, request: &Request) -> bool {
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .is_some_and(|ConnectInfo(peer)| {
            peer.ip().is_loopback() || state.hub.config.tenancy.trusts(peer.ip())
        })
}

/// The outermost layer: the request's id and span, its time, its status.
pub(crate) async fn requests(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let started = Instant::now();
    let method = request.method().as_str().to_string();
    let span = tracing::info_span!(
        target: "hub",
        "http.request",
        otel.name = %method,
        otel.kind = "server",
        otel.status_code = tracing::field::Empty,
        http.request.method = %method,
        http.route = tracing::field::Empty,
        http.response.status_code = tracing::field::Empty,
        request_id = tracing::field::Empty,
    );
    let mut given = None;
    if trusted(&state, &request) {
        let headers = request.headers();
        given = headers
            .get(REQUEST_ID)
            .and_then(|value| value.to_str().ok())
            .filter(|id| valid_request_id(id))
            .map(str::to_string);
        let parent = opentelemetry::global::get_text_map_propagator(|propagator| {
            propagator.extract(&opentelemetry_http::HeaderExtractor(headers))
        });
        if parent.span().span_context().is_valid() {
            let _ = span.set_parent(parent);
        }
    }
    let trace = span.context().span().span_context().trace_id();
    let id = given
        .or_else(|| (trace != TraceId::INVALID).then(|| format!("{trace:032x}")))
        .unwrap_or_else(devagotchi_diagnostics::trace::new_request_id);
    span.record("request_id", id.as_str());
    let route = Route::default();
    let extensions = request.extensions_mut();
    extensions.insert(RequestId(id.clone()));
    extensions.insert(RequestSpan(span.clone()));
    extensions.insert(route.clone());
    let call = devagotchi_diagnostics::trace::Call::of(TraceContext {
        request_id: id.clone(),
        debug: false,
    });
    let mut response = devagotchi_diagnostics::trace::scope(call, next.run(request))
        .instrument(span.clone())
        .await;
    let status = response.status().as_u16();
    let matched = route.0.get().map(String::as_str);
    if let Some(matched) = matched {
        span.record("http.route", matched);
        // The span started before the route was known: its name is changed on the span itself.
        span.context()
            .span()
            .update_name(format!("{method} {matched}"));
    }
    span.record("http.response.status_code", status);
    if status >= 500 {
        span.record("otel.status_code", "ERROR");
    }
    if let Ok(value) = HeaderValue::from_str(&id) {
        response.headers_mut().insert(REQUEST_ID, value);
    }
    super::service::http_server(started.elapsed().as_secs_f64(), matched, &method, status);
    response
}

/// Inside the router, on every route: the template it matched, for [`requests`].
pub(crate) async fn route(matched: Option<MatchedPath>, request: Request, next: Next) -> Response {
    if let (Some(matched), Some(route)) = (matched, request.extensions().get::<Route>()) {
        let _ = route.0.set(matched.as_str().to_string());
    }
    next.run(request).await
}
