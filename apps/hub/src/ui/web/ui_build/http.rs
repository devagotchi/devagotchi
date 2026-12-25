//! Answering for the UI's build: the router's fallback, so every path no route of the hub's
//! own answers comes here, and a path the build has no file for is a 404.

use axum::{
    extract::State,
    http::{HeaderValue, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};

use super::{File, HEAD_MARKER};
use crate::{AppState, site::discovery};

/// Where private pages live: behind sign-in, kept out of search results. `/account/` holds the
/// account's own screens (`/account/move-guest`), `/ops/` a person's devtools (`/ops/tokens`),
/// `/home` the person's dashboard, `/claim`, `/signup`, `/reset` and `/join` the first accounts, `/agenticff` their projects and approvals, `/cloud/` Cloud
/// Admin (staff only), `/apps` their connected AI apps, `/notify` turning on this phone's
/// notifications, `/machines/` adding a machine (`/machines/add`),
/// `/connections` their outside services, `/input` the page where they answer what an AI asked
/// for, `/feedback` where they write feedback, and `/oauth/` the approval screen
/// (`/oauth/authorize`); robots.txt keeps crawlers out of them too.
const PRIVATE_ROOTS: [&str; 19] = [
    "/app",
    "/claim",
    "/signup",
    "/reset",
    "/join",
    "/home",
    "/asks",
    "/agenticff",
    "/notify",
    "/welcome",
    "/cloud",
    "/account",
    "/ops",
    "/apps",
    "/machines",
    "/connections",
    "/input",
    "/feedback",
    "/oauth",
];

/// Whether the page at `path` is private: served with noindex and without a discovery head.
pub(super) fn private(path: &str) -> bool {
    PRIVATE_ROOTS.iter().any(|root| {
        path.strip_prefix(root)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

pub async fn serve(State(state): State<AppState>, method: Method, uri: Uri) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(build) = state.hub.ui.clone() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let path = uri.path();
    let Some((key, file)) = build.find(path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if file.content_type.starts_with("text/html") {
        page(&state, path, file, None)
    } else {
        asset(key, file)
    }
}

/// Where SvelteKit writes the app's service worker in its build (`apps/web/src/service-worker/`).
pub(crate) const WORKER: &str = "/service-worker.js";

/// `/sw.js`: the app's one service worker, this build's (mobile-experience O1). It keeps the
/// build's files and pages for offline, the frame of the hub's own phone pages, and shows the
/// hub's pushes. Never cached by the browser, so a new build's worker is found at once; a hub
/// without a UI build has no worker, so no offline app and no pushes, and says so.
pub async fn worker(State(state): State<AppState>) -> Response {
    let Some((_, file)) = state.hub.ui.as_deref().and_then(|ui| ui.find(WORKER)) else {
        return (
            StatusCode::NOT_FOUND,
            "No service worker: this hub has no UI build (`ui` in its config).",
        )
            .into_response();
    };
    let mut response = file.bytes.clone().into_response();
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

fn asset(key: &str, file: &File) -> Response {
    // SvelteKit names what it writes under _app/immutable/ by its content: it never changes.
    let cache = if key.starts_with("/_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "public, max-age=300"
    };
    let mut response = file.bytes.clone().into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(file.content_type),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// The policy for a page: scripts from this hub, and the page's own inline start-up scripts
/// by their hashes; nothing inline otherwise. Its forms post to this hub, and to `form_to` too
/// when a page's form leads on there (the approval screen's, to the app it approves).
pub(super) fn policy(file: &File, form_to: Option<&str>) -> String {
    let form_action = match form_to {
        Some(origin) => format!("'self' {origin}"),
        None => "'self'".to_string(),
    };
    format!(
        "default-src 'none'; script-src 'self' {}; style-src 'self'; img-src 'self' data:; \
font-src 'self'; connect-src 'self'; manifest-src 'self'; form-action {form_action}; \
frame-ancestors 'none'; base-uri 'none'",
        file.script_hashes.join(" ")
    )
}

/// How a page may be kept. A page of the build is the same for everyone (its data comes from
/// `/api/`): the app's worker may keep it for offline, and the browser asks again each time. A
/// page a route of the hub's own answers once it checked the request (the approval screen, its
/// form leading on to `form_to`) is that request's alone: nothing keeps it
/// (`apps/web/src/service-worker/route.ts`, `keepable`).
pub(super) fn cache(form_to: Option<&str>) -> &'static str {
    if form_to.is_some() {
        "no-store"
    } else {
        "no-cache"
    }
}

/// The build's page for `path`, answered by a route of the hub's own that checked the request
/// first (`/oauth/authorize`), its form allowed to lead on to `form_to`: an origin the caller
/// took from a registered redirect address. `None` when the hub has no UI build, the build has
/// no such page, or `form_to` is not a plain origin.
pub(crate) fn page_leading_to(state: &AppState, path: &str, form_to: &str) -> Option<Response> {
    let build = state.hub.ui.clone()?;
    let (_, file) = build.find(path)?;
    if !file.content_type.starts_with("text/html") || !plain_origin(form_to) {
        return None;
    }
    Some(page(state, path, file, Some(form_to)))
}

/// `http(s)://host[:port]`, with nothing that could end the policy's directive early.
fn plain_origin(origin: &str) -> bool {
    let rest = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"));
    rest.is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
    })
}

fn page(state: &AppState, path: &str, file: &File, form_to: Option<&str>) -> Response {
    let html = String::from_utf8_lossy(&file.bytes).into_owned();
    let html = if private(path) {
        html.replace(HEAD_MARKER, "<meta name=\"robots\" content=\"noindex\">")
    } else {
        public(state, path.trim_end_matches('/'), html)
    };
    let mut response = (StatusCode::OK, html).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(file.content_type),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(cache(form_to)),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    if let Ok(csp) = HeaderValue::from_str(&policy(file, form_to)) {
        headers.insert(header::CONTENT_SECURITY_POLICY, csp);
    }
    response
}

/// `text` between `open` and the next `close`, and where that span starts and ends.
fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<(&'a str, usize, usize)> {
    let start = text.find(open)?;
    let inner = start + open.len();
    let end = inner + text[inner..].find(close)?;
    Some((&text[inner..end], start, end + close.len()))
}

/// The page's own `<meta name="description" content="…">` (Svelte writes it `…"/>`, a hand
/// written page `…">`): its text, and where the whole tag starts and ends.
pub(super) fn description_tag(html: &str) -> Option<(String, usize, usize)> {
    let open = "<meta name=\"description\" content=\"";
    let start = html.find(open)?;
    let inner = start + open.len();
    let quote = inner + html[inner..].find('"')?;
    let end = quote + html[quote..].find('>')? + 1;
    Some((unescape(&html[inner..quote]), start, end))
}

/// An attribute's or element's text as written, back to the plain text Svelte escaped.
fn unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// A public page's head: its own title and description (from the UI's content, the one place
/// its words are written) as the hub's discovery head, at this site's own address.
pub(super) fn public(state: &AppState, path: &str, mut html: String) -> String {
    let site = state.hub.config.site();
    let title = between(&html, "<title>", "</title>").map(|(text, _, _)| unescape(text));
    let description = description_tag(&html);
    if let Some((_, start, end)) = &description {
        html.replace_range(*start..*end, "");
    }
    let title = title.unwrap_or_default();
    let head = discovery::head(
        &site,
        &state.hub.config.public_url,
        &discovery::Meta {
            path: path.to_string(),
            title: discovery::whole_title(&site, &title),
            description: description
                .as_ref()
                .map(|(text, _, _)| text.clone())
                .unwrap_or_default(),
            ..discovery::Meta::default()
        },
    );
    if !title.is_empty() {
        html = html.replacen(
            &format!("<title>{}</title>", escape(&title)),
            &format!(
                "<title>{} · {}</title>",
                escape(&title),
                escape(site.name())
            ),
            1,
        );
    }
    html.replacen(HEAD_MARKER, &head, 1)
}
