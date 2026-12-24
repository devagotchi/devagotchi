//! The hub's public pages: what the site's product is and how to connect an AI (`/docs`), who it
//! is for and what it does (`/about`), the privacy policy, the terms and where to get help. They
//! are what the AI directories link to (Claude's Connectors Directory, OpenAI's plugin
//! directory), so they describe this hub as it runs, never planned behavior. The Talk to an
//! expert page (`/expert`, `expert.rs`) is drawn here too, its form after its words. Their words are the site's (`content/*.md`,
//! `site/markdown.rs`); no sign-in, no script. A page's `::: analytics` blocks show only
//! where this hub counts visits (`crate::analytics`), `::: no-analytics` ones elsewhere,
//! with `{retention_days}` its `analytics.retention_days`.

use axum::{extract::State, http::StatusCode, response::Response};

use crate::web::pages;
use crate::{
    AppState,
    site::{Ctx, discovery},
};

/// The page `name` of the site, drawn for this hub: its own MCP address, and the copy for
/// the way it signs people in.
fn page(state: &AppState, name: &str) -> Response {
    drawn(state, name, StatusCode::OK, "")
}

/// The page `name`, answering `status`, with `more` (a form, an answer) after its words.
pub(crate) fn drawn(state: &AppState, name: &str, status: StatusCode, more: &str) -> Response {
    let site = state.hub.config.site();
    let Some(page) = site.pages.get(name) else {
        return pages::message(
            StatusCode::NOT_FOUND,
            "Not found",
            "There is no such page.",
            None,
        );
    };
    let ctx = Ctx::new(&site)
        .with("mcp", state.hub.config.mcp_endpoint())
        .with("updated", page.updated.clone())
        .with(
            "retention_days",
            state.hub.config.live().retention_days.to_string(),
        );
    let body = page.render(&ctx, &[kind(state), switch(state)]);
    let title = ctx.plain(&page.title);
    let head = discovery::head(
        &site,
        &state.hub.config.public_url,
        &discovery::Meta {
            path: &format!("/{name}"),
            title: &title,
            description: &ctx.plain(&page.description),
            noindex: false,
            json_ld: Vec::new(),
        },
    );
    pages::public(
        status,
        &title,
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
        crate::config::AuthConfig::Nomen { .. }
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
    page(&state, "docs")
}

pub async fn privacy(State(state): State<AppState>) -> Response {
    page(&state, "privacy")
}

pub async fn terms(State(state): State<AppState>) -> Response {
    page(&state, "terms")
}

pub async fn support(State(state): State<AppState>) -> Response {
    page(&state, "support")
}

/// `/about`: who the product is for and what it does today, in the site's words.
pub async fn about(State(state): State<AppState>) -> Response {
    page(&state, "about")
}
