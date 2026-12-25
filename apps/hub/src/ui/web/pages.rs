//! The hub's few HTML pages: one stylesheet from the hub itself, every value escaped, and
//! script only where a page needs it (push on the approvals page, passkeys on sign-in),
//! always the hub's own file. A strict Content-Security-Policy backs that up. The name in
//! the bar and the titles, the mark, the colours and the fonts are the site's (`site.rs`),
//! set per request beside the bar (`web::bar`).

use std::sync::Arc;

use axum::{
    http::{HeaderValue, StatusCode, header},
    response::Response,
};

/// The built-in site's stylesheet: the tokens, the pages' shell (`hub.css`) and the landing
/// page (`landing.css`). A hub serves its own site's (`Site::stylesheet`).
#[cfg(test)]
pub static CSS: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| crate::site::builtin().stylesheet().to_string());

mod focus;
mod head;
use focus::focus_sheet;

pub use crate::clients::mcp::Machine;
pub use crate::site::Front;
use crate::site::Site;
use crate::site::manage::model::Edits;
use crate::site::web::landing::Door;
use head::{Kind, render};

/// What the top bar of a page offers, set per request by `web::bar`.
#[derive(Clone)]
pub enum Bar {
    /// No web sign-in on this hub: the brand only.
    Plain,
    /// A live session: Approvals, Machines and a one-tap Sign out; on an account nobody
    /// secured yet, a line under it that says so and leads to securing it. On the app's own
    /// pages, who it is.
    SignedIn { unsecured: bool, me: Option<Me> },
    /// No session: the site's header (`site::web::landing::header`): its links, Sign in that comes
    /// back to this page, and the sign-up button labelled `sign_up` when the hub takes sign-ups.
    SignedOut {
        return_to: String,
        sign_up: Option<String>,
    },
}

/// Who the app's frame says is signed in, and how they like it to look.
#[derive(Clone)]
pub struct Me {
    /// What to call them.
    pub name: String,
    /// One or two letters for the round mark that stands for them.
    pub initials: String,
    pub theme: crate::identity::preferences::Theme,
}

tokio::task_local! {
    pub static BAR: Bar;
    /// The site this request is drawn with: the hub's (`web::bar` sets it).
    pub static SITE: Arc<Site>;
    /// The product's other origins a form on this page may lead to (`web::form_origins`),
    /// space separated; empty with one host.
    pub static FORM_TO: Arc<str>;
}

/// The site the current request is drawn with; the built-in one outside a request.
pub fn site() -> Arc<Site> {
    SITE.try_with(Arc::clone)
        .unwrap_or_else(|_| crate::site::builtin())
}

/// The app's bar: the brand, which goes home, and the person, who go to their own page. The
/// tabs are the navigation, so it repeats none of them.
fn app_bar_html(bar: &Bar, site: &Site, mark: &str) -> String {
    let me = match bar {
        Bar::SignedIn { me: Some(me), .. } => format!(
            "<a class=\"me\" id=\"me-link\" href=\"/app/me\" aria-label=\"{}\">\
<span class=\"avatar\">{}</span></a>",
            escape(&format!("{}: {}", site.messages.me.tab, me.name)),
            escape(&me.initials)
        ),
        _ => String::new(),
    };
    let nudge = match bar {
        Bar::SignedIn {
            unsecured: true, ..
        } => UNSECURED,
        _ => "",
    };
    let focus = &site.messages.focus;
    let go = format!(
        "<button class=\"focus-open\" id=\"focus-open\" type=\"button\" aria-haspopup=\"dialog\" \
aria-controls=\"focus\" aria-label=\"{}\"><svg viewBox=\"0 0 24 24\" aria-hidden=\"true\" focusable=\"false\">\
<path d=\"M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z\"/></svg></button>",
        escape(&focus.open)
    );
    format!(
        "<header class=\"bar\"><a class=\"brand\" href=\"/app\">{mark}<span class=\"brand-name\">{}</span></a>\
<span class=\"bar-end\">{go}{me}</span></header>{nudge}",
        escape(site.name())
    )
}

const UNSECURED: &str = "<p class=\"nudge\" role=\"status\">Your account is not \
secured yet: nothing can recover it if you lose this browser. <a href=\"/account#secure\">Secure it</a></p>";

fn bar_html(bar: &Bar, site: &Site, app: bool) -> String {
    // The site's mark, inline: the pages' CSP loads no images, and CSS colours it per theme.
    let mark = site
        .named(site.info.assets.logo.as_ref())
        .map(|logo| logo.text())
        .unwrap_or_default();
    if app && matches!(bar, Bar::SignedIn { .. }) {
        return app_bar_html(bar, site, &mark);
    }
    let links = match bar {
        Bar::Plain => String::new(),
        Bar::SignedIn { .. } => "<nav><a href=\"/approvals\">Approvals</a><a href=\"/account\">Machines</a>\
<form method=\"post\" action=\"/auth/logout\"><button type=\"submit\">Sign out</button></form></nav>"
            .to_string(),
        Bar::SignedOut { return_to, sign_up } => crate::site::web::landing::header::nav(
            site,
            &crate::site::Ctx::new(site),
            sign_up.as_deref(),
            return_to,
        ),
    };
    let nudge = match bar {
        Bar::SignedIn {
            unsecured: true, ..
        } => UNSECURED,
        _ => "",
    };
    format!(
        "<header class=\"bar\"><a class=\"brand\" href=\"/\">{mark}<span class=\"brand-name\">{}</span></a>{links}</header>{nudge}",
        escape(site.name())
    )
}

/// `title` with the site's name after it, as a page's `<title>` says it.
fn named(title: &str) -> String {
    crate::site::discovery::whole_title(&site(), title)
}

pub fn html(status: StatusCode, title: &str, body: &str) -> Response {
    render(status, &named(title), body, Kind::Plain, "")
}

/// A public page (`/docs`, `/privacy`, …): a plain page with what search engines and link
/// previews read in its head (`site/discovery.rs`). `title` is its whole title, as its head
/// says it (`discovery::Meta`).
pub fn public(status: StatusCode, title: &str, body: &str, head: &str) -> Response {
    render(status, title, body, Kind::Plain, head)
}

/// A page of the site's content (`crate::site::content`): a plain public page that may show the site's
/// pictures, and, when it plays a video, loads the hub's player script and the video, its own
/// file (`file`) or YouTube's privacy-enhanced player on a press (`youtube`). `title` is its whole
/// title, as its head says it.
pub fn content(
    status: StatusCode,
    title: &str,
    body: &str,
    head: &str,
    youtube: bool,
    file: bool,
) -> Response {
    render(status, title, body, Kind::Content { youtube, file }, head)
}

/// A page that is also the installable app and can turn on this phone's notifications: the
/// manifest, the icon and the hub's scripts may load, from this origin only. It is drawn in
/// the app's frame (`app_page`) on `tab`.
pub fn app(status: StatusCode, title: &str, body: &str, tab: Tab) -> Response {
    render(
        status,
        &named(title),
        body,
        Kind::App { tab, push: true },
        "",
    )
}

/// The phone app's tabs (`web/app/`), along the bottom of its frame.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Machines,
    Boards,
    Approvals,
    Me,
}

/// A page of the phone app (`web/app/`): one fixed frame, the bar on top and the tabs at the
/// bottom, with the page scrolling inside it. Its script is `/assets/app.js`.
pub fn app_page(status: StatusCode, title: &str, body: &str, tab: Tab) -> Response {
    render(
        status,
        &named(title),
        body,
        Kind::App { tab, push: false },
        "",
    )
}

/// The icons of the tabs, drawn inline (the app's CSP loads none) in the text's colour.
fn tab_icon(tab: Tab) -> String {
    let path = match tab {
        Tab::Home => "M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z",
        Tab::Approvals => {
            "M12 3l7 3v5c0 4.5-2.900 8.300-7 10-4.100-1.700-7-5.500-7-10V6zM9 12l2.200 2.200L15.200 10"
        }
        Tab::Boards => "M4 4h4.500v16H4zM10.500 4H15v10h-4.500zM17 4h3.500v7H17z",
        Tab::Machines => "M4 5h16v11H4zM9 20h6M12 16v4",
        Tab::Me => {
            "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.500 20.500c.8-3.800 3.900-6 7.500-6s6.700 2.200 7.500 6"
        }
    };
    format!(
        "<svg class=\"tab-icon\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" focusable=\"false\"><path d=\"{path}\"/></svg>"
    )
}

/// How long ago, as a person says it; the exact time is its title.
pub fn ago(at_secs: u64) -> String {
    let now = (crate::agenticff::system_clock()() / 1000).max(0) as u64;
    let gone = now.saturating_sub(at_secs);
    let words = match gone {
        0..=59 => "just now".to_string(),
        60..=3_599 => format!("{} min ago", gone / 60),
        3_600..=86_399 => format!("{} h ago", gone / 3_600),
        86_400..=172_799 => "yesterday".to_string(),
        _ => format!("{} days ago", gone / 86_400),
    };
    format!("<time title=\"{}\">{words}</time>", utc(at_secs))
}

/// The frame's tab bar, the current tab marked, in the order a swipe moves through them; and,
/// for `app.js` to show, the install banner for iPhone or Android and the Go to sheet.
/// `app.js` fills in the Approvals tab's count.
fn tabs(tab: Tab, push: bool, site: &Site) -> (String, String) {
    let words = &site.messages.app;
    let links: String = [
        (Tab::Home, "/app", &words.tab_home),
        (Tab::Boards, "/app/boards", &words.tab_boards),
        (Tab::Approvals, "/approvals", &words.tab_approvals),
        (Tab::Machines, "/app/machines", &words.tab_machines),
        (Tab::Me, "/app/me", &site.messages.me.tab),
    ]
    .iter()
    .map(|(this, href, label)| {
        let current = if *this == tab {
            " aria-current=\"page\""
        } else {
            ""
        };
        let badge = if *this == Tab::Approvals {
            "<span class=\"badge\" id=\"approvals-badge\" hidden></span>"
        } else {
            ""
        };
        format!(
            "<a href=\"{href}\"{current}>{}<span class=\"tab-label\">{}</span>{badge}</a>",
            tab_icon(*this),
            escape(label)
        )
    })
    .collect();
    let banner = if !push {
        format!(
            "<p class=\"install\" id=\"install\" hidden><span data-os=\"iphone\" hidden>{}</span>\
<span data-os=\"android\" hidden>{} <button id=\"install-go\" type=\"button\">{}</button></span></p>",
            escape(&words.install_iphone),
            escape(&words.install_android),
            escape(&words.install_button)
        )
    } else {
        String::new()
    };
    (
        format!("<nav class=\"tabs\">{links}</nav>{}", focus_sheet(site)),
        banner,
    )
}

/// A workflow's page (`workflow.rs`): its own script, which follows the steps, and the
/// passkey script while the account can be secured there, and the phone's (with the app's
/// manifest) while a phone can be turned on there. All from this origin.
pub fn workflow(
    status: StatusCode,
    title: &str,
    body: &str,
    passkey: bool,
    push: bool,
) -> Response {
    let kind = Kind::Workflow { passkey, push };
    let mut response = render(status, &named(title), body, kind, "");
    // Its forms post here: the browser sends a POST's true Origin only under `same-origin`.
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    response
}

/// A page that runs one of the hub's own scripts (`/assets/passkey.js`), loaded from this
/// origin and talking only to it.
pub fn scripted(status: StatusCode, title: &str, body: &str, script: &'static str) -> Response {
    render(status, &named(title), body, Kind::Script(script), "")
}

/// A sign-in page, where a phone that is not signed in lands: the app installs from here
/// too (`pages/head.rs`).
pub fn sign_in(title: &str, body: &str) -> Response {
    let kind = Kind::SignIn { script: None };
    render(StatusCode::OK, &named(title), body, kind, "")
}

/// The one-owner hub's sign-in page, which can also sign in with a passkey (its script).
pub fn passkey_sign_in(title: &str, body: &str) -> Response {
    let script = Some("/assets/passkey.js");
    render(
        StatusCode::OK,
        &named(title),
        body,
        Kind::SignIn { script },
        "",
    )
}

/// A short page that says what happened and what to do next.
pub fn message(
    status: StatusCode,
    title: &str,
    text: &str,
    action: Option<(&str, &str)>,
) -> Response {
    let action = action
        .map(|(href, label)| {
            format!(
                "<p><a class=\"button\" href=\"{}\">{}</a></p>",
                escape(href),
                escape(label)
            )
        })
        .unwrap_or_default();
    html(
        status,
        title,
        &format!("<h1>{}</h1><p>{}</p>{action}", escape(title), escape(text)),
    )
}

/// `/` for someone not signed in: the product page (`landing.rs`), its words and sign-up buttons
/// as how a stranger gets in says (`door`). A hub nobody owns offers only the claim. The MCP
/// address (`mcp`) is this hub's own endpoint, never a hosted one. Its head carries what staff
/// set for it in Cloud Admin › Site (`edits`).
pub fn home(front: Front, door: &Door, public_url: &str, mcp: &str, edits: &Edits) -> Response {
    let (title, body) = crate::site::web::landing::page(&front, door, public_url, mcp);
    let site = site();
    let meta = crate::site::web::public::landing_meta(&site, front, &title, public_url, mcp, edits);
    let head = crate::site::discovery::head(&site, public_url, &meta);
    render(StatusCode::OK, &meta.title, &body, Kind::Landing, &head)
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub use devagotchi_agenticff::utc;
