//! A hosted hub's sign-in page (spec first-connect, A2): Continue with Google (and any other
//! provider), or email and password (`POST /auth/password`, `/auth/password/new`). A sign-in
//! sets `dvg_fresh`, the SHA-256 of where it returns to, for five minutes: that authorize
//! request then gives the AI app its code with no Connect page (`oauth::authorize`). Forgot
//! password (`/auth/password/forgot`) mails the email sign-in link to the account page. Its
//! Sign-up tab is what who may sign up says (`tenancy::access::Admission`, [`up_tab`]), so it
//! never offers a sign-up the hub then refuses.

use axum::{
    Form, Router,
    extract::State,
    http::{Extensions, HeaderMap, HeaderValue, StatusCode, header},
    response::Response,
    routing::{get, post},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::{
    identity::web::passkeys::HubSignIn,
    ui::web::{encode, pages, safe_return_to},
};

const FRESH: &str = "dvg_fresh";
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    In,
    Up,
}

/// The Sign-up tab this page offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpTab {
    /// None: nobody can sign up here (a hub that takes no strangers), or only with an invite on
    /// a hub with no app to take it.
    None,
    /// "Have an invite?": only an invite lets anyone in; it opens the app's sign-up page, whose
    /// code field takes the code.
    Invite,
    /// "Sign up": anyone (let in at once, or to a waiting list), on this page's form.
    Anyone,
}

/// The Sign-up tab, as who may sign up says ([`crate::commercial::tenancy::access::Admission`]).
pub fn up_tab(state: &AppState) -> UpTab {
    use crate::commercial::tenancy::access::Admission;
    match Admission::of(&state.hub.config) {
        Admission::Nobody => UpTab::None,
        Admission::InviteOnly if crate::ui::web::ui_build::sign_up(state).is_some() => {
            UpTab::Invite
        }
        Admission::InviteOnly => UpTab::None,
        Admission::WaitingList | Admission::Open => UpTab::Anyone,
    }
}

/// The tab `/auth/login?tab=` opens (`asked`), or the app's sign-up page the browser goes to
/// instead (ADR 0020): every sign-up where only an invite lets anyone in (carrying where an AI
/// app's way back goes on), and a sign-up alone; one on an AI app's way back keeps this form.
pub fn asked_tab(
    state: &AppState,
    up: UpTab,
    asked: Option<&str>,
    return_to: &str,
) -> Result<Tab, Response> {
    if asked != Some("up") || up == UpTab::None {
        return Ok(Tab::In);
    }
    let alone = return_to == crate::ui::web::ROOT;
    match crate::ui::web::ui_build::sign_up(state) {
        Some(page) if up == UpTab::Invite || alone => {
            let to = match alone {
                true => page.to_string(),
                false => format!("{page}?return_to={}", encode(return_to)),
            };
            Err(crate::ui::web::routes::see_other(&to, &[]))
        }
        _ => Ok(Tab::Up),
    }
}

fn digest(return_to: &str) -> String {
    hex::encode(Sha256::digest(return_to.as_bytes()))
}

/// The `dvg_fresh` cookie for a sign-in that returns to `return_to` (five minutes).
pub(crate) fn fresh_cookie(hub: &HubSignIn, return_to: &str) -> String {
    hub.cookie(FRESH, &digest(return_to), 300)
}

/// When this request carries a fresh sign-in for `return_to`: the cookie that ends it.
pub(crate) fn fresh(hub: &HubSignIn, headers: &HeaderMap, return_to: &str) -> Option<String> {
    (crate::ui::web::cookie_value(headers, FRESH)? == digest(return_to))
        .then(|| hub.cookie(FRESH, "", 0))
}

/// A page whose forms post here: the browser sends a POST's true Origin only under `same-origin`.
fn own_page(title: &str, body: &str) -> Response {
    let mut response = pages::sign_in(title, body);
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    response
}

/// The hosted page: provider buttons, "or", then email and password, with optional signup.
pub fn page(
    hub: &HubSignIn,
    return_to: &str,
    tab: Tab,
    notice: Option<&str>,
    up: UpTab,
) -> Response {
    let (site, e) = (hub.site(), pages::escape);
    let words = &site.messages.sign_in;
    let return_to = safe_return_to(return_to);
    let back = encode(return_to);
    let buttons = hub.providers.buttons(&site, return_to, false);
    let or = format!(
        "<p class=\"ways\">{buttons}</p><p class=\"meta\">{}</p>",
        e(&words.or)
    );
    let ways = if buttons.is_empty() {
        String::new()
    } else {
        or
    };
    // This page's own sign-up form is for anyone; an invite's sign-up is the app's page.
    let tab = if up == UpTab::Anyone { tab } else { Tab::In };
    let (action, submit, complete) = match tab {
        Tab::In => ("/auth/password", &words.submit_in, "current-password"),
        Tab::Up => ("/auth/password/new", &words.submit_up, "new-password"),
    };
    let tabs = if up != UpTab::None {
        format!(
            "<p class=\"tabs\"><a href=\"/auth/login?tab=in&amp;return_to={back}\"{in_now}>{}</a> \
<a href=\"/auth/login?tab=up&amp;return_to={back}\"{up_now}>{}</a></p>",
            e(&words.tab_in),
            e(if up == UpTab::Invite {
                &words.tab_invite
            } else {
                &words.tab_up
            }),
            in_now = if matches!(tab, Tab::In) {
                " aria-current=\"page\""
            } else {
                ""
            },
            up_now = if matches!(tab, Tab::Up) {
                " aria-current=\"page\""
            } else {
                ""
            },
        )
    } else {
        String::new()
    };
    let notice = notice.map(|text| format!("<p class=\"notice\" role=\"alert\">{}</p>", e(text)));
    let body = format!(
        "<h1>{title}</h1>{ways}{tabs}{notice}\
<form method=\"post\" action=\"{action}\"><input type=\"hidden\" name=\"return_to\" value=\"{to}\">\
<label>{email} <input type=\"{kind}\" name=\"email\" required autocomplete=\"{id}\" maxlength=\"254\"></label>\
<label>{password} <input type=\"password\" name=\"password\" required autocomplete=\"{complete}\"></label>\
<p class=\"actions\"><button class=\"button primary\" type=\"submit\">{submit}</button></p></form>\
{forgot}",
        title = e(match tab {
            Tab::In => &words.title,
            Tab::Up => &words.tab_up,
        }),
        tabs = tabs,
        notice = notice.unwrap_or_default(),
        to = e(return_to),
        email = e(match tab {
            Tab::In => &words.email_or_username,
            Tab::Up => &words.email,
        }),
        kind = if matches!(tab, Tab::In) {
            "text"
        } else {
            "email"
        },
        id = if matches!(tab, Tab::In) {
            "username"
        } else {
            "email"
        },
        password = e(&words.password),
        submit = e(submit),
        forgot = if up != UpTab::None || hub.mail().available() {
            format!(
                "<p><a href=\"/auth/password/forgot?return_to={back}\">{}</a></p>",
                e(&words.forgot)
            )
        } else {
            String::new()
        },
    );
    let heading = match tab {
        Tab::In => &words.title,
        Tab::Up => &words.tab_up,
    };
    let mut response = own_page(heading, &body);
    (
        super::session::form_may_return(&mut response, return_to),
        response,
    )
        .1
}

/// The passkey's way in on the owner's sign-in page, where a browser makes passkeys: on the
/// relying party's domain and the names under it (ADR 0011). On an IP address or another name it
/// says so plainly, and the password (or the claim) is the way in there.
pub(crate) fn passkey_way(hub: &HubSignIn, return_to: &str) -> String {
    let here = crate::deployment::hosts::paths::service::here();
    let name = here.as_ref().map_or("", |here| here.name.as_str());
    if here.is_some()
        && !crate::deployment::hosts::paths::service::passkeys_on(Some(hub.rp_id()), name)
    {
        return format!(
            "<p class=\"meta\">Passkeys work on {rp_id} and the names under it. On this address \
({name}) sign in with your password; open the hub on {rp_id} to use a passkey.</p>",
            rp_id = pages::escape(hub.rp_id()),
            name = pages::escape(name),
        );
    }
    format!(
        "<details class=\"ways\"><summary>Use a passkey instead</summary>\
<p>Use the passkey you made for this hub: your phone's or computer's fingerprint, face or PIN.</p>\
<p><button class=\"button primary\" id=\"passkey-sign-in\" data-return-to=\"{}\" disabled>Sign in with a passkey</button></p>\
<p class=\"meta\" id=\"passkey-status\" role=\"status\"></p>\
<noscript><p>Signing in with a passkey needs JavaScript for this page.</p></noscript></details>",
        pages::escape(return_to)
    )
}

/// Email/password sign-in form for an existing account, usable on a self-hosted hub too.
pub(crate) fn password_form(hub: &HubSignIn, return_to: &str) -> String {
    let words = &hub.site().messages.sign_in;
    let return_to = safe_return_to(return_to);
    let forgot = if hub.mail().available() {
        format!(
            "<p><a href=\"/auth/password/forgot?return_to={}\">{}</a></p>",
            crate::ui::web::encode(return_to),
            pages::escape(&words.forgot)
        )
    } else {
        String::new()
    };
    format!(
        "<form method=\"post\" action=\"/auth/password\"><input type=\"hidden\" name=\"return_to\" value=\"{}\">\
<label>{} <input type=\"text\" name=\"email\" required autocomplete=\"username\" maxlength=\"254\"></label>\
<label>{} <input type=\"password\" name=\"password\" required autocomplete=\"current-password\"></label>\
<p class=\"actions\"><button class=\"button\" type=\"submit\">{}</button></p></form>{}",
        pages::escape(return_to),
        pages::escape(&words.email_or_username),
        pages::escape(&words.password),
        pages::escape(&words.submit_in),
        forgot
    )
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/auth/password",
            post(|s: State<AppState>, h: HeaderMap, f: Form<Typed>| answer(s, h, f, Tab::In)),
        )
        .route(
            "/auth/password/new",
            post(|s: State<AppState>, h: HeaderMap, f: Form<Typed>| answer(s, h, f, Tab::Up)),
        )
        .route("/auth/password/forgot", get(forgot).post(forgot_sent))
}

#[derive(Deserialize)]
pub struct Typed {
    #[serde(default)]
    email: String,
    password: String,
    #[serde(default)]
    return_to: Option<String>,
}

async fn answer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Typed>,
    tab: Tab,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::ui::web::routes::not_set_up();
    };
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Sign in on this hub's own page.",
            None,
        );
    }
    // This form signs up anyone; where only an invite lets anyone in, the app's page takes it.
    let up = up_tab(&state);
    let invite_only =
        crate::commercial::tenancy::access::Admission::of(&state.hub.config).needs_invite();
    if tab == Tab::Up && up != UpTab::Anyone && invite_only {
        let words = hub.site().messages.sign_in.clone();
        return pages::message(
            StatusCode::FORBIDDEN,
            &words.tab_invite,
            &words.invite_only,
            Some(("/auth/login?tab=up", &words.tab_invite)),
        );
    }
    if tab == Tab::Up && up != UpTab::Anyone {
        return pages::message(
            StatusCode::NOT_FOUND,
            "Sign-up is not available",
            "This is a single-owner hub. Ask its owner to create an account.",
            Some(("/auth/login", "Sign in")),
        );
    }
    let return_to =
        safe_return_to(form.return_to.as_deref().unwrap_or(crate::ui::web::ROOT)).to_string();
    // A new account with nowhere else to go finishes itself first (username, name, email), as a
    // claim does; one signing in goes on to its own place.
    let return_to = if tab == Tab::Up && return_to == crate::ui::web::ROOT {
        crate::ui::web::ui_build::welcome(&state).to_string()
    } else {
        return_to
    };
    let done = match tab {
        Tab::In => {
            hub.accounts()
                .sign_in_password(&form.email, &form.password)
                .await
        }
        Tab::Up => {
            hub.accounts()
                .sign_up_password(&form.email, &form.password)
                .await
        }
    };
    let words = hub.site().messages.sign_in.clone();
    let (status, notice) = match done {
        Ok(account) => {
            // Every sign-in to the built-in account is on the hub's chain, for Cloud Admin.
            let builtin = hub.accounts().is_builtin(&account.id).await;
            let noted = match builtin {
                Ok(true) => {
                    hub.accounts()
                        .note_builtin_sign_in(&account.id, "sign-in page")
                        .await
                }
                Ok(false) => Ok(()),
                Err(error) => Err(error),
            };
            if let Err(error) = noted {
                tracing::error!(target: "hub", "account store: {}", error.message);
                return crate::ui::web::routes::unavailable();
            }
            let current = hub.who(&headers).await.ok().flatten();
            let fresh = [fresh_cookie(&hub, &return_to)];
            return super::session::open_and_return(
                &hub,
                current.as_ref(),
                &account,
                &return_to,
                &fresh,
            )
            .await;
        }
        Err(error) => match error.code.as_str() {
            "slow_down" => (StatusCode::TOO_MANY_REQUESTS, words.slow_down),
            "email_taken" => (StatusCode::BAD_REQUEST, words.taken),
            "password_short" => (
                StatusCode::BAD_REQUEST,
                words
                    .short
                    .replace("{n}", &state.hub.config.live().password_min.to_string()),
            ),
            "password_wrong" | "invalid_email" => (StatusCode::BAD_REQUEST, words.wrong),
            "account_disabled" | "sign_up_closed" => (StatusCode::FORBIDDEN, error.message),
            _ => {
                return {
                    tracing::error!(target: "hub", "account store: {}", error.message);
                    crate::ui::web::routes::unavailable()
                };
            }
        },
    };
    let mut response = page(&hub, &return_to, tab, Some(&notice), up);
    *response.status_mut() = status;
    response
}

/// Why a password reset by email is not available, from the sign-ins this hub actually has.
fn reset_unavailable(hub: &HubSignIn) -> String {
    let labels: Vec<String> = hub
        .providers
        .current()
        .iter()
        .map(|provider| provider.config.label())
        .collect();
    if labels.is_empty() {
        "Password reset isn't available by email on this hub. Sign in with the password you set when you claimed it. On the hub's host, run devagotchi hub owner to print a new setup link.".into()
    } else {
        format!(
            "Password reset isn't available by email on this hub. Sign in with {}.",
            join_or(&labels)
        )
    }
}

fn join_or(labels: &[String]) -> String {
    match labels {
        [] => String::new(),
        [one] => one.clone(),
        [first, second] => format!("{first} or {second}"),
        _ => {
            let (last, rest) = labels.split_last().expect("at least one label");
            format!("{} or {last}", rest.join(", "))
        }
    }
}

/// The hub's sign-in when it sends mail; else the page saying a reset isn't available,
/// naming the sign-ins that are configured (or the owner-link path when there are none).
fn mailing(state: &AppState) -> Result<std::sync::Arc<HubSignIn>, Response> {
    let hub = state
        .passkeys
        .clone()
        .ok_or_else(crate::ui::web::routes::not_set_up)?;
    if hub.mail().available() {
        return Ok(hub);
    }
    let words = &hub.site().messages.sign_in;
    let why = reset_unavailable(&hub);
    Err(pages::message(
        StatusCode::OK,
        &words.forgot,
        &why,
        Some(("/auth/login", &words.title)),
    ))
}

/// `GET /auth/password/forgot`: the app's reset page (a link to set a new password, ADR 0020) when
/// this hub's UI build has it; else ask for the email sign-in link, or say why not.
async fn forgot(State(state): State<AppState>) -> Response {
    if let Some(page) = crate::ui::web::ui_build::reset(state.hub.ui.as_deref()) {
        return crate::ui::web::routes::see_other(page, &[]);
    }
    let hub = match mailing(&state) {
        Ok(hub) => hub,
        Err(page) => return page,
    };
    let (words, e) = (&hub.site().messages.sign_in, pages::escape);
    let body = format!(
        "<h1>{}</h1><form method=\"post\" action=\"/auth/password/forgot\"><label>{} <input type=\"email\" \
name=\"email\" required autocomplete=\"email\" maxlength=\"254\"></label>\
<p class=\"actions\"><button class=\"button primary\" type=\"submit\">{}</button></p></form>",
        e(&words.forgot),
        e(&words.email),
        e(&words.submit_in)
    );
    own_page(&words.forgot, &body)
}

#[derive(Deserialize)]
pub struct Forgot {
    email: String,
}

/// `POST /auth/password/forgot`: the email link (`email::ask`) to the account page.
async fn forgot_sent(
    state: State<AppState>,
    headers: HeaderMap,
    extensions: Extensions,
    Form(form): Form<Forgot>,
) -> Response {
    let hub = match mailing(&state) {
        Ok(hub) => hub,
        Err(page) => return page,
    };
    let ask = super::email::Ask {
        email: form.email,
        return_to: Some("/account".into()),
        link: None,
    };
    let sent = super::email::ask(state, headers, extensions, Form(ask)).await;
    let words = &hub.site().messages.sign_in;
    match sent.status() {
        StatusCode::OK => pages::message(StatusCode::OK, &words.forgot, &words.reset_sent, None),
        _ => sent,
    }
}
