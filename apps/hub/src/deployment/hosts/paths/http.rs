//! The layer every request passes (ADR 0011): the path on the name a request came on serves it,
//! unless it is a browser's page whose part has an own name that is proven, which it is then sent
//! to with a 308 (a link, a bookmark or a form keeps working, and search engines index each page
//! once). The AI address, the API and every `/.well-known` document answer where they are asked,
//! always (`model::sent_on`). A name given a
//! part serves that part at its root. The name a request came on is marked for everything the
//! hub writes while serving it ([`crate::deployment::hosts::service::Here`]).
//!
//! A tenant's host is left to the tenant layer (`crate::commercial::tenancy::hosts::http::route`). On a hub
//! that does not route by host, any name answers as before, but `/mcp` only the hub's own: the
//! guard against DNS rebinding that the MCP transport's own host list was.

use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::model::{Part, Root, root_of, sent_on, signs_in, under};
use crate::{
    AppState,
    commercial::tenancy::hosts::{TenantHost, model::normalize},
    deployment::hosts::paths::service::{Here, origin_of, own, serve_at},
    engine::config::hosts::url_of,
};

/// The authority a request names, as it named it: its URI's (HTTP/2), else its `Host` header.
fn authority(request: &Request) -> Option<String> {
    request
        .uri()
        .authority()
        .map(|authority| authority.as_str().to_string())
        .or_else(|| {
            request
                .headers()
                .get(header::HOST)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        })
        .filter(|raw| normalize(raw).is_some())
}

/// The name `request` came on: its own, or the hub's public URL's when it names none (a request
/// on the hub's own loopback, as the tests send them).
fn here_of(state: &AppState, request: &Request) -> Here {
    let config = &state.hub.config;
    let snapshot = state.hub.names.snapshot();
    let public = config.public_url.trim_end_matches('/');
    let public_authority = public.split_once("://").map_or(public, |(_, rest)| rest);
    let authority = authority(request).unwrap_or_else(|| public_authority.to_string());
    let name = normalize(&authority).unwrap_or_default();
    let tenant = request.extensions().get::<TenantHost>().is_some();
    let own = !tenant && own(&snapshot, config, &name);
    Here {
        origin: origin_of(&authority, &config.public_url),
        name,
        own,
        snapshot,
    }
}

fn moved(location: &str) -> Response {
    let Ok(location) = HeaderValue::from_str(location) else {
        return (StatusCode::BAD_REQUEST, "This address cannot be sent on.").into_response();
    };
    // Permanent, but kept an hour at most, so a name taken off the list reaches browsers that
    // followed it.
    (
        StatusCode::PERMANENT_REDIRECT,
        [
            (header::LOCATION, location),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("max-age=3600"),
            ),
        ],
    )
        .into_response()
}

fn see(path: &'static str) -> Response {
    (
        StatusCode::SEE_OTHER,
        [(header::LOCATION, HeaderValue::from_static(path))],
    )
        .into_response()
}

/// The part whose own name a request for `path` on a name given `assigned` is sent to, once that
/// name is proven; `None` when it is served here whatever the list says.
fn sent(assigned: Option<Part>, path: &str) -> Option<Part> {
    if path == "/" {
        // The root of a name of no part is the site's.
        return assigned.is_none().then_some(Part::Site);
    }
    if signs_in(path) {
        // Signing in stays with the name whose session it opens, unless this name serves a part
        // with no signed-in pages (the site, the AI address, the API): the app's name signs in.
        return matches!(assigned, Some(Part::Site | Part::Mcp | Part::Api)).then_some(Part::App);
    }
    sent_on(path)
}

/// Every request passes here (outside the router, inside the tenant layer).
pub async fn route(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let here = here_of(&state, &request);
    let path = request.uri().path().to_string();
    if !here.own {
        let tenant = request.extensions().get::<TenantHost>().is_some();
        if !tenant && under(&path, "/mcp") {
            return (StatusCode::NOT_FOUND, "No hub at this address.").into_response();
        }
        return serve_at(here, next.run(request)).await;
    }
    let config = &state.hub.config;
    let assigned = here.snapshot.part_of(&here.name);
    if path == Part::Ops.path() {
        return see(crate::ui::web::ui_build::CLOUD_PATH);
    }
    if path == "/" {
        match root_of(assigned) {
            Root::Path(to) => return see(to),
            Root::Site => {
                if let Some(site) = here.elsewhere(config, Part::Site) {
                    return moved(&format!("{site}/"));
                }
            }
            Root::Here => {}
        }
    }
    // A browser's page alone is sent on: a client's post (a token, a registration) is answered where
    // it is made.
    let page = matches!(*request.method(), Method::GET | Method::HEAD);
    if page
        && let Some(part) = sent(assigned, &path)
        && let Some(name) = here.snapshot.proven(part)
        && name != here.name
    {
        let mut location = format!("{}{path}", url_of(name, &config.public_url));
        if let Some(query) = request.uri().query() {
            location.push('?');
            location.push_str(query);
        }
        return moved(&location);
    }
    if let Some(part) = assigned {
        request.extensions_mut().insert(part);
    }
    serve_at(here, next.run(request)).await
}
