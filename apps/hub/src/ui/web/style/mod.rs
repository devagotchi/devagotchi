//! The hub's stylesheet after its tokens, in cascade order. `site/style.rs` serves one sheet:
//! the layer order (`@layer reset, tokens, base, components, pages`), the tokens in `tokens`,
//! `web/hub.css` and `site/web/landing/landing.css` in `base`, then the sheets listed here.
//!
//! - [`css`]: `/assets/hub.css`, the site's sheet, revalidated on every use.
//! - [`PRIMITIVES`]: the layout primitives every page composes (`stack`, `cluster`,
//!   `auto-grid`, `sidebar`, `switcher`, `query`), in `@layer components`.
//! - [`PAGES`]: each page's own sheet, kept beside its Rust and scoped to that page
//!   (`@layer pages { [data-page="<page>"] … }`). A page's markup carries `data-page`.
//!
//! Sizes come from the fluid scales in `tokens.json`: `--step-*` for type and `--space-*` for
//! spacing, each a `clamp()` between a 360px phone and a 1240px desktop. So a page has no
//! viewport breakpoint of its own; where a component, not the page, decides its layout, it
//! uses a container query. `tests.rs` holds these rules.

use axum::{
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::AppState;

/// The site's stylesheet. Revalidated on every use (a `304` while it is the same), so a
/// site read again restyles every page at once.
pub(crate) async fn css(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let site = state.hub.config.site();
    let etag = site.stylesheet_etag();
    let current = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.split(',').any(|tag| tag.trim() == etag));
    let mut response = if current {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        site.stylesheet().to_string().into_response()
    };
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/css; charset=utf-8"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    if let Ok(value) = HeaderValue::from_str(etag) {
        headers.insert(header::ETAG, value);
    }
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// The layout primitives, `@layer components`.
pub(crate) const PRIMITIVES: &str = include_str!("primitives.css");

/// Each page's sheet, by the `data-page` it is scoped to.
pub(crate) const PAGES: [(&str, &str); 4] = [
    ("board", include_str!("../../../agenticff/web/board.css")),
    (
        "board-configuration",
        include_str!("../../../agenticff/web/configuration/page.css"),
    ),
    ("ticket", include_str!("../../../agenticff/web/ticket.css")),
    (
        "approvals",
        include_str!("../../../agenticff/web/approvals/page.css"),
    ),
];

#[cfg(test)]
mod tests;
