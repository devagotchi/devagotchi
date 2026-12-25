//! What Cloud Admin's editor asks besides the items: `content_preview` (an item drawn as its page
//! would be, with every problem, the body's markup included; it changes nothing) and
//! `content_video_props` (a how-to's steps, their words without markup, for the video
//! composition). Read with `content:read` from this hub's own pages.

use axum::{
    Json, Router,
    extract::{Query, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::{get, post},
};
use devagotchi_contracts::{BridgeError, Endpoint, HttpMethod};

use super::model::{ContentDraft, ContentPreview, SECONDS_PER_STEP, VideoProps, VideoStep};
use crate::AppState;
use crate::identity::authz::model::Permission;
use crate::site::Ctx;
use crate::site::content::http::{
    CHANGES, answer_with, endpoint, invalid, person, refuse, refused,
};
use crate::site::content::model::{CONTENT_PATH, ContentRef, Origin};
use crate::site::content::schema::model::{Kind, Problem, Status};
use crate::site::content::schema::service::problems;
use crate::site::content::service::{Content, Entry};
use crate::site::content::web;
use crate::site::discovery::{site_base, words};

/// `content_video_props`: a how-to's steps for the video composition (`apps/turnkey-video`).
pub const CONTENT_VIDEO_PROPS: Endpoint = endpoint(
    "content_video_props",
    HttpMethod::Get,
    "/api/v1/content/video-props",
    Some("ContentRef"),
    "VideoProps",
    CHANGES,
);

/// `content_preview`: an item drawn as its page would be, with its problems. Changes nothing.
pub const CONTENT_PREVIEW: Endpoint = endpoint(
    "content_preview",
    HttpMethod::Post,
    "/api/v1/content/preview",
    Some("ContentDraft"),
    "ContentPreview",
    CHANGES,
);

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(CONTENT_PREVIEW.path, post(preview))
        .route(CONTENT_VIDEO_PROPS.path, get(video_props))
}

/// [`CONTENT_VIDEO_PROPS`]: a how-to's steps, their words without markup.
async fn video_props(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<ContentRef>, axum::extract::rejection::QueryRejection>,
) -> Response {
    if let Err(refusal) = person(&state, &headers, false, Permission::ContentRead).await {
        return refusal;
    }
    let Ok(Query(target)) = query else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Name the how-to: ?section=guides&slug=<its slug>.",
            CONTENT_PATH,
        );
    };
    let site = state.hub.config.site();
    let entries = match Content::of(&state).entries(&site).await {
        Ok(entries) => entries,
        Err(error) => return refused(&error),
    };
    let found = entries.iter().find(|entry| {
        entry.section() == target.section && entry.item.slug == target.slug && !entry.removed
    });
    let Some(entry) = found.filter(|entry| entry.item.kind == Kind::HowTo) else {
        return refused(&BridgeError::new(
            "item_not_found",
            format!(
                "There is no how-to {}/{}: a video is made from a how-to's steps.",
                target.section.as_str(),
                target.slug
            ),
        ));
    };
    let ctx = Ctx::new(&site);
    let item = &entry.item;
    answer_with(VideoProps {
        brand: site.name().to_string(),
        title: words(&ctx, &item.title),
        description: words(&ctx, &item.description),
        steps: item
            .steps
            .iter()
            .map(|step| VideoStep {
                title: words(&ctx, &step.title),
                text: words(&ctx, &step.text),
            })
            .collect(),
        seconds_per_step: SECONDS_PER_STEP,
        file: format!("out/{}.mp4", item.slug),
    })
}

/// [`CONTENT_PREVIEW`]: the item's page body and every problem, the body's markup included.
async fn preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<ContentDraft>, JsonRejection>,
) -> Response {
    if let Err(refusal) = person(&state, &headers, true, Permission::ContentRead).await {
        return refusal;
    }
    let ContentDraft { item } = match body {
        Ok(Json(input)) => input,
        Err(rejection) => {
            return invalid(
                &rejection,
                "the item as the form holds it ({\"item\": {…}})",
            );
        }
    };
    let site = state.hub.config.site();
    let mut found = problems(&item, &crate::site::content::seed::service::files(&site));
    let ctx = Ctx::checking(&site);
    web::markdown::render(&ctx, &item.body);
    found.extend(ctx.errors().into_iter().map(|message| Problem {
        field: "body".into(),
        message,
    }));
    let base = site_base(&site, &state.hub.config.public_url);
    let url = format!("{base}/{}/{}", item.kind.section().as_str(), item.slug);
    let entry = Entry {
        item,
        status: Status::Draft,
        publish_at: None,
        updated_at: web::now(),
        updated_by: None,
        origin: Origin::Hub,
        removed: false,
    };
    let (html, _) = web::pages::item(&site, &entry, &[]);
    answer_with(ContentPreview {
        problems: found,
        html,
        url,
    })
}
