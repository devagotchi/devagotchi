//! The DNS domain's typed endpoints (`.ai/engine/patterns/api.md`), for Cloud Admin › Settings › DNS:
//! read with `service:read`, set with `service:manage`, from this hub's own pages.
//!
//! - [`DNS_GET`]: each of the service's hosts, the records it should have, what the DNS provider
//!   in use holds and the plan that sets it right.
//! - [`DNS_FIX`]: set them, for one host, some or all; a replacement only at a host it names.
//! - `dns_domain_get` (`super::domain::http`): the service's domain understood: who answers its
//!   DNS, where it is registered, and what to do next.
//!   Asked with `Accept: text/event-stream`, it answers as server-sent events while the fix runs
//!   (the steps a person watches; SSE as the board's stream already serves it,
//!   `agenticff::http::stream`): a `step` event
//!   with each `DnsStep` as it is taken, then one `done` with the `DnsFixed` answer or one
//!   `refused` with the refusal (`{error: {code, message, next}, status}`). The fix is the same
//!   call either way: one input, one permission, one origin check, one audit line per change.
//!
//! Who asks comes from the browser's session (G8): the hub's owner, or a staff member whose roles
//! include the permission (`crate::identity::authz`, the Cloud Admin helpers in `tenancy::console::http`).
//! Anyone else gets the empty `not_found`. A change also carries this hub's origin, and each
//! record it changes is on the home tenant's audit chain (`super::service`).

use std::convert::Infallible;
use std::time::Duration;

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{
        IntoResponse, Response, Sse,
        sse::{Event, KeepAlive},
    },
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;
use tokio::sync::{mpsc, oneshot};

use super::act::Steps;
use super::model::{DNS_PATH, DnsFix, DnsFixed, DnsStep};
use super::service::{self, Refused};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::http::{can, from_here, on_staff};
use crate::identity::authz::model::Permission;
use crate::ops::providers::model::PROVIDERS_PATH;
use crate::ui::web::routes::Who;

/// The operator sets the service's records; no AI does.
const OPERATOR: Ai =
    Ai::PersonOnly("the operator sets the service's DNS records from Cloud Admin or on the server");

/// `dns_get`: what the DNS screen shows.
pub const DNS_GET: Endpoint = Endpoint {
    name: "dns_get",
    method: HttpMethod::Get,
    path: "/api/v1/dns",
    input: None,
    output: "DnsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
    gate: None,
};

/// `dns_fix`: set the service's records at the DNS provider in use.
pub const DNS_FIX: Endpoint = Endpoint {
    name: "dns_fix",
    method: HttpMethod::Post,
    path: "/api/v1/dns/fix",
    input: Some("DnsFix"),
    output: "DnsFixed",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "unknown_host",
        "dns_no_names",
        "dns_no_address",
        "dns_no_provider",
        "dns_not_supported",
        "dns_no_zone",
        "dns_refused",
        "dns_failed",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
    gate: None,
};

/// Every DNS endpoint, for the API's list and its generated client: the service's records, and
/// its domain understood (`super::domain::http`).
pub const ENDPOINTS: &[Endpoint] = &[DNS_GET, DNS_FIX, super::domain::http::DNS_DOMAIN_GET];

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(DNS_GET.path, get(dns_get))
        .route(DNS_FIX.path, post(dns_fix))
        .route(
            super::domain::http::DNS_DOMAIN_GET.path,
            get(super::domain::http::dns_domain_get),
        )
}

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

/// A refusal that leads back to the DNS screen.
fn refused(status: StatusCode, code: &str, message: &str) -> Response {
    refuse(status, code, message, DNS_PATH)
}

fn answer_with(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// The empty answer anyone who does not run the hub gets, as for Cloud Admin's other pages.
fn not_found() -> Response {
    refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.", "/")
}

/// The person behind a request to the DNS screen, and whether they may set the records: the
/// hub's owner, or staff whose roles include `service:read`, and for a change `service:manage`.
/// A change must carry this hub's origin; a read must come from its pages.
pub(crate) async fn person(
    state: &AppState,
    headers: &HeaderMap,
    change: bool,
) -> Result<(Subject, bool), Response> {
    let here = if change {
        crate::ui::web::from_this_hub(headers, &state.hub.config)
    } else {
        from_here(state, headers)
    };
    if !here {
        return Err(refused(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Open Cloud Admin › Settings › DNS on this hub itself; nothing was changed.",
        ));
    }
    if state.passkeys.is_none() || state.hub.providers.is_none() {
        return Err(not_found());
    }
    let subject = match crate::commercial::tenancy::web::roles::runner(state, headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut => {
            return Err(refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in as someone who runs this hub to see its DNS.",
                &format!("/auth/login?return_to={}", crate::ui::web::encode(DNS_PATH)),
            ));
        }
        Who::Unavailable => {
            return Err(refused(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not check your sign-in just now. Nothing was changed; try again in a minute.",
            ));
        }
        Who::NotSetUp => return Err(not_found()),
    };
    // Anyone who holds no permission finds nothing here (a one-owner hub has no staff: its owner
    // holds them all).
    if !state.hub.config.is_owner(&subject.id) && !on_staff(state, &subject.id) {
        return Err(not_found());
    }
    let may = |permission| can(state, &subject.id, permission);
    let needs = if change {
        Permission::ServiceManage
    } else {
        Permission::ServiceRead
    };
    if !may(needs) {
        return Err(refused(
            StatusCode::FORBIDDEN,
            "not_permitted",
            &format!(
                "Your role does not include {}, so nothing was changed. Ask the hub's operator for a role that does.",
                needs.as_str()
            ),
        ));
    }
    let can_change = may(Permission::ServiceManage);
    Ok((subject, can_change))
}

/// What a refusal answers: its status, its code, its words, and where it leads (the Providers
/// screen when the provider is what to change).
fn refusal_of(why: &Refused) -> (StatusCode, &'static str, String, &'static str) {
    if let Refused::Store(error) = why {
        tracing::error!(target: "hub", "dns: {}", error.message);
    }
    let code = why.code();
    let (status, next) = match code {
        "unknown_host" => (StatusCode::BAD_REQUEST, DNS_PATH),
        "dns_no_provider" | "dns_no_zone" => (StatusCode::CONFLICT, PROVIDERS_PATH),
        "dns_no_names" | "dns_no_address" | "dns_not_supported" => (StatusCode::CONFLICT, DNS_PATH),
        "dns_refused" => (StatusCode::BAD_GATEWAY, PROVIDERS_PATH),
        "dns_failed" => (StatusCode::BAD_GATEWAY, DNS_PATH),
        _ => (StatusCode::SERVICE_UNAVAILABLE, DNS_PATH),
    };
    (status, code, why.message(), next)
}

fn refusal(why: Refused) -> Response {
    let (status, code, message, next) = refusal_of(&why);
    refuse(status, code, &message, next)
}

/// Whether the page asked to watch the fix as it runs.
fn watching(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| accept.contains("text/event-stream"))
}

/// One server-sent event: `name`, with `data` as JSON.
fn event(name: &str, data: &impl serde::Serialize) -> Event {
    Event::default()
        .event(name)
        .json_data(data)
        .unwrap_or_else(|_| Event::default().event(name).data("{}"))
}

/// The fix's last event: its answer, or its refusal with the status it would have answered.
fn last(result: Option<Result<DnsFixed, Refused>>) -> Event {
    match result {
        Some(Ok(fixed)) => event("done", &fixed),
        Some(Err(why)) => {
            let (status, code, message, next) = refusal_of(&why);
            event(
                "refused",
                &json!({ "error": { "code": code, "message": message, "next": next },
                    "status": status.as_u16() }),
            )
        }
        None => event(
            "refused",
            &json!({ "error": { "code": "issuer_unavailable",
                "message": "The fix stopped before it could answer. Read the records again to see what changed.",
                "next": DNS_PATH }, "status": 503 }),
        ),
    }
}

/// What the stream still has to say: the steps while the fix runs, then its last event.
struct Watch {
    steps: Option<mpsc::UnboundedReceiver<DnsStep>>,
    done: Option<oneshot::Receiver<Result<DnsFixed, Refused>>>,
}

impl Watch {
    async fn next(mut self) -> Option<(Result<Event, Infallible>, Self)> {
        if let Some(steps) = self.steps.as_mut() {
            if let Some(step) = steps.recv().await {
                return Some((Ok(event("step", &step)), self));
            }
            // Every sender is gone: the fix has finished.
            self.steps = None;
        }
        let done = self.done.take()?;
        Some((Ok(last(done.await.ok())), self))
    }
}

/// [`DNS_FIX`] watched: the fix runs on its own task (a page that leaves does not stop it half
/// way), and its steps stream to the page as they are taken.
fn watched(state: AppState, by: String, untried: bool, input: DnsFix) -> Response {
    let (steps_to, steps) = mpsc::unbounded_channel();
    let (done_to, done) = oneshot::channel();
    tokio::spawn(async move {
        let result = match (state.hub.providers.clone(), state.passkeys.clone()) {
            (Some(providers), Some(hub)) => {
                let steps = Steps::watched(steps_to);
                let reach = service::Reach {
                    providers: &providers,
                    untried,
                };
                service::fix(
                    &state.hub.dns,
                    &state.hub.config,
                    reach,
                    hub.accounts(),
                    &by,
                    &input,
                    &steps,
                )
                .await
            }
            _ => Err(Refused::Unread(
                super::model::DnsReading::NoProvider,
                "DNS is not managed on this hub.".into(),
            )),
        };
        let _ = done_to.send(result);
    });
    let watch = Watch {
        steps: Some(steps),
        done: Some(done),
    };
    (
        [(header::CACHE_CONTROL, "no-store")],
        Sse::new(futures_util::stream::unfold(watch, Watch::next))
            .keep_alive(KeepAlive::new().interval(Duration::from_secs(15))),
    )
        .into_response()
}

/// Whether the DNS adapters not yet run against their vendor open for `me`
/// (`dns.untried_adapters`).
pub(crate) fn untried(state: &AppState, me: &crate::identity::Subject) -> bool {
    crate::ops::flags::http::on(state, super::model::UNTRIED_ADAPTERS.key, Some(me))
}

/// [`DNS_GET`].
async fn dns_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (me, can_change) = match person(&state, &headers, false).await {
        Ok(person) => person,
        Err(refusal) => return refusal,
    };
    let Some(providers) = state.hub.providers.clone() else {
        return not_found();
    };
    let reach = service::Reach {
        providers: &providers,
        untried: untried(&state, &me),
    };
    match service::answer(&state.hub.dns, &state.hub.config, reach, can_change).await {
        Ok(answer) => answer_with(answer),
        Err(why) => refusal(why),
    }
}

/// [`DNS_FIX`].
async fn dns_fix(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<DnsFix>, JsonRejection>,
) -> Response {
    let (me, _) = match person(&state, &headers, true).await {
        Ok(person) => person,
        Err(refusal) => return refusal,
    };
    let input = match body {
        Ok(Json(input)) => input,
        Err(rejection) => {
            return refused(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &format!(
                    r#"Send the hosts to set and those whose records may be replaced, as JSON ({{"hosts": [], "replace": []}}); nothing was changed. ({})"#,
                    rejection.body_text()
                ),
            );
        }
    };
    let (Some(providers), Some(hub)) = (state.hub.providers.clone(), state.passkeys.clone()) else {
        return not_found();
    };
    let untried = untried(&state, &me);
    if watching(&headers) {
        return watched(state, me.id, untried, input);
    }
    let reach = service::Reach {
        providers: &providers,
        untried,
    };
    match service::fix(
        &state.hub.dns,
        &state.hub.config,
        reach,
        hub.accounts(),
        &me.id,
        &input,
        &Steps::kept(),
    )
    .await
    {
        Ok(fixed) => answer_with(fixed),
        Err(why) => refusal(why),
    }
}
