//! Cloud Admin › Site's typed endpoints (`.ai/engine/patterns/api.md`): read with `content:read`,
//! changed with `content:manage` (`crate::identity::authz`), from this hub's own pages. Who asks comes from
//! the session (G8): the owner, or staff whose roles include the permission; anyone else gets
//! `not_found`. Each change is audited as it is made (`super::service`).
//!
//! - [`SITE_PAGES_LIST`]: every public page with its search words, the site's own and as served.
//! - [`SITE_PAGE_SAVE`], [`SITE_PAGE_RESTORE`]: a page's words kept, or the site's own again.
//! - [`SITE_SEARCH_GET`]: the sitemap's pages, the robots rules and each page's structured data,
//!   as the hub serves them now, and the search engines' verification codes.
//! - [`SITE_VERIFICATION_SET`]: the verification codes.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, BridgeResult, Endpoint, HttpMethod};

use super::check::service::{absent, check};
use super::model::{
    DESCRIPTION_MAX, Edits, PAGES_PATH, PageCheck, PageWords, SEARCH_PATH, SitePage,
    SitePageChanged, SitePageRef, SitePageRow, SitePageSave, SitePagesAnswer, SitePicture,
    SiteSearchAnswer, SiteSearchChanged, SiteVerification, SiteVerificationSet, TITLE_MAX,
};
use super::service::Manage;
use crate::AppState;
use crate::identity::authz::http::{allowed, can, refuse};
use crate::identity::authz::model::Permission;
use crate::site::discovery::{self, Meta, robots_txt, site_base};
use crate::site::web::{landing::Door, public};
use crate::site::{Site, web::discovery::sitemap_lines};
use crate::ui::web::pages::Front;

/// An AI writes the site's search words for the operator only once the tools for it exist.
const LATER: Ai = Ai::Later(
    "poam.md 71: an AI writing the site's search words for the operator comes after Cloud Admin › Site's screens",
);

const READS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "issuer_unavailable",
];

const PAGE_CHANGES: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "title_too_long",
    "description_too_long",
    "unknown_picture",
    "nothing_to_restore",
    "not_stored",
    "issuer_unavailable",
];

const SEARCH_CHANGES: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "invalid_code",
    "not_stored",
    "issuer_unavailable",
];

const fn endpoint(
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

/// `site_pages_list`: every public page's search words. `content:read`.
pub const SITE_PAGES_LIST: Endpoint = endpoint(
    "site_pages_list",
    HttpMethod::Get,
    "/api/v1/site/pages",
    None,
    "SitePagesAnswer",
    READS,
);
/// `site_page_save`: a page's search words kept. `content:manage`.
pub const SITE_PAGE_SAVE: Endpoint = endpoint(
    "site_page_save",
    HttpMethod::Post,
    "/api/v1/site/pages/save",
    Some("SitePageSave"),
    "SitePageChanged",
    PAGE_CHANGES,
);
/// `site_page_restore`: a page back to the site's own words. `content:manage`.
pub const SITE_PAGE_RESTORE: Endpoint = endpoint(
    "site_page_restore",
    HttpMethod::Post,
    "/api/v1/site/pages/restore",
    Some("SitePageRef"),
    "SitePageChanged",
    PAGE_CHANGES,
);
/// `site_search_get`: what search engines read of the site now. `content:read`.
pub const SITE_SEARCH_GET: Endpoint = endpoint(
    "site_search_get",
    HttpMethod::Get,
    "/api/v1/site/search",
    None,
    "SiteSearchAnswer",
    READS,
);
/// `site_verification_set`: the search engines' verification codes. `content:manage`.
pub const SITE_VERIFICATION_SET: Endpoint = endpoint(
    "site_verification_set",
    HttpMethod::Post,
    "/api/v1/site/search/verification",
    Some("SiteVerificationSet"),
    "SiteSearchChanged",
    SEARCH_CHANGES,
);

/// Every endpoint of Cloud Admin › Site, for the API's list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[
    SITE_PAGES_LIST,
    SITE_PAGE_SAVE,
    SITE_PAGE_RESTORE,
    SITE_SEARCH_GET,
    SITE_VERIFICATION_SET,
];

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(SITE_PAGES_LIST.path, get(pages_list))
        .route(SITE_PAGE_SAVE.path, post(page_save))
        .route(SITE_PAGE_RESTORE.path, post(page_restore))
        .route(SITE_SEARCH_GET.path, get(search_get))
        .route(SITE_VERIFICATION_SET.path, post(verification_set))
}

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// A refusal of the service's, at the status it means, leading back to `next`.
fn refused(error: &BridgeError, next: &str) -> Response {
    let status = match error.code.as_str() {
        "invalid_request"
        | "title_too_long"
        | "description_too_long"
        | "unknown_picture"
        | "invalid_code" => StatusCode::BAD_REQUEST,
        "nothing_to_restore" | "not_stored" => StatusCode::CONFLICT,
        _ => {
            tracing::error!(target: "hub", code = %error.code, "site: {}", error.message);
            return refuse(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not reach its store just now. Nothing was changed; try again in a minute.",
                next,
            );
        }
    };
    refuse(status, &error.code, &error.message, next)
}

fn invalid(rejection: &JsonRejection, next: &str) -> Response {
    let why = format!("{} Nothing was changed.", rejection.body_text());
    refused(&BridgeError::new("invalid_request", why), next)
}

fn now() -> i64 {
    crate::site::content::web::now()
}

/// A change comes from this hub's own page only, as Content's do: its `Origin` one of the hub's.
fn from_this_hub(state: &AppState, headers: &HeaderMap, next: &str) -> Result<(), Response> {
    if crate::ui::web::from_this_hub(headers, &state.hub.config) {
        return Ok(());
    }
    Err(refuse(
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
        "Open Cloud Admin › Site on this hub itself; nothing was changed.",
        next,
    ))
}

/// The front a stranger sees on this hub's `/`, now that it is claimed: what its head is checked as.
fn front_of(state: &AppState) -> Front {
    if state.hub.config.hosting().takes_strangers() {
        Front::Hosted
    } else {
        Front::Passkeys
    }
}

/// A page as the hub serves it: its head's words, and its head as written.
struct Served {
    meta: Meta,
    head: String,
}

/// `page` as served with `edits`, by the same functions its route draws it with; none for a page
/// this site does not have.
fn served(state: &AppState, site: &Site, page: SitePage, edits: &Edits) -> Option<Served> {
    let config = &state.hub.config;
    let url = &config.public_url;
    let meta = if page == SitePage::Landing {
        let (mcp, door, front) = (config.mcp_endpoint(), Door::of(state), front_of(state));
        let (title, _) = crate::site::web::landing::page(&front, &door, url, &mcp);
        public::landing_meta(site, front, &title, url, &mcp, edits)
    } else if let Some(section) = page.section() {
        let (meta, head) = crate::site::content::web::index_head(site, url, section, edits);
        return Some(Served { meta, head });
    } else {
        public::meta_of(state, site, page.as_str(), edits)?
    };
    let head = discovery::head(site, url, &meta);
    Some(Served { meta, head })
}

/// The page words of `meta`, the product's description where it has none of its own.
fn words_of(site: &Site, meta: &Meta) -> PageWords {
    let preview = site.info.assets.preview.clone();
    PageWords {
        title: meta.title.clone(),
        description: if meta.description.is_empty() {
            site.info.product.description.clone()
        } else {
            meta.description.clone()
        },
        image: meta
            .image
            .clone()
            .filter(|name| site.assets.contains_key(name))
            .or(preview.filter(|name| site.assets.contains_key(name))),
    }
}

/// Every public page with its words, for `can_change`.
async fn pages_answer(state: &AppState, can_change: bool) -> BridgeResult<SitePagesAnswer> {
    let site = state.hub.config.site();
    let edits = Manage::of(state).edits().await?;
    let none = Edits::default();
    let base = site_base(&site, &state.hub.config.public_url);
    let mut pages = Vec::new();
    for page in SitePage::ALL {
        let (Some(now), Some(own)) = (
            served(state, &site, page, &edits),
            served(state, &site, page, &none),
        ) else {
            continue;
        };
        let (now, own) = (now.meta, own.meta);
        let edit = edits.page(page).cloned();
        let changed_by_name = match (&edit, &state.passkeys) {
            (Some(edit), Some(hub)) => Some(match hub.accounts().get(&edit.changed_by).await {
                Ok(Some(account)) if !account.name.is_empty() => account.name,
                _ => edit.changed_by.clone(),
            }),
            _ => None,
        };
        pages.push(SitePageRow {
            page,
            url: format!("{base}{}", page.path()),
            own: words_of(&site, &own),
            served: words_of(&site, &now),
            indexed: edits.indexed(page),
            edit,
            changed_by_name,
        });
    }
    let pictures = crate::site::content::seed::service::files(&site)
        .pictures
        .into_iter()
        .filter_map(|name| {
            let url = site.assets.get(&name)?.url();
            Some(SitePicture { name, url })
        })
        .collect();
    Ok(SitePagesAnswer {
        pages,
        pictures,
        name: site.name().to_string(),
        site: base,
        title_max: TITLE_MAX as u32,
        description_max: DESCRIPTION_MAX as u32,
        can_change,
    })
}

/// What search engines read of the site now, for `can_change`.
async fn search_answer(state: &AppState, can_change: bool) -> BridgeResult<SiteSearchAnswer> {
    let site = state.hub.config.site();
    let edits = Manage::of(state).edits().await?;
    let base = site_base(&site, &state.hub.config.public_url);
    let sitemap = sitemap_lines(state, &edits).await?;
    let mut checks = Vec::new();
    for page in SitePage::ALL {
        let Some(shown) = served(state, &site, page, &edits) else {
            continue;
        };
        let checked = check(&shown.head);
        let expected: &[&str] = if page == SitePage::Landing {
            &["WebSite", "Organization"]
        } else {
            &[]
        };
        let missing_types = absent(&checked.found, expected);
        let passed = missing_types.is_empty()
            && checked.unreadable.is_empty()
            && checked.found.iter().all(|data| data.missing.is_empty());
        checks.push(PageCheck {
            page,
            url: format!("{base}{}", page.path()),
            found: checked.found,
            absent: missing_types,
            unreadable: checked.unreadable,
            passed,
        });
    }
    Ok(SiteSearchAnswer {
        sitemap,
        sitemap_url: format!("{base}/sitemap.xml"),
        robots: robots_txt(&site, &base),
        robots_url: format!("{base}/robots.txt"),
        verification: SiteVerification {
            google: edits.google,
            bing: edits.bing,
        },
        checks,
        site: base,
        can_change,
    })
}

/// [`SITE_PAGES_LIST`].
async fn pages_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match allowed(&state, &headers, Permission::ContentRead).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let can_change = can(&state, &me.id, Permission::ContentManage);
    match pages_answer(&state, can_change).await {
        Ok(found) => answer(found),
        Err(error) => refused(&error, PAGES_PATH),
    }
}

/// [`SITE_PAGE_SAVE`].
async fn page_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<SitePageSave>, JsonRejection>,
) -> Response {
    if let Err(refusal) = from_this_hub(&state, &headers, PAGES_PATH) {
        return refusal;
    }
    let me = match allowed(&state, &headers, Permission::ContentManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match body {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection, PAGES_PATH),
    };
    let site = state.hub.config.site();
    let recorded = match Manage::of(&state).save(&site, &me.id, &input, now()).await {
        Ok(recorded) => recorded,
        Err(error) => return refused(&error, PAGES_PATH),
    };
    match pages_answer(&state, true).await {
        Ok(found) => answer(SitePageChanged {
            recorded,
            answer: found,
        }),
        Err(error) => refused(&error, PAGES_PATH),
    }
}

/// [`SITE_PAGE_RESTORE`].
async fn page_restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<SitePageRef>, JsonRejection>,
) -> Response {
    if let Err(refusal) = from_this_hub(&state, &headers, PAGES_PATH) {
        return refusal;
    }
    let me = match allowed(&state, &headers, Permission::ContentManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match body {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection, PAGES_PATH),
    };
    let recorded = match Manage::of(&state).restore(&me.id, input.page, now()).await {
        Ok(recorded) => recorded,
        Err(error) => return refused(&error, PAGES_PATH),
    };
    match pages_answer(&state, true).await {
        Ok(found) => answer(SitePageChanged {
            recorded,
            answer: found,
        }),
        Err(error) => refused(&error, PAGES_PATH),
    }
}

/// [`SITE_SEARCH_GET`].
async fn search_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match allowed(&state, &headers, Permission::ContentRead).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let can_change = can(&state, &me.id, Permission::ContentManage);
    match search_answer(&state, can_change).await {
        Ok(found) => answer(found),
        Err(error) => refused(&error, SEARCH_PATH),
    }
}

/// [`SITE_VERIFICATION_SET`].
async fn verification_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<SiteVerificationSet>, JsonRejection>,
) -> Response {
    if let Err(refusal) = from_this_hub(&state, &headers, SEARCH_PATH) {
        return refusal;
    }
    let me = match allowed(&state, &headers, Permission::ContentManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match body {
        Ok(input) => input,
        Err(rejection) => return invalid(&rejection, SEARCH_PATH),
    };
    let recorded = match Manage::of(&state).verify(&me.id, &input, now()).await {
        Ok(recorded) => recorded,
        Err(error) => return refused(&error, SEARCH_PATH),
    };
    match search_answer(&state, true).await {
        Ok(found) => answer(SiteSearchChanged {
            recorded,
            answer: found,
        }),
        Err(error) => refused(&error, SEARCH_PATH),
    }
}
