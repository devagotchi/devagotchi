//! The hub's public pages: what the site's product is and how to connect an AI (`/docs`), who it
//! is for and what it does (`/about`), the privacy policy, the terms and where to get help. They
//! are what the AI directories link to (Claude's Connectors Directory, OpenAI's plugin
//! directory), so they describe this hub as it runs, never planned behavior. The Talk to an
//! expert page (`/expert`, `expert.rs`) is drawn here too, its form after its words. Their words are the site's (`content/*.md`,
//! `site/markdown.rs`); no sign-in, no script. A page's `::: analytics` blocks show only
//! where this hub counts visits (`crate::analytics`), `::: no-analytics` ones elsewhere,
//! with `{retention_days}` its `analytics.retention_days`. Each page's head carries what staff set
//! for it in Cloud Admin › Site (`site::manage`) over its own words.

use axum::{extract::State, http::StatusCode, response::Response};

use crate::site::manage::model::{Edits, SitePage};
use crate::site::manage::service::{Manage, meta};
use crate::site::web::landing::Door;
use crate::ui::web::pages;
use crate::{
    AppState,
    site::{Ctx, Site, discovery},
};

/// What staff set for the site's search presence, or the page that says the hub could not read it.
pub(crate) async fn edits(state: &AppState) -> Result<Edits, Response> {
    Manage::of(state).edits().await.map_err(|error| {
        tracing::error!(target: "hub", "site: {}", error.message);
        store_away()
    })
}

/// A public page while the hub cannot read its store, as the content's pages say it.
pub(crate) fn store_away() -> Response {
    pages::message(
        StatusCode::SERVICE_UNAVAILABLE,
        "Unavailable",
        "The hub could not read its store just now. Try again in a minute.",
        None,
    )
}

/// `/` for a stranger, as `front` shows it, with what staff set for it.
pub(crate) async fn landing(state: &AppState, front: pages::Front, door: &Door) -> Response {
    let config = &state.hub.config;
    match edits(state).await {
        Ok(edits) => pages::home(
            front,
            door,
            &config.public_url,
            &config.mcp_endpoint(),
            &edits,
        ),
        Err(page) => page,
    }
}

/// The landing page's head for `front` (its own title `title`, the product's description), with
/// what staff set for it: its JSON-LD, and the search engines' verification tags, which only the
/// landing page carries.
pub(crate) fn landing_meta(
    site: &Site,
    front: pages::Front,
    title: &str,
    public_url: &str,
    mcp: &str,
    edits: &Edits,
) -> discovery::Meta {
    let own = meta(site, SitePage::Landing, title, "", edits);
    discovery::Meta {
        // A hub nobody owns yet is not one to find.
        noindex: own.noindex || front == pages::Front::Unclaimed,
        verify: edits.verification(),
        json_ld: discovery::landing_json_ld(site, front, public_url, mcp),
        ..own
    }
}

/// The page `name` of the site, drawn for this hub: its own MCP address, and the copy for
/// the way it signs people in.
async fn page(state: &AppState, name: &str) -> Response {
    match edits(state).await {
        Ok(edits) => drawn(state, name, StatusCode::OK, "", &edits),
        Err(page) => page,
    }
}

/// The context the page `name` is drawn in on this hub.
fn ctx_of<'a>(state: &AppState, site: &'a Site, page: &crate::site::Page) -> Ctx<'a> {
    Ctx::new(site)
        .with("mcp", state.hub.config.mcp_endpoint())
        .with("updated", page.updated.clone())
        .with(
            "retention_days",
            state.hub.config.live().retention_days.to_string(),
        )
}

/// The page `name`'s own words for search: its title and its description, as it is drawn.
fn own_words(state: &AppState, site: &Site, name: &str) -> Option<(String, String)> {
    let page = site.pages.get(name)?;
    let ctx = ctx_of(state, site, page);
    Some((ctx.plain(&page.title), ctx.plain(&page.description)))
}

/// The page `name`'s head as served, with what staff set for it.
pub(crate) fn meta_of(
    state: &AppState,
    site: &Site,
    name: &str,
    edits: &Edits,
) -> Option<discovery::Meta> {
    let (title, description) = own_words(state, site, name)?;
    let page = SitePage::of_site_page(name)?;
    Some(meta(site, page, &title, &description, edits))
}

/// The page `name`, answering `status`, with `more` (a form, an answer) after its words.
pub(crate) fn drawn(
    state: &AppState,
    name: &str,
    status: StatusCode,
    more: &str,
    edits: &Edits,
) -> Response {
    let site = state.hub.config.site();
    let (Some(page), Some(meta)) = (site.pages.get(name), meta_of(state, &site, name, edits))
    else {
        return pages::message(
            StatusCode::NOT_FOUND,
            "Not found",
            "There is no such page.",
            None,
        );
    };
    let ctx = ctx_of(state, &site, page);
    let body = page.render(&ctx, &[kind(state), switch(state)]);
    let head = discovery::head(&site, &state.hub.config.public_url, &meta);
    pages::public(
        status,
        &meta.title,
        &format!(
            "{body}{more}<p class=\"meta\">{}</p>",
            ctx.inline(&site.messages.page_footer)
        ),
        &head,
    )
}

/// Which of a page's `::: …` blocks this hub shows.
pub(crate) fn kind(state: &AppState) -> &'static str {
    if state.passkeys.is_some() {
        if state.hub.config.hosting().is_hosted() {
            "hosted"
        } else {
            "passkeys"
        }
    } else if matches!(
        state.hub.config.auth,
        crate::engine::config::AuthConfig::Nomen { .. }
    ) {
        "nomen"
    } else {
        "other"
    }
}

/// Whether this hub counts visits: which of a page's `::: analytics` and
/// `::: no-analytics` blocks it shows.
pub(crate) fn switch(state: &AppState) -> &'static str {
    if state.hub.analytics.is_some() {
        "analytics"
    } else {
        "no-analytics"
    }
}

/// `/docs`: what the product is and how to connect an AI to this hub, at this hub's own
/// address and with the sign-in it runs.
pub async fn docs(State(state): State<AppState>) -> Response {
    page(&state, "docs").await
}

pub async fn privacy(State(state): State<AppState>) -> Response {
    page(&state, "privacy").await
}

pub async fn terms(State(state): State<AppState>) -> Response {
    page(&state, "terms").await
}

pub async fn support(State(state): State<AppState>) -> Response {
    page(&state, "support").await
}

/// `/about`: who the product is for and what it does today, in the site's words.
pub async fn about(State(state): State<AppState>) -> Response {
    page(&state, "about").await
}
