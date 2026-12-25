//! The levels on the typed API, for Cloud Admin › Service › Diagnostics, each through the one gate
//! (`crate::identity::authz::http::allowed`) as the access matrix says (the Service pages are staff's, by
//! permission; their release flag was retired on 2026-12-25 when they were finished):
//!
//! - [`OBSERVE_LEVELS_GET`] (`service:read`): each level, who turned it on and when it ends.
//! - [`OBSERVE_ADVANCED_SET`] (`support:access`): level 2 for one account, at most 24 hours, or off.
//! - [`OBSERVE_DEBUG_SET`] (`service:manage`, who runs the service): level 3, at most 1 hour, or off.
//!
//! Level 1 is the ops flag `observe.service`, changed through `flags_set` (`settings:manage`). A
//! person's level 2 for themselves is `/ops/calls`' switch (`ops_dev_stats_set`).

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::model::{
    ADVANCED_MOST, AdvancedSet, DEBUG_MOST, DebugSet, Kept, LevelChanged, LevelsAnswer, PAGE,
    RECENT, SERVICE, ServiceLevel, Window,
};
use super::service::Refused;
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::model::Permission;
use crate::ops::http::{answer, refuse};
use crate::ops::observe::measure::model::rfc3339;

const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "not_available",
    "invalid_request",
    "unknown_account",
    "too_long",
    "not_on",
    "issuer_unavailable",
];

pub const OBSERVE_LEVELS_GET: Endpoint = Endpoint {
    name: "observe_levels_get",
    method: HttpMethod::Get,
    path: "/api/v1/observe/levels",
    input: None,
    output: "LevelsAnswer",
    refusals: REFUSALS,
    ai: Ai::PersonOnly(
        "the diagnostic levels are for the people who run the service, in Cloud Admin",
    ),
    gate: None,
};

pub const OBSERVE_ADVANCED_SET: Endpoint = Endpoint {
    name: "observe_advanced_set",
    method: HttpMethod::Post,
    path: "/api/v1/observe/advanced",
    input: Some("AdvancedSet"),
    output: "LevelChanged",
    refusals: REFUSALS,
    ai: Ai::PersonOnly(
        "a customer's diagnostics are opened by a person who helps them, on its page",
    ),
    gate: None,
};

pub const OBSERVE_DEBUG_SET: Endpoint = Endpoint {
    name: "observe_debug_set",
    method: HttpMethod::Post,
    path: "/api/v1/observe/debug",
    input: Some("DebugSet"),
    output: "LevelChanged",
    refusals: REFUSALS,
    ai: Ai::PersonOnly("the whole hub at debug is a person's choice, on its page"),
    gate: None,
};

fn now() -> u64 {
    crate::engine::system::now_secs()
}

/// An account's name, when it gave one.
async fn name_of(state: &AppState, account: &str) -> Option<String> {
    let hub = state.passkeys.as_ref()?;
    hub.accounts()
        .get(account)
        .await
        .ok()
        .flatten()
        .map(|found| found.name)
        .filter(|name| !name.trim().is_empty())
}

async fn window(state: &AppState, me: &Subject, kept: &Kept) -> Window {
    let account_name = match &kept.account {
        Some(account) => name_of(state, account).await,
        None => None,
    };
    Window {
        id: kept.id.to_string(),
        level: kept.level,
        account: kept.account.clone(),
        account_name,
        by: kept.by.clone(),
        by_name: name_of(state, &kept.by).await,
        started_at: rfc3339(kept.started_at),
        ends_at: rfc3339(kept.ends_at),
        ended_at: kept.ended_at.map(rfc3339),
        ended_by: kept.ended_by.clone(),
        yours: kept.account.as_deref() == Some(me.id.as_str()) || kept.by == me.id,
    }
}

/// The levels as `me` reads them now.
pub async fn levels(state: &AppState, me: &Subject) -> Result<LevelsAnswer, Response> {
    let at = now();
    let levels = &state.hub.audit.diagnostics.levels;
    let ended = levels
        .ended(at, RECENT as u64)
        .await
        .map_err(|error| unavailable(&error))?;
    let flags = state.hub.config.flags();
    let service_on = crate::ops::flags::http::on(state, SERVICE.key, Some(me));
    let target = crate::ops::observe::export::service::target();
    let stored = flags.stored(SERVICE.key);
    let mut answer = LevelsAnswer {
        service: ServiceLevel {
            on: service_on,
            sending: target.is_some() && crate::ops::observe::export::service::on(),
            target: target.map(|target| target.host.clone()),
            from: target.map(|target| target.from.clone()),
            changed_by: stored.as_ref().map(|stored| stored.changed_by.clone()),
            changed_at: stored.as_ref().map(|stored| rfc3339(stored.changed_at)),
            can_change: crate::identity::authz::http::can(
                state,
                &me.id,
                Permission::SettingsManage,
            ),
            flag: SERVICE.key.into(),
        },
        can_advance: crate::identity::authz::http::can(state, &me.id, Permission::SupportAccess),
        can_debug: crate::identity::authz::http::can(state, &me.id, Permission::ServiceManage),
        advanced_most_hours: u32::try_from(ADVANCED_MOST / 3600).unwrap_or(24),
        debug_most_minutes: u32::try_from(DEBUG_MOST / 60).unwrap_or(60),
        traces_kept_hours: u32::try_from(crate::ops::observe::traces::model::KEPT_FOR / 3600)
            .unwrap_or(72),
        sample: state.hub.config.otel.sample,
        ..LevelsAnswer::default()
    };
    for kept in levels.open(at) {
        let shown = window(state, me, &kept).await;
        if kept.level == 3 {
            answer.debug = Some(shown);
        } else {
            answer.advanced.push(shown);
        }
    }
    for kept in &ended {
        answer.ended.push(window(state, me, kept).await);
    }
    Ok(answer)
}

fn unavailable(error: &devagotchi_contracts::BridgeError) -> Response {
    tracing::error!(target: "hub", code = %error.code, "levels: {}", error.message);
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not read its diagnostic levels just now; try again.",
        PAGE,
    )
}

fn invalid(rejection: JsonRejection) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &rejection.body_text(),
        PAGE,
    )
}

fn refused(refusal: Refused) -> Response {
    match refusal {
        Refused::TooLong(most) => refuse(
            StatusCode::BAD_REQUEST,
            "too_long",
            &format!(
                "This level lasts at most {} minutes. Nothing was changed.",
                most / 60
            ),
            PAGE,
        ),
        Refused::NotOn => refuse(
            StatusCode::CONFLICT,
            "not_on",
            "It was not on. Nothing was changed.",
            PAGE,
        ),
        Refused::Store(error) => unavailable(&error),
    }
}

/// [`OBSERVE_LEVELS_GET`].
pub async fn observe_levels_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match super::super::http::staff(
        &state,
        &headers,
        &OBSERVE_LEVELS_GET,
        Permission::ServiceRead,
    )
    .await
    {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    match levels(&state, &me).await {
        Ok(levels) => answer(levels),
        Err(refusal) => refusal,
    }
}

/// [`OBSERVE_ADVANCED_SET`].
pub async fn observe_advanced_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<AdvancedSet>, JsonRejection>,
) -> Response {
    let me = match super::super::http::staff(
        &state,
        &headers,
        &OBSERVE_ADVANCED_SET,
        Permission::SupportAccess,
    )
    .await
    {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let set = match input {
        Ok(Json(set)) => set,
        Err(rejection) => return invalid(rejection),
    };
    let account = set.account.trim();
    let found = match &state.passkeys {
        Some(hub) => hub.accounts().get(account).await,
        None => Ok(None),
    };
    let tenant = match found {
        Ok(Some(found)) => found.tenant,
        Ok(None) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "unknown_account",
                "No account has this id. Copy it from Customers › Accounts. Nothing was changed.",
                PAGE,
            );
        }
        Err(error) => return unavailable(&error),
    };
    let seconds = set.on.then(|| u64::from(set.hours.unwrap_or(24)) * 3600);
    let levels = &state.hub.audit.diagnostics.levels;
    match levels
        .set(&me.id, 2, Some(account), Some(&tenant), seconds, now())
        .await
    {
        Ok(recorded) => changed(&state, &me, recorded).await,
        Err(refusal) => refused(refusal),
    }
}

/// [`OBSERVE_DEBUG_SET`].
pub async fn observe_debug_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<DebugSet>, JsonRejection>,
) -> Response {
    let me = match super::super::http::staff(
        &state,
        &headers,
        &OBSERVE_DEBUG_SET,
        Permission::ServiceManage,
    )
    .await
    {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let set = match input {
        Ok(Json(set)) => set,
        Err(rejection) => return invalid(rejection),
    };
    let seconds = set.on.then(|| u64::from(set.minutes.unwrap_or(60)) * 60);
    let levels = &state.hub.audit.diagnostics.levels;
    match levels.set(&me.id, 3, None, None, seconds, now()).await {
        Ok(recorded) => changed(&state, &me, recorded).await,
        Err(refusal) => refused(refusal),
    }
}

async fn changed(state: &AppState, me: &Subject, recorded: String) -> Response {
    match levels(state, me).await {
        Ok(levels) => answer(LevelChanged { levels, recorded }),
        Err(refusal) => refusal,
    }
}
