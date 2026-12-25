//! The content's typed endpoints (`.ai/engine/patterns/api.md`), for Cloud Admin › Content: read with
//! `content:read`, changed with `content:manage` (`crate::identity::authz`), from this hub's own pages.
//!
//! - [`CONTENT_LIST`]: every item (drafts and the site's own files too), each kind's fields, the
//!   site's pictures and videos.
//! - [`CONTENT_SAVE`]: write an item; a new one is a draft.
//! - [`CONTENT_PUBLISH`] (now, or scheduled), [`CONTENT_UNPUBLISH`] (a draft again),
//!   [`CONTENT_DELETE`] (a site's item hidden), [`CONTENT_RESTORE`] (the site's file again).
//! - `content_preview` and `content_video_props` (`super::editor`): an item drawn as its page
//!   would be, and a how-to's steps as the video composition takes them.
//!
//! Who asks comes from the session (G8): the owner, or staff whose roles include the permission;
//! anyone else gets `not_found`. Each change is audited as it is made (`super::service`).

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{
    CONTENT_PATH, ContentAnswer, ContentChanged, ContentPublish, ContentRef, ContentRow,
    ContentSave, ContentType,
};
use super::service::Content;
use super::web;
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::http::{can, from_here, on_staff};
use crate::identity::authz::model::Permission;
use crate::site::Site;
use crate::site::discovery::site_base;
use crate::ui::web::routes::Who;

/// An AI writes for the operator only once the content tools exist.
const LATER: Ai = Ai::Later(
    "poam.md 99: the content tools (an AI drafting, scheduling and publishing for the operator) come after Cloud Admin's screens",
);

const READS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "not_permitted",
    "content_damaged",
    "issuer_unavailable",
];

pub(crate) const CHANGES: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "not_permitted",
    "invalid_request",
    "invalid_item",
    "invalid_time",
    "slug_taken",
    "item_not_found",
    "no_site_file",
    "nothing_to_restore",
    "not_stored",
    "content_damaged",
    "issuer_unavailable",
];

pub(crate) const fn endpoint(
    name: &'static str,
    method: HttpMethod,
    path: &'static str,
    input: Option<&'static str>,
    output: &'static str,
    refusals: &'static [&'static str],
) -> Endpoint {
    Endpoint {
        name,
        method,
        path,
        input,
        output,
        refusals,
        ai: LATER,
        gate: None,
    }
}

/// `content_list`: everything Cloud Admin › Content shows.
pub const CONTENT_LIST: Endpoint = endpoint(
    "content_list",
    HttpMethod::Get,
    "/api/v1/content",
    None,
    "ContentAnswer",
    READS,
);
/// `content_save`: an item written; a new one starts as a draft.
pub const CONTENT_SAVE: Endpoint = endpoint(
    "content_save",
    HttpMethod::Post,
    "/api/v1/content/save",
    Some("ContentSave"),
    "ContentChanged",
    CHANGES,
);
/// `content_publish`: an item out now, or scheduled.
pub const CONTENT_PUBLISH: Endpoint = endpoint(
    "content_publish",
    HttpMethod::Post,
    "/api/v1/content/publish",
    Some("ContentPublish"),
    "ContentChanged",
    CHANGES,
);
/// `content_unpublish`: an item back to a draft.
pub const CONTENT_UNPUBLISH: Endpoint = endpoint(
    "content_unpublish",
    HttpMethod::Post,
    "/api/v1/content/unpublish",
    Some("ContentRef"),
    "ContentChanged",
    CHANGES,
);
/// `content_delete`: an item gone; a site's own item hidden until restored.
pub const CONTENT_DELETE: Endpoint = endpoint(
    "content_delete",
    HttpMethod::Post,
    "/api/v1/content/delete",
    Some("ContentRef"),
    "ContentChanged",
    CHANGES,
);
/// `content_restore`: the site's own file of an item served again.
pub const CONTENT_RESTORE: Endpoint = endpoint(
    "content_restore",
    HttpMethod::Post,
    "/api/v1/content/restore",
    Some("ContentRef"),
    "ContentChanged",
    CHANGES,
);
/// Every content endpoint, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[
    CONTENT_LIST,
    CONTENT_SAVE,
    CONTENT_PUBLISH,
    CONTENT_UNPUBLISH,
    CONTENT_DELETE,
    CONTENT_RESTORE,
    super::editor::http::CONTENT_PREVIEW,
    super::editor::http::CONTENT_VIDEO_PROPS,
];

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(CONTENT_LIST.path, get(list))
        .route(CONTENT_SAVE.path, post(save))
        .route(CONTENT_PUBLISH.path, post(publish))
        .route(CONTENT_UNPUBLISH.path, post(unpublish))
        .route(CONTENT_DELETE.path, post(delete))
        .route(CONTENT_RESTORE.path, post(restore))
        .merge(super::editor::http::routes())
}

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
pub(crate) fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

pub(crate) fn answer_with(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn not_found() -> Response {
    refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.", "/")
}

/// A refusal of the service's, at the status it means.
pub(crate) fn refused(error: &BridgeError) -> Response {
    let status = match error.code.as_str() {
        "invalid_item" | "invalid_time" | "invalid_request" => StatusCode::BAD_REQUEST,
        "slug_taken" | "nothing_to_restore" | "not_stored" => StatusCode::CONFLICT,
        "item_not_found" | "no_site_file" => StatusCode::NOT_FOUND,
        "content_damaged" => StatusCode::INTERNAL_SERVER_ERROR,
        _ => {
            tracing::error!(target: "hub", "content: {}", error.message);
            return refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not reach its store just now. Nothing was changed; try again in a minute.",
                CONTENT_PATH,
            );
        }
    };
    refuse(status, &error.code, &error.message, CONTENT_PATH)
}

/// The person behind a request, and whether they may change the content: the hub's owner, or
/// staff whose roles include `content:read`, and for a change `content:manage`. A post must carry
/// this hub's origin; a read must come from its pages.
pub(crate) async fn person(
    state: &AppState,
    headers: &HeaderMap,
    post: bool,
    needs: Permission,
) -> Result<(Subject, bool), Response> {
    let here = if post {
        crate::ui::web::from_this_hub(headers, &state.hub.config)
    } else {
        from_here(state, headers)
    };
    if !here {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Open Cloud Admin › Content on this hub itself; nothing was changed.",
            CONTENT_PATH,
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
                "Sign in as someone who runs this hub to see its content.",
                &format!(
                    "/auth/login?return_to={}",
                    crate::ui::web::encode(CONTENT_PATH)
                ),
            ));
        }
        Who::Unavailable => {
            return Err(refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not check your sign-in just now. Nothing was changed; try again in a minute.",
                CONTENT_PATH,
            ));
        }
        Who::NotSetUp => {
            return Err(not_found());
        }
    };
    // Anyone who holds no permission finds nothing here (a one-owner hub has no staff: its owner
    // holds them all).
    if !state.hub.config.is_owner(&subject.id) && !on_staff(state, &subject.id) {
        return Err(not_found());
    }
    let may = |permission| can(state, &subject.id, permission);
    if !may(needs) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_permitted",
            &format!(
                "Your role does not include {}, so nothing was changed. Ask the hub's operator for a role that does.",
                needs.as_str()
            ),
            CONTENT_PATH,
        ));
    }
    let can_change = may(Permission::ContentManage);
    Ok((subject, can_change))
}

/// Each kind and its fields, in the form's order.
async fn answer(state: &AppState, can_change: bool) -> Result<ContentAnswer, BridgeError> {
    let site = state.hub.config.site();
    let content = Content::of(state);
    let entries = content.entries(&site).await?;
    let now = web::now();
    let base = site_base(&site, &state.hub.config.public_url);
    let files = super::seed::service::files(&site);
    Ok(ContentAnswer {
        types: ContentType::all(),
        items: entries
            .iter()
            .map(|entry| ContentRow::of(entry, now, &base))
            .collect(),
        pictures: files.pictures,
        videos: files.videos,
        site: base,
        stored: content.stored(),
        can_change,
        server_now: now,
    })
}

/// [`CONTENT_LIST`].
async fn list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (_, can_change) = match person(&state, &headers, false, Permission::ContentRead).await {
        Ok(person) => person,
        Err(refusal) => return refusal,
    };
    match answer(&state, can_change).await {
        Ok(answer) => answer_with(answer),
        Err(error) => refused(&error),
    }
}

/// A body that is not the endpoint's input.
pub(crate) fn invalid(rejection: &JsonRejection, shape: &str) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &format!(
            "Send {shape} as JSON; nothing was changed. ({})",
            rejection.body_text()
        ),
        CONTENT_PATH,
    )
}

/// One change: the person, their input, the service's answer, then everything as it now is.
async fn changed<T, F, Fut>(
    state: AppState,
    headers: HeaderMap,
    body: Result<Json<T>, JsonRejection>,
    shape: &str,
    run: F,
) -> Response
where
    F: FnOnce(AppState, std::sync::Arc<Site>, String, T) -> Fut,
    Fut: std::future::Future<Output = Result<String, BridgeError>>,
{
    let (me, can_change) = match person(&state, &headers, true, Permission::ContentManage).await {
        Ok(person) => person,
        Err(refusal) => return refusal,
    };
    let input = match body {
        Ok(Json(input)) => input,
        Err(rejection) => return invalid(&rejection, shape),
    };
    let site = state.hub.config.site();
    let recorded = match run(state.clone(), site, me.id.clone(), input).await {
        Ok(recorded) => recorded,
        Err(error) => return refused(&error),
    };
    match answer(&state, can_change).await {
        Ok(answer) => answer_with(ContentChanged { recorded, answer }),
        Err(error) => refused(&error),
    }
}

async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<ContentSave>, JsonRejection>,
) -> Response {
    changed(
        state,
        headers,
        body,
        "the item and the one it changes ({\"item\": {…}, \"was\": null})",
        |state, site, by, input| async move {
            Content::of(&state)
                .save(&site, &by, &input, web::now())
                .await
        },
    )
    .await
}

async fn publish(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<ContentPublish>, JsonRejection>,
) -> Response {
    changed(
        state,
        headers,
        body,
        "the item and when ({\"section\": \"blog\", \"slug\": \"…\", \"at\": null})",
        |state, site, by, input| async move {
            Content::of(&state)
                .publish(&site, &by, &input, web::now())
                .await
        },
    )
    .await
}

async fn unpublish(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<ContentRef>, JsonRejection>,
) -> Response {
    changed(
        state,
        headers,
        body,
        "the item ({\"section\": \"blog\", \"slug\": \"…\"})",
        |state, site, by, input| async move {
            Content::of(&state)
                .unpublish(&site, &by, &input, web::now())
                .await
        },
    )
    .await
}

async fn delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<ContentRef>, JsonRejection>,
) -> Response {
    changed(
        state,
        headers,
        body,
        "the item ({\"section\": \"blog\", \"slug\": \"…\"})",
        |state, site, by, input| async move {
            Content::of(&state)
                .delete(&site, &by, &input, web::now())
                .await
        },
    )
    .await
}

async fn restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<ContentRef>, JsonRejection>,
) -> Response {
    changed(
        state,
        headers,
        body,
        "the item ({\"section\": \"blog\", \"slug\": \"…\"})",
        |state, site, by, input| async move {
            Content::of(&state)
                .restore(&site, &by, &input, web::now())
                .await
        },
    )
    .await
}
