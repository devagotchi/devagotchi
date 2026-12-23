//! Flags over HTTP (`.ai/patterns/api.md`): what the hub's staff read and change, and the gate an
//! endpoint behind a flag passes after its permission's ([`gate`]; ADR 0027 point 1).
//!
//! - [`FLAGS_LIST`]: every flag the hub declares, its rules, and its value for the person asking,
//!   with why. As `settings_list`: the owner and staff whose roles include `service:read`.
//! - [`FLAGS_SET`]: one flag's rules, through settings' one save path
//!   (`crate::settings::service::save_flag`): as `settings_save`, `settings:manage` from this
//!   hub's own pages, in force at once and on the audit chain.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, GateRefusal, HttpMethod};
use serde_json::json;

use super::model::{Context, FLAGS_PATH, FlagChanged, FlagSet, FlagsAnswer, Kind, find};
use super::service::Refused;
use crate::AppState;
use crate::authz::model::Permission;
use crate::identity::Subject;

/// `flags_list`: every flag, its rules, and its value for the person asking.
pub const FLAGS_LIST: Endpoint = Endpoint {
    name: "flags_list",
    method: HttpMethod::Get,
    path: "/api/v1/flags",
    input: None,
    output: "FlagsAnswer",
    refusals: &["not_found", "not_from_this_hub"],
    ai: Ai::Later("platform-foundations.md F3: an AI reads the flags with Settings › Flags"),
    gate: None,
};

/// `flags_set`: one flag's rules, all of them; none puts it back to what it ships with.
pub const FLAGS_SET: Endpoint = Endpoint {
    name: "flags_set",
    method: HttpMethod::Post,
    path: "/api/v1/flags/set",
    input: Some("FlagSet"),
    output: "FlagChanged",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "unknown_flag",
        "invalid_rules",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly("a switch of the service is turned by a person who runs it, on its pages"),
    gate: None,
};

/// Every flags endpoint, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[FLAGS_LIST, FLAGS_SET];

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(FLAGS_LIST.path, get(list))
        .route(FLAGS_SET.path, post(set))
}

/// A refusal as a client reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn not_found() -> Response {
    refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.", "/")
}

/// The context the hub evaluates flags in for `subject` (none: the hub's own): its edition and
/// build, and the caller's account, space, roles and plan.
pub(crate) fn context(state: &AppState, subject: Option<&Subject>) -> Context {
    let config = &state.hub.config;
    let mut context = Context::hub(
        crate::ops::telemetry::service::edition(config),
        crate::ops::diagnostics::BUILD,
        crate::ops::diagnostics::channel(),
    );
    if let Some(subject) = subject {
        context.account = Some(subject.id.clone());
        context.tenant = subject.tenant.clone();
        context.plan = state.hub.held_plan(subject).map(|plan| plan.id);
        context.roles = state
            .passkeys
            .as_ref()
            .map(|hub| hub.accounts().authz().roles_of(&subject.id))
            .unwrap_or_default();
    }
    context
}

/// The value of every flag the UI is given (`Flag::ui`), by key, for `subject` (none: someone
/// signed out): the one answer's `flags` (`identity_session_get`, ADR 0027 point 2).
pub(crate) fn for_ui(
    state: &AppState,
    subject: Option<&Subject>,
) -> std::collections::BTreeMap<String, super::model::Value> {
    let context = context(state, subject);
    let flags = state.hub.config.flags();
    super::model::registry()
        .filter(|flag| flag.ui)
        .map(|flag| (flag.key.to_string(), flags.get(flag.key, &context).value))
        .collect()
}

/// Whether boolean flag `key` is on for `subject`.
pub(crate) fn on(state: &AppState, key: &str, subject: Option<&Subject>) -> bool {
    state.hub.config.flags().on(key, &context(state, subject))
}

/// A gate's refusal, as every endpoint answers it: the code, status and next declared once
/// (`GateRefusal`), with `message` in plain words.
pub(crate) fn gate_refusal(refusal: GateRefusal, message: &str) -> Response {
    refuse(
        StatusCode::from_u16(refusal.status()).unwrap_or(StatusCode::FORBIDDEN),
        refusal.code(),
        message,
        refusal.next(),
    )
}

/// The refusal when `endpoint` is behind a flag that is off for `subject`: `not_available` for a
/// release flag, `turned_off` for an ops flag, the flag's own words as the message. `None` when
/// it is on, or the endpoint is behind none. Called after the endpoint's permission has let the
/// caller in, so a caller who may not learns nothing about what is on. A key no domain declares
/// answers off (its evaluation's default).
pub(crate) fn gate(
    state: &AppState,
    endpoint: &Endpoint,
    subject: Option<&Subject>,
) -> Option<Response> {
    let key = endpoint.flag()?;
    if on(state, key, subject) {
        return None;
    }
    let flag = find(key);
    let refusal = match flag.map(|flag| flag.kind) {
        Some(Kind::Ops) => GateRefusal::TurnedOff,
        Some(Kind::Release { .. }) | None => GateRefusal::NotAvailable,
    };
    let message = flag.map_or("This is not available on this hub yet.", |flag| flag.off);
    Some(gate_refusal(refusal, message))
}

/// Whether this person may change the flags (the owner, `settings:manage`), may only read them
/// (staff whose roles include `service:read`), or may not see them: as the settings are read.
async fn reader(state: &AppState, headers: &HeaderMap) -> Option<(Subject, bool)> {
    if let Some(owner) = crate::settings::web::owner::owner(state, headers).await {
        return Some((owner, true));
    }
    let staff = crate::tenancy::web::roles::staff(state, headers).await?;
    crate::authz::http::can(state, &staff.id, Permission::ServiceRead).then_some((staff, false))
}

async fn list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !crate::authz::http::from_here(&state, &headers) {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read its flags.",
            FLAGS_PATH,
        );
    }
    match reader(&state, &headers).await {
        Some((me, can_change)) => answer(FlagsAnswer {
            flags: state.hub.config.flags().views(&context(&state, Some(&me))),
            can_change,
        }),
        None => not_found(),
    }
}

async fn set(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<FlagSet>, JsonRejection>,
) -> Response {
    // A change comes only from this hub's own page, which always says where it is.
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Change this from the hub's own settings page.",
            FLAGS_PATH,
        );
    }
    let Some(person) = crate::settings::web::owner::owner(&state, &headers).await else {
        return match reader(&state, &headers).await {
            Some(_) => refuse(
                StatusCode::FORBIDDEN,
                "not_permitted",
                "Your role does not include settings:manage. Nothing was changed.",
                FLAGS_PATH,
            ),
            None => not_found(),
        };
    };
    let Ok(Json(input)) = body else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Send the flag's key and its rules as JSON.",
            FLAGS_PATH,
        );
    };
    match crate::settings::service::save_flag(&state, &person.id, &input.key, &input.rules).await {
        Ok(recorded) => match find(&input.key) {
            Some(flag) => answer(FlagChanged {
                flag: state
                    .hub
                    .config
                    .flags()
                    .view(flag, &context(&state, Some(&person))),
                recorded,
            }),
            None => not_found(),
        },
        Err(Refused::Unknown(key)) => refuse(
            StatusCode::BAD_REQUEST,
            "unknown_flag",
            &format!("No flag is called {key}. Nothing was changed."),
            FLAGS_PATH,
        ),
        Err(Refused::Invalid(why)) => refuse(
            StatusCode::BAD_REQUEST,
            "invalid_rules",
            &format!("Nothing was changed. {why}"),
            FLAGS_PATH,
        ),
        Err(Refused::Store(error)) => {
            tracing::error!(target: "hub", code = %error.code, "flags: saving: {}", error.message);
            refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not save the flag just now. Nothing was changed; try again.",
                FLAGS_PATH,
            )
        }
    }
}
