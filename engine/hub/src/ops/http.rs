//! Ops' typed endpoints (`.ai/patterns/api.md`), for the token devtools page (token economy
//! TOK6): each declared in [`ENDPOINTS`], served by its handler here and mounted from its
//! declaration.
//!
//! - [`OPS_TOKENS_GET`]: what the signed-in person's own calls cost over a window, by tool and
//!   by session, with the newest calls.
//! - [`OPS_TOOL_LISTS_GET`]: what each surface's tool list and instructions cost before any call.
//! - [`OPS_CALL_GET`]: one of the person's calls: its arguments and answer as kept, and its cost.
//! - Dev stats and the diagnostics export (`ops::diagnostics::http`), for `/ops/calls`.
//! - [`OPS_USAGE_GET`]: what every tenant used, for a hosted hub's operator only (increment
//!   362); anyone else gets `not_found`, as the operator's pages answer.
//!
//! Who is asking comes from the browser's session, never from the request (G8): a person sees
//! only their own calls, and another's call answers as one this hub does not keep.

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;

use super::audit::details::KEPT;
use super::diagnostics::http as diagnostics;
use super::model::{
    Surface, SurfaceCost, TOKENS_PATH, TokensQuery, ToolListsAnswer, USAGE_PATH, UsageAnswer,
    UsageQuery,
};
use super::service;
use crate::AppState;
use crate::identity::Subject;
use crate::web::{
    encode,
    routes::{Who, who},
};

/// What every ops endpoint answers with, each with its `next` ([`refuse`]).
pub(super) const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "invalid_request",
    "issuer_unavailable",
];

/// `ops_tokens_get`: the person's own calls over the window, summed by tool and by session.
pub const OPS_TOKENS_GET: Endpoint = Endpoint {
    name: "ops_tokens_get",
    method: HttpMethod::Get,
    path: "/api/v1/ops/tokens",
    input: Some("TokensQuery"),
    output: "TokensAnswer",
    refusals: REFUSALS,
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may read what the person's calls cost; no tool does yet",
    ),
};

/// `ops_tool_lists_get`: what each surface's tool list and instructions cost an AI.
pub const OPS_TOOL_LISTS_GET: Endpoint = Endpoint {
    name: "ops_tool_lists_get",
    method: HttpMethod::Get,
    path: "/api/v1/ops/tool-lists",
    input: None,
    output: "ToolListsAnswer",
    refusals: REFUSALS,
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may read what each tool list costs; no tool does yet",
    ),
};

/// `ops_call_get`: one of the person's calls, while this hub keeps it.
pub const OPS_CALL_GET: Endpoint = Endpoint {
    name: "ops_call_get",
    method: HttpMethod::Get,
    path: "/api/v1/ops/calls/{seq}",
    input: Some("CallQuery"),
    output: "CallDetail",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "invalid_request",
        "call_not_kept",
        "issuer_unavailable",
    ],
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may read one of the person's calls; no tool does yet",
    ),
};

/// `ops_usage_get`: what every tenant used over a range of days, by plan, basis and cohort,
/// by tenant and by tool. The hosted hub's operator only.
pub const OPS_USAGE_GET: Endpoint = Endpoint {
    name: "ops_usage_get",
    method: HttpMethod::Get,
    path: "/api/v1/ops/usage",
    input: Some("UsageQuery"),
    output: "UsageAnswer",
    refusals: REFUSALS,
    ai: Ai::Later(
        "comped-plans-and-usage.md C18: the operator's AI may read usage; no tool does yet",
    ),
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[
    OPS_TOKENS_GET,
    OPS_TOOL_LISTS_GET,
    OPS_CALL_GET,
    OPS_USAGE_GET,
    diagnostics::OPS_DEV_STATS_GET,
    diagnostics::OPS_DEV_STATS_SET,
    diagnostics::OPS_DIAGNOSTICS_EXPORT,
];

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
pub(super) fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

pub(super) fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// The person this browser is signed in to, asked from this hub's own pages only.
pub(super) async fn person(state: &AppState, headers: &HeaderMap) -> Result<Subject, Response> {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read what your calls cost.",
            TOKENS_PATH,
        ));
    }
    match who(state, headers).await {
        Who::Person(subject) => Ok(subject),
        Who::SignedOut => Err(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to see what your AI calls cost.",
            &format!("/auth/login?return_to={}", encode(TOKENS_PATH)),
        )),
        Who::NotSetUp => Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no browser sign-in, so it shows no one's calls.",
            "Ask your AI for get_usage_stats: it reports the same costs.",
        )),
        Who::Unavailable => Err(refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "issuer_unavailable",
            "The hub could not check your sign-in just now.",
            "Try again in a moment.",
        )),
    }
}

/// [`OPS_TOKENS_GET`].
pub async fn ops_tokens_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<TokensQuery>, QueryRejection>,
) -> Response {
    let subject = match person(&state, &headers).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let hours = query
        .map_err(|rejection| {
            devagotchi_contracts::BridgeError::new("invalid_request", rejection.body_text())
        })
        .and_then(|Query(query)| service::window(query.hours));
    let hours = match hours {
        Ok(hours) => hours,
        Err(error) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &error.message,
                TOKENS_PATH,
            );
        }
    };
    let calls = state.hub.audit.details_of(&subject.id);
    answer(service::tokens(
        &calls,
        hours,
        std::time::SystemTime::now(),
        KEPT,
    ))
}

/// [`OPS_TOOL_LISTS_GET`]. The local list is the same for everyone and every request.
pub async fn ops_tool_lists_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(refusal) = person(&state, &headers).await {
        return refusal;
    }
    static LOCAL: std::sync::OnceLock<devagotchi_contracts::ListCost> = std::sync::OnceLock::new();
    let local = *LOCAL.get_or_init(|| {
        devagotchi_mcp::cost::tool_list(
            &devagotchi_mcp::local_tools(),
            devagotchi_mcp::local_instructions(),
        )
    });
    answer(ToolListsAnswer {
        surfaces: vec![
            SurfaceCost::of(Surface::Hub, state.hub.full_list_cost()),
            SurfaceCost::of(Surface::Local, local),
        ],
    })
}

/// [`OPS_CALL_GET`]. Another person's call is answered as one not kept: whether it exists is
/// not this person's to learn.
pub async fn ops_call_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    seq: Result<Path<u64>, PathRejection>,
) -> Response {
    let subject = match person(&state, &headers).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Ok(Path(seq)) = seq else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "A call is named by its line on the audit chain, a whole number.",
            TOKENS_PATH,
        );
    };
    match state.hub.audit.detail(seq) {
        Some(detail) if detail.subject == subject.id => answer(service::call_detail(seq, detail)),
        _ => refuse(
            StatusCode::NOT_FOUND,
            "call_not_kept",
            &format!(
                "This hub keeps the detail of its newest {KEPT} calls, in memory: this one is older, was served by another instance, or is not yours."
            ),
            TOKENS_PATH,
        ),
    }
}

/// The most tenants the usage answer lists.
const USAGE_TENANTS: u32 = 1000;

/// What every tenant used in the `days` that end today: the operator page's and
/// [`OPS_USAGE_GET`]'s answer. A hub with no accounts store has no tenants to show.
pub(crate) async fn usage_of(
    state: &AppState,
    days: u32,
) -> devagotchi_contracts::BridgeResult<UsageAnswer> {
    use crate::tenancy::access::{self, ADMITTED, model::ended};
    let Some(hub) = &state.passkeys else {
        return Err(devagotchi_contracts::BridgeError::new(
            "not_found",
            "This hub has no accounts, so no tenants.",
        ));
    };
    let accounts = hub.accounts();
    let views = accounts.tenant_views(ADMITTED, USAGE_TENANTS).await?;
    let site = accounts.site();
    let now = crate::machines::now_secs();
    let held: Vec<service::Held> = views
        .iter()
        .map(|view| {
            let over = ended(view.access.basis, view.access.ends_at, now);
            service::Held {
                tenant: view.tenant.clone(),
                plan: access::plan_for(&site, &view.tenant, &view.access)
                    .map(|plan| plan.id)
                    .unwrap_or_default(),
                basis: if over {
                    access::Basis::Standard.as_str()
                } else {
                    view.access.basis.as_str()
                },
                cohort: view.access.cohort.clone(),
                ends_at: view.access.ends_at,
                ended: over,
            }
        })
        .collect();
    let today = super::analytics::day_of(now);
    let from = today - i64::from(days.max(1) - 1) * super::analytics::DAY;
    let store = accounts.store();
    let rows = crate::store::transaction!(store, |connection| {
        Ok::<_, crate::store::Failed>(super::analytics::store::since_in(connection, from).await?)
    })?;
    Ok(service::usage(
        &held,
        &rows,
        days,
        today,
        state.hub.analytics.is_some(),
    ))
}

/// [`OPS_USAGE_GET`].
pub async fn ops_usage_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<UsageQuery>, QueryRejection>,
) -> Response {
    let from_here = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        .is_none_or(|site| site == "same-origin");
    if !from_here {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read its usage.",
            USAGE_PATH,
        );
    }
    if crate::tenancy::web::operator::operator(&state, &headers)
        .await
        .is_none()
    {
        return refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.", "/");
    }
    let days = query
        .map_err(|rejection| {
            devagotchi_contracts::BridgeError::new("invalid_request", rejection.body_text())
        })
        .and_then(|Query(query)| service::usage_days(query.days));
    let days = match days {
        Ok(days) => days,
        Err(error) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &error.message,
                USAGE_PATH,
            );
        }
    };
    match usage_of(&state, days).await {
        Ok(usage) => answer(usage),
        Err(error) => {
            eprintln!("devagotchi hub: usage: {}", error.message);
            crate::web::routes::unavailable()
        }
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(OPS_TOKENS_GET.path, get(ops_tokens_get))
        .route(OPS_USAGE_GET.path, get(ops_usage_get))
        .route(OPS_TOOL_LISTS_GET.path, get(ops_tool_lists_get))
        .route(OPS_CALL_GET.path, get(ops_call_get))
        .route(
            diagnostics::OPS_DEV_STATS_GET.path,
            get(diagnostics::ops_dev_stats_get).post(diagnostics::ops_dev_stats_set),
        )
        .route(
            diagnostics::OPS_DIAGNOSTICS_EXPORT.path,
            axum::routing::post(diagnostics::ops_diagnostics_export),
        )
}
