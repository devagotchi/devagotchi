//! Flags over HTTP (`.ai/patterns/api.md`): what the hub's staff read and change, and the gate an
//! endpoint behind a flag passes after its permission's ([`gate`]; ADR 0027 point 1).
//!
//! - [`FLAGS_LIST`]: every flag the hub declares, what it ships with on each edition, its rules,
//!   and its value for the person asking and for someone signed out, with why; each release
//!   flag's last day and how near it is; and the latest changes as the home tenant's chain
//!   recorded them, with who and when. As `settings_list`: the owner and staff whose roles
//!   include `service:read`. Cloud Admin › Settings › Flags reads it (F3, 0027-i).
//! - [`FLAGS_SET`]: one flag's rules, through settings' one save path
//!   (`crate::ops::settings::service::save_flag`): as `settings_save`, `settings:manage` from this
//!   hub's own pages, in force at once and on the audit chain. A flag with a page of its own
//!   (`Flag::home`: the sign-up rule's is Sign-ups) is refused `changed_elsewhere`, its `next`
//!   that page.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, GateRefusal, HttpMethod};
use serde_json::json;

use super::model::{
    CHANGES_MAX, Context, FLAGS_PATH, FlagChange, FlagChanged, FlagSet, FlagView, FlagsAnswer,
    Kind, Rule, find,
};
use super::service::Refused;
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::model::Permission;

/// `flags_list`: every flag, its rules, and its value for the person asking.
pub const FLAGS_LIST: Endpoint = Endpoint {
    name: "flags_list",
    method: HttpMethod::Get,
    path: "/api/v1/flags",
    input: None,
    output: "FlagsAnswer",
    refusals: &["not_found", "not_from_this_hub"],
    ai: Ai::Later("platform-foundations.md F3: an AI reads the flags beside Settings › Flags"),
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
        "changed_elsewhere",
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
    let roles = match (&state.passkeys, subject) {
        (Some(hub), Some(subject)) => hub.accounts().authz().roles_of(&subject.id),
        _ => Vec::new(),
    };
    context_of(&state.hub, roles, subject)
}

/// [`context`] for a caller the hub reached another way than a page (an MCP tool), whose `roles`
/// the domain asking knows.
pub(crate) fn context_of(
    hub: &crate::clients::mcp::Hub,
    roles: Vec<String>,
    subject: Option<&Subject>,
) -> Context {
    let config = &hub.config;
    let mut context = Context::hub(
        crate::ops::telemetry::service::edition(config),
        crate::ops::diagnostics::BUILD,
        crate::ops::diagnostics::channel(),
    );
    if let Some(subject) = subject {
        context.account = Some(subject.id.clone());
        context.tenant = subject.tenant.clone();
        context.plan = hub.held_plan(subject).map(|plan| plan.id);
        context.roles = roles;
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
    refuse_off(state, endpoint.flag()?, subject)
}

/// [`gate`] for the flag `key` itself, where an endpoint leans on another module's.
pub(crate) fn refuse_off(
    state: &AppState,
    key: &str,
    subject: Option<&Subject>,
) -> Option<Response> {
    if on(state, key, subject) {
        return None;
    }
    let (refusal, message) = why_off(key);
    Some(gate_refusal(refusal, message))
}

/// What a caller is told while flag `key` is off for them: the gate's refusal and the flag's own
/// words.
pub(crate) fn why_off(key: &str) -> (GateRefusal, &'static str) {
    let flag = find(key);
    let refusal = match flag.map(|flag| flag.kind) {
        Some(Kind::Ops) => GateRefusal::TurnedOff,
        Some(Kind::Release { .. }) | None => GateRefusal::NotAvailable,
    };
    let message = flag.map_or("This is not available on this hub yet.", |flag| flag.off);
    (refusal, message)
}

/// Whether this person may change the flags (the owner, `settings:manage`), may only read them
/// (staff whose roles include `service:read`), or may not see them: as the settings are read.
async fn reader(state: &AppState, headers: &HeaderMap) -> Option<(Subject, bool)> {
    if let Some(owner) = crate::ops::settings::web::owner::owner(state, headers).await {
        return Some((owner, true));
    }
    let staff = crate::commercial::tenancy::web::roles::staff(state, headers).await?;
    crate::identity::authz::http::can(state, &staff.id, Permission::ServiceRead)
        .then_some((staff, false))
}

/// Today, in days from 1970-01-01 (UTC).
fn today() -> i64 {
    crate::ops::analytics::day_of(crate::engine::system::now_secs()).div_euclid(86_400)
}

/// Who `actor` is to `me`: their name (or their account's id when they gave none), or the
/// word for what is not an account (`install`, `server`), and whether it is `me`.
async fn who(state: &AppState, me: &Subject, actor: &str) -> (String, bool) {
    let name = match &state.passkeys {
        Some(hub) => match hub.accounts().get(actor).await {
            Ok(Some(account)) if !account.name.is_empty() => account.name,
            _ => actor.to_string(),
        },
        None => actor.to_string(),
    };
    (name, actor == me.id)
}

/// The latest changes of the flags, from the home tenant's chain (`flags.changed`, whose detail
/// is `<key>: <rules as JSON>` or `<key>: as declared`), each with who made it.
async fn changes(state: &AppState, me: &Subject) -> Vec<FlagChange> {
    let Some(hub) = &state.passkeys else {
        return Vec::new();
    };
    let accounts = hub.accounts();
    let found = match accounts.home_tenant().await {
        Ok(home) => {
            accounts
                .events_of(&home, "flags.changed", CHANGES_MAX)
                .await
        }
        Err(error) => Err(error),
    };
    let events = found.unwrap_or_else(|error| {
        tracing::error!(target: "hub", code = %error.code, "flags: their changes: {}", error.message);
        Vec::new()
    });
    let mut out = Vec::new();
    for event in events {
        let Some((key, rules)) = event.detail.split_once(": ") else {
            continue;
        };
        let rules = match rules {
            "as declared" => None,
            json => match serde_json::from_str::<Vec<Rule>>(json) {
                Ok(rules) => Some(rules),
                Err(_) => continue,
            },
        };
        let (by, you) = who(state, me, &event.actor).await;
        out.push(FlagChange {
            key: key.into(),
            at: super::service::rfc3339(event.at),
            by,
            you,
            rules,
        });
    }
    out
}

/// `views` with who last changed each named as a person reads it.
async fn named(state: &AppState, me: &Subject, mut views: Vec<FlagView>) -> Vec<FlagView> {
    for view in &mut views {
        if let Some(actor) = view.changed_by.take() {
            view.changed_by = Some(who(state, me, &actor).await.0);
        }
    }
    views
}

async fn list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !crate::identity::authz::http::from_here(&state, &headers) {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read its flags.",
            FLAGS_PATH,
        );
    }
    match reader(&state, &headers).await {
        Some((me, can_change)) => {
            let views = state
                .hub
                .config
                .flags()
                .views(&context(&state, Some(&me)), today());
            answer(FlagsAnswer {
                flags: named(&state, &me, views).await,
                changes: changes(&state, &me).await,
                today: crate::ops::analytics::http::date_of(today() * 86_400),
                channel: crate::ops::diagnostics::channel().to_string(),
                can_change,
            })
        }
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
    let Some(person) = crate::ops::settings::web::owner::owner(&state, &headers).await else {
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
    // A flag with a page of its own is changed there, where its permission and its words are.
    if let Some(home) = find(&input.key).and_then(|flag| flag.home) {
        return refuse(
            StatusCode::CONFLICT,
            "changed_elsewhere",
            &format!(
                "{} is changed on its own page. Nothing was changed.",
                input.key
            ),
            home,
        );
    }
    match crate::ops::settings::service::save_flag(&state, &person.id, &input.key, &input.rules)
        .await
    {
        Ok(recorded) => match find(&input.key) {
            Some(flag) => {
                let view =
                    state
                        .hub
                        .config
                        .flags()
                        .view(flag, &context(&state, Some(&person)), today());
                let mut views = named(&state, &person, vec![view]).await;
                answer(FlagChanged {
                    flag: views.remove(0),
                    recorded,
                })
            }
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
