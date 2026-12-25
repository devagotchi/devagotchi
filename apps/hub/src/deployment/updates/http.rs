//! The updates domain's typed endpoints (`.ai/engine/patterns/api.md`), for Cloud Admin › Settings ›
//! Updates: read with `service:read`, changed with `service:manage`, from this hub's own pages.
//!
//! - [`UPDATES_GET`]: the channel, what runs, what changed, the history and the backups.
//! - [`UPDATES_SET`]: the channel (release, main or a pinned version) and whether updates are held.
//! - [`UPDATES_ACT`]: update now, roll back to the version before, or back up now.
//!
//! Who asks comes from the browser's session (G8): the hub's owner, or a staff member whose roles
//! include the permission (`crate::identity::authz`, the Cloud Admin helpers in `tenancy::console::http`).
//! Anyone else gets the empty `not_found`. A change also carries this hub's origin, and each one
//! is on the audit chain (`super::service`).

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{UpdatesAct, UpdatesSet};
use super::service::{self, Refused, UPDATES_PATH};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::http::{can, from_here, on_staff};
use crate::identity::authz::model::Permission;
use crate::ui::web::routes::Who;

/// The operator steers the hub's updates; no AI does.
const OPERATOR: Ai = Ai::PersonOnly("the operator steers the hub's updates from Cloud Admin");

/// `updates_get`: what the Updates screen shows.
pub const UPDATES_GET: Endpoint = Endpoint {
    name: "updates_get",
    method: HttpMethod::Get,
    path: "/api/v1/updates",
    input: None,
    output: "UpdatesAnswer",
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

/// `updates_set`: the channel, and whether updates are held.
pub const UPDATES_SET: Endpoint = Endpoint {
    name: "updates_set",
    method: HttpMethod::Post,
    path: "/api/v1/updates/set",
    input: Some("UpdatesSet"),
    output: "UpdatesAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "invalid_channel",
        "invalid_tag",
        "updates_unavailable",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
    gate: None,
};

/// `updates_act`: update now, roll back, or back up now.
pub const UPDATES_ACT: Endpoint = Endpoint {
    name: "updates_act",
    method: HttpMethod::Post,
    path: "/api/v1/updates/act",
    input: Some("UpdatesAct"),
    output: "UpdatesAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "invalid_request",
        "unknown_act",
        "nothing_to_roll_back",
        "updates_unavailable",
        "issuer_unavailable",
    ],
    ai: OPERATOR,
    gate: None,
};

/// Every updates endpoint, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[UPDATES_GET, UPDATES_SET, UPDATES_ACT];

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(UPDATES_GET.path, get(updates_get))
        .route(UPDATES_SET.path, post(updates_set))
        .route(UPDATES_ACT.path, post(updates_act))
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

/// A refusal that leads back to the Updates screen.
fn refused(status: StatusCode, code: &str, message: &str) -> Response {
    refuse(status, code, message, UPDATES_PATH)
}

fn answer_with(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// The empty answer anyone who does not run the hub gets, as for Cloud Admin's other pages.
fn not_found() -> Response {
    refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.", "/")
}

/// The person behind a request to the Updates screen, and whether they may change it: the hub's
/// owner, or staff whose roles include `service:read`, and for a change `service:manage`. A
/// change must carry this hub's origin; a read must come from its pages.
async fn person(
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
            "Open Cloud Admin › Settings › Updates on this hub itself; nothing was changed.",
        ));
    }
    if state.passkeys.is_none() {
        return Err(not_found());
    }
    let subject = match crate::commercial::tenancy::web::roles::runner(state, headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut => {
            return Err(refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in as someone who runs this hub to see its updates.",
                &format!(
                    "/auth/login?return_to={}",
                    crate::ui::web::encode(UPDATES_PATH)
                ),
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

/// A body that is not the endpoint's input.
fn invalid(rejection: &JsonRejection, shape: &str) -> Response {
    refused(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &format!(
            "Send {shape} as JSON; nothing was changed. ({})",
            rejection.body_text()
        ),
    )
}

/// What a refused change answers.
fn refusal(why: Refused) -> Response {
    match why {
        Refused::Unavailable => refused(
            StatusCode::CONFLICT,
            "updates_unavailable",
            "This hub shares no folder with an updater: its updates are managed where it was installed. Nothing was changed.",
        ),
        Refused::NotReported => refused(
            StatusCode::CONFLICT,
            "updates_unavailable",
            "The updater has not reported what this hub follows yet, so nothing was asked of it. It reports at the end of each run, every 5 minutes; try again then.",
        ),
        Refused::InvalidChannel(channel) => refused(
            StatusCode::BAD_REQUEST,
            "invalid_channel",
            &format!(
                "There is no channel called {channel:?}. Choose release (stable releases only), main (every change) or tag (one version you pin). Nothing was changed."
            ),
        ),
        Refused::InvalidTag(None) => refused(
            StatusCode::BAD_REQUEST,
            "invalid_tag",
            "The tag channel pins one version: give it, like v0.2.0. Nothing was changed.",
        ),
        Refused::InvalidTag(Some(tag)) => refused(
            StatusCode::BAD_REQUEST,
            "invalid_tag",
            &format!(
                "{tag:?} is not a version to pin: give one like v0.2.0 (a v and a digit, then letters, digits, dots or dashes; 64 characters at most). Nothing was changed."
            ),
        ),
        Refused::UnknownAct(act) => refused(
            StatusCode::BAD_REQUEST,
            "unknown_act",
            &format!(
                "There is nothing called {act:?} to do. Ask for update_now, roll_back or backup_now."
            ),
        ),
        Refused::NothingToRollBack => refused(
            StatusCode::CONFLICT,
            "nothing_to_roll_back",
            "There is no earlier version to return to: the updater has deployed nothing but what runs now. Nothing was asked.",
        ),
        Refused::Audit => refused(
            StatusCode::SERVICE_UNAVAILABLE,
            "issuer_unavailable",
            "The hub could not record the change on its audit chain just now. Nothing was changed; try again in a minute.",
        ),
        Refused::Write(why) => {
            tracing::error!(target: "hub", "updates: the wish was not written: {why}");
            refused(
                StatusCode::SERVICE_UNAVAILABLE,
                "updates_unavailable",
                "The hub could not write to the folder it shares with the updater. Nothing was changed; check that folder on the host, then try again.",
            )
        }
    }
}

/// [`UPDATES_GET`].
async fn updates_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match person(&state, &headers, false).await {
        Ok((_, can_change)) => answer_with(service::answer(
            &state.hub.updates,
            can_change,
            service::now(),
        )),
        Err(refusal) => refusal,
    }
}

/// [`UPDATES_SET`].
async fn updates_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<UpdatesSet>, JsonRejection>,
) -> Response {
    let (me, _) = match person(&state, &headers, true).await {
        Ok(person) => person,
        Err(refusal) => return refusal,
    };
    let input = match body {
        Ok(Json(input)) => input,
        Err(rejection) => {
            return invalid(
                &rejection,
                r#"the channel, the tag and whether updates are held ({"channel": "release", "tag": null, "paused": false})"#,
            );
        }
    };
    match service::set(&state, &me.id, &input).await {
        Ok(answer) => answer_with(answer),
        Err(why) => refusal(why),
    }
}

/// [`UPDATES_ACT`].
async fn updates_act(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<UpdatesAct>, JsonRejection>,
) -> Response {
    let (me, _) = match person(&state, &headers, true).await {
        Ok(person) => person,
        Err(refusal) => return refusal,
    };
    let input = match body {
        Ok(Json(input)) => input,
        Err(rejection) => {
            return invalid(&rejection, r#"the act ({"act": "update_now"})"#);
        }
    };
    match service::act(&state, &me.id, &input).await {
        Ok(answer) => answer_with(answer),
        Err(why) => refusal(why),
    }
}
