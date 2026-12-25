//! The parts of the product and the paths each answers under (ADR 0011): the boundaries are paths,
//! the same on every name. No IO here.
//!
//! | Part | Its paths |
//! |---|---|
//! | the site | `/` on a name of no part, `/docs`, `/about`, `/expert`, `/terms`, `/privacy`, `/support`, `/pricing`, the sitemap, `/llms.txt`; its content (`crate::site::content`): `/blog`, `/guides`, `/videos`, `/changelog`, `/help`, `/tags`, `/feed.xml` |
//! | the app | `/app` and every path no other part names (`/home`, `/machines`, `/account`, ...) |
//! | sign-in | `/auth`, `/passkey`, `/claim`, `/owner`, `/signed-out`; and the OAuth authorization server, `/oauth`, `/device` and its metadata |
//! | the AI address | `/mcp` and its protected-resource metadata |
//! | the API | `/api` |
//! | Cloud Admin | `/ops` (its entry), `/cloud`, `/admin`, `/operator` |

/// A part of the product. Every one answers under its paths on every name the server answers to;
/// a name given one also serves it at its root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    Site,
    App,
    Auth,
    Mcp,
    Api,
    /// The operations panel: Cloud Admin, the hub's settings, the operator's page.
    Ops,
}

impl Part {
    pub const ALL: [Part; 6] = [
        Part::Site,
        Part::App,
        Part::Auth,
        Part::Mcp,
        Part::Api,
        Part::Ops,
    ];

    /// Its name, as the list keeps it and the API says it.
    pub fn as_str(self) -> &'static str {
        match self {
            Part::Site => "site",
            Part::App => "app",
            Part::Auth => "auth",
            Part::Mcp => "mcp",
            Part::Api => "api",
            Part::Ops => "ops",
        }
    }

    pub fn parse(name: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.as_str() == name)
    }

    /// The path it answers under on every name.
    pub fn path(self) -> &'static str {
        match self {
            Part::Site => "/",
            Part::App => "/app",
            Part::Auth => "/auth",
            Part::Mcp => "/mcp",
            Part::Api => "/api",
            Part::Ops => "/ops",
        }
    }
}

/// The site's pages: what people and search engines read before they sign in, its content's
/// sections, tag pages and feed among them (`crate::site::content::web`). The content's player script,
/// `/assets/content.js`, is one of the hub's files under `/assets`, answered on every name like the
/// landing page's: a page loads it from its own name.
const SITE: [&str; 17] = [
    "/docs",
    "/about",
    "/expert",
    "/terms",
    "/privacy",
    "/support",
    "/pricing",
    "/sitemap.xml",
    "/llms.txt",
    "/llms-full.txt",
    "/blog",
    "/guides",
    "/videos",
    "/changelog",
    "/help",
    "/tags",
    "/feed.xml",
];

/// Signing in: answered on the name it is asked on and never sent to another, so the session it
/// opens is that name's own (sessions are host-only per name).
const SIGN_IN: [&str; 5] = ["/auth", "/passkey", "/claim", "/owner", "/signed-out"];

/// The OAuth authorization server AI apps sign in through: sent to sign-in's own name once it is
/// proven, where its issuer is.
const AUTHORIZATION: [&str; 4] = [
    "/oauth",
    "/device",
    "/.well-known/oauth-authorization-server",
    "/.well-known/openid-configuration",
];

/// The operations panel's pages (`/ops` alone is its entry).
const OPS: [&str; 3] = ["/cloud", "/admin", "/operator"];

/// The MCP endpoint and the metadata that names who issues its tokens.
const MCP: [&str; 2] = ["/mcp", "/.well-known/oauth-protected-resource"];

/// Answered on every name, never sent on: the UI build's files, health, the service worker, the
/// web app manifest, robots, the edge's certificate question and the hub's discovery document.
const EVERYWHERE: [&str; 8] = [
    "/_app",
    "/assets",
    "/healthz",
    "/sw.js",
    "/manifest.webmanifest",
    "/robots.txt",
    "/tls/ask",
    "/.well-known/devagotchi.json",
];

/// `path` is `root` or under it.
pub fn under(path: &str, root: &str) -> bool {
    path.strip_prefix(root)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The part `path` belongs to; `None` when every name answers it the same (`/` is each name's
/// own, [`root_of`]).
pub fn home(path: &str) -> Option<Part> {
    if EVERYWHERE.iter().any(|root| under(path, root)) {
        return None;
    }
    if SITE.iter().any(|root| under(path, root)) {
        return Some(Part::Site);
    }
    if SIGN_IN.iter().any(|root| under(path, root))
        || AUTHORIZATION.iter().any(|root| under(path, root))
    {
        return Some(Part::Auth);
    }
    if MCP.iter().any(|root| under(path, root)) {
        return Some(Part::Mcp);
    }
    if under(path, "/api") {
        return Some(Part::Api);
    }
    if path == "/ops" || OPS.iter().any(|root| under(path, root)) {
        return Some(Part::Ops);
    }
    // A file at the top (`/favicon.svg`, `/icon-192.png`): the UI build's, on every name.
    // `/add.ps1` is the machine installer, the app's.
    if path != "/add.ps1" && path.rfind('/') == Some(0) && path.contains('.') {
        return None;
    }
    Some(Part::App)
}

/// Whether `path` signs a person in: answered on the name it is asked on, whose session it opens.
pub fn signs_in(path: &str) -> bool {
    SIGN_IN.iter().any(|root| under(path, root))
}

/// Whether a request for `path` may be sent to its part's own name: a browser's page alone (the
/// site's, the app's, the authorization server's and the panel's). Never the API (every page calls
/// it on its own origin), the AI address or any `/.well-known` document (an MCP client refuses a
/// protected resource at another address than the one it was given, and follows no redirect to
/// check it), sign-in (its session is the name's own), or what every name answers.
pub fn sent_on(path: &str) -> Option<Part> {
    if signs_in(path) || under(path, "/.well-known") {
        return None;
    }
    match home(path) {
        Some(Part::Api | Part::Mcp) | None => None,
        part => part,
    }
}

/// What a name given `part` does at its root (`/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    /// The root's own page answers here: the site's landing, the app's start.
    Here,
    /// Sent on to a path on the same name: sign-in's page, Cloud Admin's first page.
    Path(&'static str),
    /// The part has no page at its root: the site's landing answers it.
    Site,
}

/// The root of a name given `part` (none: a name of every part, whose root is the site's).
pub fn root_of(part: Option<Part>) -> Root {
    match part {
        None | Some(Part::Site) | Some(Part::App) => Root::Here,
        Some(Part::Auth) => Root::Path("/auth/login"),
        Some(Part::Ops) => Root::Path(crate::ui::web::ui_build::CLOUD_PATH),
        Some(Part::Mcp) | Some(Part::Api) => Root::Site,
    }
}
