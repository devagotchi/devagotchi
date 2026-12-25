//! The site's public pages as the hub serves them: the landing page (`/`, `landing`), the
//! pages the AI directories link to (`/docs`, `/about`, `/privacy`, `/terms`, `/support`,
//! `public`), the Talk to an expert page and its form (`/expert`, `expert`),
//! what search engines and AI agents read (`/llms.txt`, `/llms-full.txt`, `/robots.txt`,
//! `/sitemap.xml`, `discovery`) and the site's files under `/assets/` (`media`). Their words
//! and files are the site's (`crate::site`). The site's content (`/blog`, `/guides`, `/help`, …)
//! is mounted here too, from `crate::site::content`.

use axum::{Router, routing::get};

use crate::AppState;

pub(crate) mod discovery;
pub(crate) mod expert;
pub(crate) mod landing;
pub(crate) mod media;
pub(crate) mod public;

#[cfg(test)]
pub(crate) mod tests;

/// The public pages, what search engines and AI agents read, and the site's files.
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/assets/landing.js", get(landing::script))
        .route("/docs", get(public::docs))
        .route("/privacy", get(public::privacy))
        .route("/terms", get(public::terms))
        .route("/support", get(public::support))
        .route("/about", get(public::about))
        .route("/expert", get(expert::page).post(expert::ask))
        .route("/llms.txt", get(discovery::llms))
        .route("/llms-full.txt", get(discovery::llms_full))
        .route("/robots.txt", get(discovery::robots))
        .route("/sitemap.xml", get(discovery::sitemap))
        .route("/.well-known/devagotchi.json", get(discovery::hub_card))
        // The site's own files: its logo, icon, pictures and fonts.
        .route("/assets/{file}", get(media::asset))
        // The site's knowledge, as JSON for the UI's help (`knowledge/`).
        .merge(crate::ui::knowledge::http::routes())
        // The site's posts, guides, videos, changelog and help: their pages, the feed, and the
        // typed API Cloud Admin writes them with (`content/`).
        .merge(crate::site::content::web::routes())
        .merge(crate::site::content::http::routes())
        // The typed API Cloud Admin › Site sets the pages' search words with (`site::manage`).
        .merge(crate::site::manage::http::routes())
}
