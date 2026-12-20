//! Which host answers which path, when the product has hosts of its own (`config/hosts/mod.rs`,
//! commercial-launch 1.1). Each path has a home: the public site's pages on the site, sign-in
//! and OAuth on auth, `/mcp` on mcp, `/api` on api (and on the app and auth, whose pages call
//! it on their own origin), every other path on the app. A request on another host is sent to
//! the path's home with a 308, so a link, a bookmark or a form keeps working and search
//! engines index each page once. The UI build's files, `/healthz` and the hub's discovery
//! document answer on every host.
//!
//! Requests to any other host (loopback, the listen address, a tenant's address) are left as
//! they are: the split is for the product's public names only.

use axum::{
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{
    AppState,
    config::{HostsConfig, hosts::url_of},
    tenancy::hosts::{TenantHost, model::normalize},
};

/// A part of the product, each on a host of its own. [`split`] puts the part a request came to
/// on the request when that host answers it, so a page that answers on more than one host
/// (`/` on the site and the app, `routes::root`) knows which one it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Site,
    App,
    Auth,
    Mcp,
    Api,
    /// The operations panel (`hosts.ops`): Cloud Admin and the operator's pages, apart from the
    /// customers' app. A hub without that host answers them on the app.
    Ops,
}

/// The site's pages: what people and search engines read before they sign in.
const SITE: [&str; 8] = [
    "/docs",
    "/terms",
    "/privacy",
    "/support",
    "/pricing",
    "/sitemap.xml",
    "/llms.txt",
    "/llms-full.txt",
];

/// Sign-in, the founder's claim, the owner's own sign-in settings, and the OAuth
/// authorization server AI apps sign in through.
const AUTH: [&str; 9] = [
    "/auth",
    "/passkey",
    "/claim",
    "/owner",
    "/device",
    "/oauth",
    "/signed-out",
    "/.well-known/oauth-authorization-server",
    "/.well-known/openid-configuration",
];

/// The operations panel's pages: Cloud Admin, the hub's settings, the operator page.
const OPS: [&str; 3] = ["/cloud", "/admin", "/operator"];
/// The MCP endpoint and the metadata that names who issues its tokens.
const MCP: [&str; 2] = ["/mcp", "/.well-known/oauth-protected-resource"];

/// Answered on every host: the UI build's files, health, the service worker, the web app
/// manifest, robots, and the hub's discovery document.
const EVERYWHERE: [&str; 7] = [
    "/_app",
    "/assets",
    "/healthz",
    "/sw.js",
    "/manifest.webmanifest",
    "/robots.txt",
    "/.well-known/devagotchi.json",
];

/// `path` is `root` or under it.
fn under(path: &str, root: &str) -> bool {
    path.strip_prefix(root)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The part whose host answers `path`; `None` when every host does. `/` is each host's own
/// (`answers`).
pub fn home(path: &str) -> Option<Part> {
    if EVERYWHERE.iter().any(|root| under(path, root)) {
        return None;
    }
    if SITE.iter().any(|root| under(path, root)) {
        return Some(Part::Site);
    }
    if AUTH.iter().any(|root| under(path, root)) {
        return Some(Part::Auth);
    }
    if MCP.iter().any(|root| under(path, root)) {
        return Some(Part::Mcp);
    }
    if under(path, "/api") {
        return Some(Part::Api);
    }
    if OPS.iter().any(|root| under(path, root)) {
        return Some(Part::Ops);
    }
    // A file at the top (`/favicon.svg`, `/icon-192.png`): the UI build's, on every host.
    // `/add.ps1` is the machine installer, the app's.
    if path != "/add.ps1" && path.rfind('/') == Some(0) && path.contains('.') {
        return None;
    }
    Some(Part::App)
}

/// Where a request for `path` on `at`'s host goes: `None` when that host answers it, else
/// the part whose host does.
pub fn answers(at: Part, path: &str) -> Option<Part> {
    if path == "/" {
        // The site's landing and the app's start answer on their own hosts (who lands where
        // is commercial-launch 1.4); sign-in, MCP and the API have no page of their own there.
        return match at {
            Part::Site | Part::App | Part::Ops => None,
            Part::Auth | Part::Mcp | Part::Api => Some(Part::Site),
        };
    }
    match home(path) {
        None => None,
        Some(part) if part == at => None,
        // The app's pages, the approval screen on auth and the panel's pages call the API on
        // their own origin.
        Some(Part::Api) if matches!(at, Part::App | Part::Auth | Part::Ops) => None,
        Some(part) => Some(part),
    }
}

/// The part `host` is, or `None` for a host that is not one of the product's names.
/// `www.` before the site's domain is the site, sent on to the bare domain.
fn part_of(hosts: &HostsConfig, app: &str, host: &str) -> Option<(Part, bool)> {
    if host == hosts.site {
        Some((Part::Site, false))
    } else if host.strip_prefix("www.") == Some(hosts.site.as_str()) {
        Some((Part::Site, true))
    } else if host == app {
        Some((Part::App, false))
    } else if host == hosts.auth {
        Some((Part::Auth, false))
    } else if host == hosts.mcp {
        Some((Part::Mcp, false))
    } else if host == hosts.api {
        Some((Part::Api, false))
    } else if hosts.ops.as_deref() == Some(host) {
        Some((Part::Ops, false))
    } else {
        None
    }
}

fn host_of(hosts: &HostsConfig, app: &str, part: Part) -> String {
    match part {
        Part::Site => hosts.site.clone(),
        Part::App => app.to_string(),
        Part::Auth => hosts.auth.clone(),
        Part::Mcp => hosts.mcp.clone(),
        Part::Api => hosts.api.clone(),
        Part::Ops => hosts.ops.clone().unwrap_or_else(|| app.to_string()),
    }
}

/// The host a request names: its URI's authority (HTTP/2), else its `Host` header.
fn request_host(request: &Request) -> Option<String> {
    let raw = request
        .uri()
        .authority()
        .map(|authority| authority.as_str().to_string())
        .or_else(|| {
            request
                .headers()
                .get(header::HOST)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        })?;
    normalize(&raw)
}

/// Every request passes here (outside the router, inside the tenant layer): a product host
/// that does not answer the path sends it on to the one that does.
pub async fn split(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let config = &state.hub.config;
    let Some(hosts) = &config.hosts else {
        return next.run(request).await;
    };
    if request.extensions().get::<TenantHost>().is_some() {
        return next.run(request).await;
    }
    let Some(app) = crate::config::url_host(&config.public_url) else {
        return next.run(request).await;
    };
    let Some(host) = request_host(&request) else {
        return next.run(request).await;
    };
    let Some((at, www)) = part_of(hosts, &app, &host) else {
        return next.run(request).await;
    };
    let path = request.uri().path();
    // The operations panel opens on Cloud Admin.
    if at == Part::Ops && path == "/" {
        let cloud = HeaderValue::from_static(crate::web::ui_build::CLOUD_PATH);
        return (StatusCode::SEE_OTHER, [(header::LOCATION, cloud)]).into_response();
    }
    let to = if www {
        Some(answers(Part::Site, path).unwrap_or(Part::Site))
    } else {
        answers(at, path)
    };
    // Without a panel host of its own, the panel's pages are the app's.
    let to = to.and_then(|part| match (part, &hosts.ops) {
        (Part::Ops, None) => (at != Part::App).then_some(Part::App),
        _ => Some(part),
    });
    let Some(to) = to else {
        request.extensions_mut().insert(at);
        return next.run(request).await;
    };
    let mut location = format!(
        "{}{}",
        url_of(&host_of(hosts, &app, to), &config.public_url),
        path
    );
    if let Some(query) = request.uri().query() {
        location.push('?');
        location.push_str(query);
    }
    let Ok(location) = HeaderValue::from_str(&location) else {
        return (StatusCode::BAD_REQUEST, "This address cannot be sent on.").into_response();
    };
    // Permanent, but kept an hour at most, so a change of homes before launch reaches
    // browsers that followed the old one.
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

#[cfg(test)]
mod tests {
    use super::{Part, answers, home};

    #[test]
    fn each_path_has_its_home() {
        for (path, part) in [
            ("/docs", Some(Part::Site)),
            ("/docs/connect", Some(Part::Site)),
            ("/terms", Some(Part::Site)),
            ("/sitemap.xml", Some(Part::Site)),
            ("/llms-full.txt", Some(Part::Site)),
            ("/auth/login", Some(Part::Auth)),
            ("/passkey/sign-in/options", Some(Part::Auth)),
            ("/claim", Some(Part::Auth)),
            ("/oauth/authorize", Some(Part::Auth)),
            ("/.well-known/oauth-authorization-server", Some(Part::Auth)),
            ("/mcp", Some(Part::Mcp)),
            ("/.well-known/oauth-protected-resource/mcp", Some(Part::Mcp)),
            ("/api/v1/identity/session", Some(Part::Api)),
            ("/home", Some(Part::App)),
            ("/cloud/customers/accounts", Some(Part::Ops)),
            ("/admin", Some(Part::Ops)),
            ("/operator", Some(Part::Ops)),
            ("/machines/add", Some(Part::App)),
            ("/join/abc", Some(Part::App)),
            ("/add.ps1", Some(Part::App)),
            ("/account", Some(Part::App)),
            ("/_app/immutable/entry/start.js", None),
            ("/assets/hub.css", None),
            ("/healthz", None),
            ("/sw.js", None),
            ("/robots.txt", None),
            ("/favicon.svg", None),
            ("/.well-known/devagotchi.json", None),
        ] {
            assert_eq!(home(path), part, "{path}");
        }
        // A root's name inside another word is not under it.
        assert_eq!(home("/docsearch"), Some(Part::App));
        assert_eq!(home("/authors"), Some(Part::App));
        assert_eq!(home("/mcpanel"), Some(Part::App));
    }

    #[test]
    fn a_host_answers_its_own_paths_and_sends_the_rest_on() {
        assert_eq!(answers(Part::Site, "/docs"), None);
        assert_eq!(answers(Part::App, "/docs"), Some(Part::Site));
        assert_eq!(answers(Part::App, "/auth/login"), Some(Part::Auth));
        assert_eq!(answers(Part::Auth, "/auth/login"), None);
        assert_eq!(answers(Part::Auth, "/home"), Some(Part::App));
        assert_eq!(answers(Part::App, "/mcp"), Some(Part::Mcp));
        assert_eq!(answers(Part::Site, "/mcp"), Some(Part::Mcp));
        assert_eq!(answers(Part::Mcp, "/mcp"), None);
        assert_eq!(answers(Part::Mcp, "/home"), Some(Part::App));
        // The app's and auth's pages call the API on their own origin; the API host has only
        // the API.
        assert_eq!(answers(Part::App, "/api/v1/identity/session"), None);
        assert_eq!(answers(Part::Auth, "/api/v1/identity/consent"), None);
        assert_eq!(answers(Part::Api, "/api/v1/identity/session"), None);
        assert_eq!(
            answers(Part::Site, "/api/v1/identity/session"),
            Some(Part::Api)
        );
        assert_eq!(answers(Part::Api, "/home"), Some(Part::App));
        // Each host's own start; the hosts with no page there send it to the site.
        assert_eq!(answers(Part::Site, "/"), None);
        assert_eq!(answers(Part::App, "/"), None);
        assert_eq!(answers(Part::Auth, "/"), Some(Part::Site));
        assert_eq!(answers(Part::Mcp, "/"), Some(Part::Site));
        assert_eq!(answers(Part::Api, "/"), Some(Part::Site));
        // The panel: Cloud Admin and the operator's pages there alone, its pages calling the API
        // on its own origin, the customers' paths sent back to the app.
        assert_eq!(answers(Part::App, "/cloud"), Some(Part::Ops));
        assert_eq!(answers(Part::Ops, "/cloud/customers/accounts"), None);
        assert_eq!(answers(Part::Ops, "/admin"), None);
        assert_eq!(answers(Part::Ops, "/api/v1/tenancy/console"), None);
        assert_eq!(answers(Part::Ops, "/home"), Some(Part::App));
        assert_eq!(answers(Part::Ops, "/"), None);
        // Shared files everywhere.
        for at in [
            Part::Site,
            Part::App,
            Part::Auth,
            Part::Mcp,
            Part::Api,
            Part::Ops,
        ] {
            assert_eq!(answers(at, "/_app/immutable/entry/start.js"), None);
            assert_eq!(answers(at, "/healthz"), None);
        }
    }
}
