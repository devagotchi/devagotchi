//! The content as the site serves it, for people and search engines alike: each section's index
//! (`/blog`, `/guides`, `/videos`, `/changelog`, `/help`), one page per item
//! (`/<section>/<slug>`), a page per tag (`/tags/<tag>`), the Atom feed (`/feed.xml`) and the
//! player's script (`/assets/content.js`). Only what is live is served: a draft, a removed item or
//! one scheduled for later answers 404 like any page that is not there. No sign-in, no cookie;
//! the pages' Content-Security-Policy opens YouTube's privacy-enhanced player only on a page that
//! plays one (`web::pages::content`).
//!
//! These routes are mounted with the site's other public pages (`site::web::routes`). On a hub
//! whose product has hosts of its own, `web::hosts` decides which host answers them.

use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};

use super::schema::model::Section;
use super::service::{Content, Entry};
use crate::AppState;
use crate::site::discovery::{Meta, whole_title};
use crate::site::manage::model::{Edits, SitePage};
use crate::site::{Ctx, Site};

pub mod feed;
pub mod head;
pub mod markdown;
pub mod pages;

/// The content's public routes.
pub(crate) fn routes() -> Router<AppState> {
    let mut router = Router::new()
        .route("/feed.xml", get(feed_xml))
        .route("/tags/{tag}", get(tag_page))
        .route("/assets/content.js", get(script));
    for section in Section::ALL {
        router = router
            .route(
                &format!("/{}", section.as_str()),
                get(move |State(state): State<AppState>| async move {
                    index_page(&state, section).await
                }),
            )
            .route(
                &format!("/{}/{{slug}}", section.as_str()),
                get(
                    move |State(state): State<AppState>, Path(slug): Path<String>| async move {
                        item_page(&state, section, &slug).await
                    },
                ),
            );
    }
    router
}

pub fn now() -> i64 {
    i64::try_from(crate::engine::system::now_secs()).unwrap_or(i64::MAX)
}

/// What the site serves now, or the page that says the hub could not read it.
pub async fn served(state: &AppState) -> Result<Vec<Entry>, Response> {
    let site = state.hub.config.site();
    Content::of(state)
        .served(&site, now())
        .await
        .map_err(|error| {
            tracing::error!(target: "hub", "content: {}", error.message);
            crate::ui::web::pages::message(
                StatusCode::SERVICE_UNAVAILABLE,
                "Unavailable",
                "The hub could not read its store just now. Try again in a minute.",
                None,
            )
        })
}

fn not_found() -> Response {
    crate::ui::web::pages::message(
        StatusCode::NOT_FOUND,
        "Not found",
        "There is no such page.",
        None,
    )
}

/// A section's index's own words for search: its title and its description (`content/sections.json`).
pub fn index_words(site: &Site, section: Section) -> (String, String) {
    let ctx = Ctx::new(site);
    let words = site.sections.section(section);
    (ctx.plain(&words.title), ctx.plain(&words.description))
}

/// A section's index's head as served, with what staff set for it (Cloud Admin › Site): its words,
/// and the head as written.
pub fn index_head(
    site: &Site,
    public_url: &str,
    section: Section,
    edits: &Edits,
) -> (Meta, String) {
    let (title, description) = index_words(site, section);
    let page = SitePage::of_section(section);
    let meta = crate::site::manage::service::meta(site, page, &title, &description, edits);
    let card = head::Card {
        path: &meta.path,
        title: &meta.title,
        description: &meta.description,
        noindex: meta.noindex,
        image: meta.image.as_deref(),
        entry: None,
        json_ld: meta.json_ld.clone(),
    };
    let head = head::head(site, public_url, &card);
    (meta, head)
}

async fn index_page(state: &AppState, section: Section) -> Response {
    let served = match served(state).await {
        Ok(served) => served,
        Err(page) => return page,
    };
    let edits = match crate::site::web::public::edits(state).await {
        Ok(edits) => edits,
        Err(page) => return page,
    };
    let site = state.hub.config.site();
    let (meta, head) = index_head(&site, &state.hub.config.public_url, section, &edits);
    let body = pages::index(&site, section, &served);
    crate::ui::web::pages::content(StatusCode::OK, &meta.title, &body, &head, false, false)
}

async fn item_page(state: &AppState, section: Section, slug: &str) -> Response {
    let served = match served(state).await {
        Ok(served) => served,
        Err(page) => return page,
    };
    let Some(entry) = served
        .iter()
        .find(|entry| entry.section() == section && entry.item.slug == slug)
    else {
        return not_found();
    };
    let site = state.hub.config.site();
    let ctx = Ctx::new(&site);
    let public_url = &state.hub.config.public_url;
    let title = whole_title(&site, &ctx.plain(&entry.item.title));
    let description = ctx.plain(&entry.item.description);
    let path = format!("/{}/{slug}", section.as_str());
    let card = head::Card {
        path: &path,
        title: &title,
        description: &description,
        noindex: false,
        image: None,
        entry: Some(entry),
        json_ld: head::json_ld(&site, public_url, entry),
    };
    let head = head::head(&site, public_url, &card);
    let (body, plays) = pages::item(&site, entry, &served);
    crate::ui::web::pages::content(
        StatusCode::OK,
        &title,
        &body,
        &head,
        plays.youtube,
        plays.file,
    )
}

async fn tag_page(State(state): State<AppState>, Path(tag): Path<String>) -> Response {
    let served = match served(&state).await {
        Ok(served) => served,
        Err(page) => return page,
    };
    if !served.iter().any(|entry| entry.item.tags.contains(&tag)) {
        return not_found();
    }
    let site = state.hub.config.site();
    let title = Ctx::new(&site)
        .with("tag", tag.clone())
        .plain(&site.sections.tag_title);
    let title = whole_title(&site, &title);
    let description = Ctx::new(&site)
        .with("tag", tag.clone())
        .plain(&site.sections.tag_description);
    let path = format!("/tags/{tag}");
    let card = head::Card {
        path: &path,
        title: &title,
        description: &description,
        noindex: false,
        image: None,
        entry: None,
        json_ld: Vec::new(),
    };
    let head = head::head(&site, &state.hub.config.public_url, &card);
    let body = pages::tag(&site, &tag, &served);
    crate::ui::web::pages::content(StatusCode::OK, &title, &body, &head, false, false)
}

async fn feed_xml(State(state): State<AppState>) -> Response {
    let served = match served(&state).await {
        Ok(served) => served,
        Err(page) => return page,
    };
    let site = state.hub.config.site();
    let mut response = feed::atom(&site, &state.hub.config.public_url, &served).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/atom+xml; charset=utf-8"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// `/assets/content.js`: the player's script, the hub's own.
async fn script() -> Response {
    let mut response = include_str!("content.js").into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/javascript; charset=utf-8"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// Every content page the site's own items and words make, drawn once with a checking context:
/// what does not draw, as `<file>: <what>`.
pub fn check(site: &Site) -> Vec<String> {
    let mut errors = Vec::new();
    let check = |what: &str, text: &str, errors: &mut Vec<String>| {
        let ctx = Ctx::checking(site)
            .with("author", "a")
            .with("date", "2026-01-01")
            .with("tag", "t")
            .with("n", "1")
            .with("minutes", "1")
            .with("start", "0:00")
            .with("end", "0:01")
            .with("release", "1.0.0");
        ctx.inline(text);
        errors.extend(ctx.errors().into_iter().map(|e| format!("{what}: {e}")));
    };
    let words = &site.sections;
    for text in [
        &words.nav,
        &words.by,
        &words.published,
        &words.updated,
        &words.tags,
        &words.tag_title,
        &words.tag_description,
        &words.steps,
        &words.step,
        &words.minutes,
        &words.play,
        &words.play_note,
        &words.watch_step,
        &words.in_video,
        &words.release,
        &words.contents,
        &words.feed,
        &words.other,
    ] {
        check("content/sections.json", text, &mut errors);
    }
    for section in Section::ALL {
        let each = words.section(section);
        for text in [&each.title, &each.description, &each.empty] {
            check("content/sections.json", text, &mut errors);
        }
    }
    for seed in &site.content {
        let item = &seed.item;
        for text in [&item.title, &item.description, &item.author] {
            check(&seed.file, text, &mut errors);
        }
        for step in &item.steps {
            check(&seed.file, &step.title, &mut errors);
            check(&seed.file, &step.text, &mut errors);
        }
        let ctx = Ctx::checking(site);
        markdown::render(&ctx, &item.body);
        errors.extend(
            ctx.errors()
                .into_iter()
                .map(|e| format!("{}: body: {e}", seed.file)),
        );
    }
    errors
}
