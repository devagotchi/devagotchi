//! Every HTTP request, measured once at the edge of the router ([`requests`], the outermost
//! layer): its id, its span, its route template ([`route`], inside the router, where the route
//! is known), the id in the response, `http.server.request.duration`, its trace's draft
//! (`observe::traces`), and, refused or failed, its error (`observe::errors`). And the typed API of
//! Cloud Admin › Service ([`ENDPOINTS`], [`routes`]) with the gate its endpoints share ([`staff`])
//! and whose requests a reader may open ([`may_open`]).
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

use axum::Router;
use axum::extract::{ConnectInfo, MatchedPath, Request, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::middleware::Next;
use axum::response::Response;
use axum::routing::{get, post};
use devagotchi_contracts::{Endpoint, TraceContext, valid_request_id};
use opentelemetry::trace::{TraceContextExt, TraceId};
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::model::Permission;

/// The header that carries a request's id, both ways.
pub const REQUEST_ID: &str = "x-request-id";
/// The most of a refusal's body read for its code.
const MOST_REFUSAL: usize = 16 * 1024;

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

/// The outermost layer: the request's id and span, its time, its status, its error.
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
        error.code = tracing::field::Empty,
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
    super::traces::service::with_draft(&span, |draft| draft.request_id = Some(id.clone()));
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
    let streams = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|kind| kind.starts_with("text/event-stream"));
    if status >= 400 && !(matched.is_none() && status == 404) {
        let (refusal, named) = code_of(response).await;
        response = refusal;
        let code = super::errors::model::code_of(named.as_deref(), status);
        span.record("error.code", code.as_str());
        let who = super::traces::service::with_draft(&span, |draft| {
            draft.code = Some(code.clone());
            (draft.account.clone(), draft.tenant.clone())
        });
        let (account, tenant) = who.unwrap_or_default();
        let place = matched.unwrap_or("none").to_string();
        super::errors::service::record(super::errors::model::ErrorRecord {
            at_ms: crate::engine::system::now_secs() * 1000,
            request_id: id.clone(),
            surface: "http",
            domain: super::errors::model::domain_of(&place),
            place,
            code,
            status,
            account,
            tenant,
        });
    }
    if streams {
        super::traces::service::with_draft(&span, |draft| draft.streams = true);
    }
    if let Ok(value) = HeaderValue::from_str(&id) {
        response.headers_mut().insert(REQUEST_ID, value);
    }
    super::service::http_server(started.elapsed().as_secs_f64(), matched, &method, status);
    response
}

/// A refused answer and the code its JSON names (`{"error": {"code": …}}`, or OAuth's
/// `{"error": "…"}`), read whole when it is JSON and small; the answer is given back unchanged.
async fn code_of(response: Response) -> (Response, Option<String>) {
    let json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|kind| kind.starts_with("application/json"));
    if !json {
        return (response, None);
    }
    let (parts, body) = response.into_parts();
    match axum::body::to_bytes(body, MOST_REFUSAL).await {
        Ok(bytes) => {
            let named = serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .and_then(|value| {
                    value["error"]["code"]
                        .as_str()
                        .or_else(|| value["error"].as_str())
                        .map(str::to_string)
                });
            (
                Response::from_parts(parts, axum::body::Body::from(bytes)),
                named,
            )
        }
        Err(_) => (Response::from_parts(parts, axum::body::Body::empty()), None),
    }
}

/// Inside the router, on every route: the template it matched, for [`requests`].
pub(crate) async fn route(matched: Option<MatchedPath>, request: Request, next: Next) -> Response {
    if let (Some(matched), Some(route)) = (matched, request.extensions().get::<Route>()) {
        let _ = route.0.set(matched.as_str().to_string());
    }
    next.run(request).await
}

/// Cloud Admin › Service's endpoints, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[
    super::measure::http::OBSERVE_HEALTH_GET,
    super::errors::http::OBSERVE_ERRORS_GET,
    super::traces::http::OBSERVE_REQUEST_GET,
    super::levels::http::OBSERVE_LEVELS_GET,
    super::levels::http::OBSERVE_ADVANCED_SET,
    super::levels::http::OBSERVE_DEBUG_SET,
];

pub(crate) fn routes() -> Router<AppState> {
    use super::{errors, levels, measure, traces};
    Router::new()
        .route(
            measure::http::OBSERVE_HEALTH_GET.path,
            get(measure::http::observe_health_get),
        )
        .route(
            errors::http::OBSERVE_ERRORS_GET.path,
            get(errors::http::observe_errors_get),
        )
        .route(
            traces::http::OBSERVE_REQUEST_GET.path,
            get(traces::http::observe_request_get),
        )
        .route(
            levels::http::OBSERVE_LEVELS_GET.path,
            get(levels::http::observe_levels_get),
        )
        .route(
            levels::http::OBSERVE_ADVANCED_SET.path,
            post(levels::http::observe_advanced_set),
        )
        .route(
            levels::http::OBSERVE_DEBUG_SET.path,
            post(levels::http::observe_debug_set),
        )
}

/// The staff member behind a Service endpoint who may do `permission`, past the one gate
/// (`crate::identity::authz::http::allowed`) and then `endpoint`'s flag (the Service pages' release flag).
pub(crate) async fn staff(
    state: &AppState,
    headers: &HeaderMap,
    endpoint: &Endpoint,
    permission: Permission,
) -> Result<Subject, Response> {
    let me = crate::identity::authz::http::allowed(state, headers, permission).await?;
    if let Some(refusal) = crate::ops::flags::http::gate(state, endpoint, Some(&me)) {
        return Err(refusal);
    }
    Ok(me)
}

/// Whether `me` may open the requests of `account` (none: nobody was signed in): their own, the
/// owner anyone's, and staff with `support:access` a customer's while that customer is at level 2
/// (a window the customer opened for themselves, or one staff opened for them, on the chain).
pub(crate) fn may_open(state: &AppState, me: &Subject, account: Option<&str>) -> bool {
    match account {
        None => true,
        Some(account) if account == me.id => true,
        Some(account) => {
            state.hub.config.is_owner(&me.id)
                || (crate::identity::authz::http::can(state, &me.id, Permission::SupportAccess)
                    && state.hub.audit.diagnostics.levels.advanced(account))
        }
    }
}
