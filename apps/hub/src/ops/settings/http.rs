//! The hub's settings as typed endpoints (`.ai/engine/patterns/api.md`), for Cloud Admin → Settings →
//! Service (`apps/web/src/routes/(cloud)/cloud/settings/service`): the settings the hub reads while
//! it runs (`crate::engine::config::live`), the same ones `/admin`'s cards save, through the same path
//! (`super::service`).
//!
//! - [`SETTINGS_LIST`]: every group with the values in force, what the configuration pins, and
//!   the keys set when the hub is deployed. The hub's owner, its operators and staff whose roles
//!   include `service:read`.
//! - [`SETTINGS_SAVE`]: one group, all of its values or none. The hub's owner, an operator or a
//!   role with `settings:manage` (`crate::identity::authz`), from this hub's own pages; in force at once and
//!   on the audit chain.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{SETTINGS_PATH, SettingsSave, SettingsSaved};
use super::service::{SaveRefused, answer, save_group};
use crate::AppState;
use crate::engine::config::live::Group;

const LATER: Ai = Ai::Later(
    "platform-foundations.md R3: the settings tools come with the settings:manage permission",
);

/// `settings_list`: the hub's settings with the values in force.
pub const SETTINGS_LIST: Endpoint = Endpoint {
    name: "settings_list",
    method: HttpMethod::Get,
    path: "/api/v1/settings",
    input: None,
    output: "SettingsAnswer",
    refusals: &["not_found", "not_from_this_hub"],
    ai: LATER,
    gate: None,
};

/// `settings_save`: one group's values, all or none, in force at once.
pub const SETTINGS_SAVE: Endpoint = Endpoint {
    name: "settings_save",
    method: HttpMethod::Post,
    path: "/api/v1/settings/save",
    input: Some("SettingsSave"),
    output: "SettingsSaved",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "unknown_group",
        "invalid_settings",
        "issuer_unavailable",
    ],
    ai: LATER,
    gate: None,
};

/// Every settings endpoint, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[SETTINGS_LIST, SETTINGS_SAVE];

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(SETTINGS_LIST.path, get(list))
        .route(SETTINGS_SAVE.path, post(save))
}

/// A refusal as a client reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": SETTINGS_PATH } })),
    )
        .into_response()
}

fn answer_with(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn not_found() -> Response {
    refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.")
}

/// Whether this person may change the settings (the owner, an operator, `settings:manage`), may
/// only read them (staff whose roles include `service:read`), or may not see them at all.
async fn reader(state: &AppState, headers: &HeaderMap) -> Option<bool> {
    if crate::ops::settings::web::owner::owner(state, headers)
        .await
        .is_some()
    {
        return Some(true);
    }
    let staff = crate::commercial::tenancy::web::roles::staff(state, headers).await?;
    crate::identity::authz::http::can(
        state,
        &staff.id,
        crate::identity::authz::model::Permission::ServiceRead,
    )
    .then_some(false)
}

async fn list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !crate::identity::authz::http::from_here(&state, &headers) {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read its settings.",
        );
    }
    match reader(&state, &headers).await {
        Some(can_change) => answer_with(answer(&state, can_change)),
        None => not_found(),
    }
}

async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<SettingsSave>, JsonRejection>,
) -> Response {
    // A change comes only from this hub's own page, which always says where it is.
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Change this from the hub's own settings page.",
        );
    }
    let Some(person) = crate::ops::settings::web::owner::owner(&state, &headers).await else {
        return match reader(&state, &headers).await {
            Some(_) => refuse(
                StatusCode::FORBIDDEN,
                "not_permitted",
                "Your role does not include settings:manage. Nothing was changed.",
            ),
            None => not_found(),
        };
    };
    let Ok(Json(save)) = body else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Send the group and its values as JSON.",
        );
    };
    let Some(group) = Group::from_id(&save.group) else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "unknown_group",
            &format!("There is no group of settings called {}.", save.group),
        );
    };
    let values: HashMap<String, String> = save.values.into_iter().collect();
    match save_group(&state, &person.id, group, &values).await {
        Ok(changed) => answer_with(SettingsSaved {
            settings: answer(&state, true),
            changed,
        }),
        Err(SaveRefused::Invalid(wrong)) => refuse(
            StatusCode::BAD_REQUEST,
            "invalid_settings",
            &format!("Nothing was saved. {}.", wrong.join(". ")),
        ),
        Err(SaveRefused::Store) => refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "issuer_unavailable",
            "The hub could not save its settings just now. Nothing was changed; try again.",
        ),
    }
}
