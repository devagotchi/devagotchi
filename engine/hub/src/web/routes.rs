//! The browser routes: each domain's pages from its own routes (identity, AgenticFF, machines,
//! catalog, connections, input, settings, tenancy, ops, notify, the site, offers), and the
//! shell's own: `/`, sign in and out, the account page, `/api/v1/me` (a bearer token works too,
//! for scripts and AI clients), the stylesheet and a workflow's link (`/go/<token>`).
use super::{
    ROOT,
    hosts::Part,
    pages::{self, Viewer},
    safe_return_to,
    ui_build::{landing, landing_for},
};
use crate::{
    AppState,
    identity::auth::{AuthError, Subject},
};
use crate::{
    identity::web::{
        nomen::{Exchange, SessionToken, WebLogin},
        passkeys, sign_in,
    },
    workflows::web as workflow,
};
use axum::{
    Router,
    extract::{Extension, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;

/// Every browser route. `hub_authorization` mounts the routes of the hub's own
/// authorization server for AI clients (32b) and the browser claim of a new hub (16c):
/// `/claim`, `/.well-known/oauth-authorization-server` and `/oauth/*`. It is false only in
/// `auth.mode devagotchi`, whose own authorization server (`crate::oauth`) serves `/claim`
/// and the metadata itself: axum refuses the same path twice. `customer_pages`: the hosting
/// seam's answer (`HubConfig::hosting()`), organisations on a hosted hub or a single
/// environment's local users.
pub fn router(hub_authorization: bool, customer_pages: bool) -> Router<AppState> {
    let router = Router::new()
        .route("/", get(root))
        .route("/account", get(account))
        .route("/signed-out", get(signed_out))
        .route("/auth/login", get(login))
        .route("/auth/callback", get(callback))
        .route("/auth/logout", post(logout))
        .route("/auth/password/set", post(set_password))
        .route("/api/v1/me", get(me))
        .route("/assets/hub.css", get(super::style::css))
        // The phone control app's frame and home (`app/`).
        .merge(super::app::routes())
        .merge(crate::tenancy::web::people_routes(customer_pages))
        // Each domain's pages, from its own `web`, and the typed endpoints of those without.
        .merge(super::http::routes())
        .merge(crate::identity::web::routes())
        .merge(crate::agenticff::web::routes())
        .merge(crate::machines::web::routes())
        .merge(crate::catalog::web::routes())
        .merge(crate::settings::web::routes())
        .merge(crate::tenancy::web::routes())
        .merge(crate::ops::web::routes())
        .merge(crate::notify::web::routes())
        .merge(crate::site::web::routes())
        .merge(crate::offers::web::routes()) // the one-tap link to the site's network
        // A workflow's link (`workflows/web`).
        .route("/go/{token}", get(workflow::page))
        .route("/go/{token}/status", get(workflow::status))
        .route("/go/{token}/command", post(workflow::command))
        .route("/go/{token}/phone", post(workflow::phone))
        .route("/go/{token}/keep", post(workflow::keep))
        .route("/go/{token}/client", post(workflow::client))
        .route("/assets/workflow.js", get(workflow::script));
    if !hub_authorization {
        return router;
    }
    router.merge(crate::identity::web::authorization_routes())
}

#[derive(Deserialize)]
pub(crate) struct LoginQuery {
    pub(crate) return_to: Option<String>,
    /// On a hosted hub's sign-in page: `up` shows Sign up.
    #[serde(default)]
    pub(crate) tab: Option<String>,
}

#[derive(Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// Who the browser's session belongs to: a hub account's session, or (in Nomen mode) a
/// session whose token is checked against Nomen like any bearer token.
pub(crate) enum Who {
    Person(Subject),
    SignedOut,
    Unavailable,
    /// This hub has no browser sign-in.
    NotSetUp,
}

pub(crate) fn see_other(location: &str, cookies: &[String]) -> Response {
    let mut response = StatusCode::SEE_OTHER.into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(location) {
        headers.insert(header::LOCATION, value);
    }
    for cookie in cookies {
        if let Ok(value) = HeaderValue::from_str(cookie) {
            headers.append(header::SET_COOKIE, value);
        }
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

pub(crate) fn not_set_up() -> Response {
    pages::message(
        StatusCode::NOT_FOUND,
        "Browser sign-in is not set up",
        "This hub has no web sign-in configured. AI clients still connect at /mcp.",
        None,
    )
}

pub(crate) fn unavailable() -> Response {
    pages::message(
        StatusCode::SERVICE_UNAVAILABLE,
        "Sign-in is unavailable",
        "The hub could not check your sign-in just now. Your access has not changed; try again in a minute.",
        Some(("/account", "Try again")),
    )
}

pub(crate) async fn who(state: &AppState, headers: &HeaderMap) -> Who {
    if let Some(hub) = &state.passkeys {
        return match hub.who(headers).await {
            Ok(Some(subject)) => Who::Person(subject),
            Ok(None) => Who::SignedOut,
            Err(()) => Who::Unavailable,
        };
    }
    let Some(web) = &state.web else {
        return Who::NotSetUp;
    };
    nomen_who(state, web, headers).await
}

/// Whether this request carries a live session, without asking any other service.
pub(crate) async fn signed_in(state: &AppState, headers: &HeaderMap) -> bool {
    match (&state.passkeys, &state.web) {
        (Some(hub), _) => hub.signed_in(headers).await,
        (None, Some(web)) => web.signed_in(headers).await,
        (None, None) => false,
    }
}

async fn nomen_who(state: &AppState, web: &WebLogin, headers: &HeaderMap) -> Who {
    let token = match web.token(headers).await {
        SessionToken::Token(token) => token,
        SessionToken::None => return Who::SignedOut,
        SessionToken::Unavailable => return Who::Unavailable,
    };
    match state.verifier.verify(&token).await {
        Ok(subject) => Who::Person(subject),
        Err(AuthError::Invalid(why)) => {
            crate::identity::bearer::log_refusal(why);
            web.end_session(headers).await;
            Who::SignedOut
        }
        Err(AuthError::Unavailable(why)) => {
            crate::identity::bearer::log_unavailable(&why);
            Who::Unavailable
        }
    }
}

/// `/`: the landing page. A hub that can be claimed offers only the claim; otherwise it says
/// what the site's product is and where AIs connect, and offers one Sign in instead of
/// sending a stranger straight to an identity provider. Signed in, each person goes to their
/// own place ([`landing_for`], launch 1.4). With hosts of its own (`hosts`), the landing page
/// is the site's: a visitor on the app's host is sent there, and a person signed in on the
/// site to the app.
async fn root(
    State(state): State<AppState>,
    on: Option<Extension<Part>>,
    headers: HeaderMap,
) -> Response {
    let config = &state.hub.config;
    let on = on.map(|Extension(part)| part);
    let front = |page: pages::Front| match on {
        Some(Part::App) => see_other(&format!("{}{ROOT}", config.site_url()), &[]),
        _ => pages::home(page, &config.public_url, &config.mcp_endpoint()),
    };
    let arrive = |path: &str| match on {
        Some(part) if part != Part::App => {
            let app = config.public_url.trim_end_matches('/');
            see_other(&format!("{app}{path}"), &[])
        }
        _ => see_other(path, &[]),
    };
    if let Some(hub) = &state.passkeys {
        // A hosted hub is never claimed: its page gets people started.
        let hosted = config.hosting().takes_strangers();
        if !hosted {
            match hub.claimable().await {
                Ok(true) => return front(pages::Front::Unclaimed),
                Ok(false) => {}
                Err(()) => return unavailable(),
            }
        }
        return match hub.who(&headers).await {
            Ok(Some(subject)) => arrive(landing_for(&state, &subject.id)),
            Ok(None) if hosted => front(pages::Front::Hosted),
            Ok(None) => front(pages::Front::Passkeys),
            Err(()) => unavailable(),
        };
    }
    if signed_in(&state, &headers).await {
        arrive(landing(&state))
    } else if state.web.is_some() {
        front(pages::Front::Nomen)
    } else {
        see_other("/docs", &[])
    }
}

async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoginQuery>,
) -> Response {
    // A hosted hub: Google, or an email and a password (`sign_in.rs`). The owner's own
    // hub keeps its passkey page.
    if let Some(hub) = state
        .passkeys
        .clone()
        .filter(|_| state.hub.config.hosting().takes_strangers())
    {
        let return_to = safe_return_to(query.return_to.as_deref().unwrap_or(ROOT));
        if hub.signed_in(&headers).await {
            return see_other(return_to, &[]);
        }
        let tab = if query.tab.as_deref() == Some("up") {
            sign_in::Tab::Up
        } else {
            sign_in::Tab::In
        };
        return sign_in::page(&hub, return_to, tab, None, true);
    }
    if state.passkeys.is_some() {
        return passkeys::login(State(state), headers, Query(query)).await;
    }
    let Some(web) = state.web.clone() else {
        return not_set_up();
    };
    let (login_state, url) = web.begin(query.return_to.as_deref().unwrap_or(ROOT));
    let cookie = web.cookie(
        web.login_cookie(),
        &login_state,
        crate::identity::web::nomen::LOGIN_TTL.as_secs(),
    );
    see_other(&url, &[cookie])
}

async fn callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CallbackQuery>,
) -> Response {
    let Some(web) = state.web.clone() else {
        return not_set_up();
    };
    let start_again = Some(("/auth/login", "Sign in again"));
    if let Some(error) = &query.error {
        // OAuth error codes are `[a-z_]`; anything else in the URL is dropped, not shown.
        let error: String = error
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(64)
            .collect();
        return pages::message(
            StatusCode::BAD_REQUEST,
            "Sign-in did not finish",
            &format!(
                "{} ended the sign-in ({error}).",
                state.hub.config.site().label("nomen", "Nomen")
            ),
            start_again,
        );
    }
    let (Some(code), Some(returned)) = (query.code, query.state) else {
        return pages::message(
            StatusCode::BAD_REQUEST,
            "Sign-in did not finish",
            "Nomen sent no code back.",
            start_again,
        );
    };
    // The state must be the one this browser started with, and it works once.
    let stale = pages::message(
        StatusCode::BAD_REQUEST,
        "This sign-in expired",
        "This sign-in link expired, was already used, or was started in another browser.",
        start_again,
    );
    if web.login_state(&headers).as_deref() != Some(returned.as_str()) {
        return stale;
    }
    let Some(pending) = web.take(&returned) else {
        return stale;
    };
    let tokens = match web.exchange(&code, &pending).await {
        Ok(tokens) => tokens,
        Err(Exchange::Refused) => return stale,
        Err(Exchange::Unavailable(why)) => {
            crate::identity::bearer::log_unavailable(&why);
            return unavailable();
        }
    };
    match state.verifier.verify(&tokens.access_token).await {
        Ok(_) => {}
        Err(AuthError::Invalid(why)) => {
            crate::identity::bearer::log_refusal(why);
            return pages::message(
                StatusCode::FORBIDDEN,
                "This sign-in is not accepted here",
                &format!(
                    "Your {} account signed in, but this hub does not accept that sign-in. Ask the hub's owner.",
                    state.hub.config.site().label("nomen", "Nomen")
                ),
                None,
            );
        }
        Err(AuthError::Unavailable(why)) => {
            crate::identity::bearer::log_unavailable(&why);
            return unavailable();
        }
    }
    let (id, lasts) = match web.open_session(tokens).await {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("devagotchi-hub: session store: {}", error.message);
            return unavailable();
        }
    };
    see_other(
        &pending.return_to,
        &[
            web.cookie(web.session_cookie(), &id, lasts.as_secs()),
            web.cookie(web.login_cookie(), "", 0),
        ],
    )
}

async fn account(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match who(&state, &headers).await {
        Who::Person(subject) => {
            let machines = state.hub.machine_status(&subject).await;
            // A tenant's own history, on a hub with its own accounts: its chain only.
            let events = match (&state.passkeys, &subject.tenant) {
                (Some(hub), Some(tenant)) => {
                    hub.accounts().events(tenant, 12).await.unwrap_or_default()
                }
                _ => Vec::new(),
            };
            let linked = match &state.passkeys {
                Some(hub) => hub
                    .accounts()
                    .identities_of(&subject.id)
                    .await
                    .unwrap_or_default(),
                None => Vec::new(),
            };
            let mut ways = state
                .passkeys
                .as_ref()
                .map(|hub| hub.linking_ways())
                .unwrap_or_default();
            // A signed-in, durable account may create local credentials without an
            // external identity provider or a verified mailbox.
            if state.passkeys.is_some() && subject.provisional_until.is_none() {
                ways.push_str(&set_password_form());
            }
            // Early access and plans, on a hosted hub.
            let access = subject
                .access
                .as_ref()
                .filter(|_| state.hub.config.hosting().serves_customer_pages());
            let plan = state.hub.held_plan(&subject);
            pages::account(
                &Viewer {
                    subject: &subject.id,
                    name: subject.name.as_deref(),
                    owner: state.hub.config.is_owner(&subject.id),
                    hub_account: state.passkeys.is_some(),
                    unsecured_until: subject
                        .provisional_until
                        .filter(|_| state.passkeys.is_some()),
                    events: &events,
                    ways: &ways,
                    linked: &linked,
                    access,
                    plan: plan.as_ref().map(|plan| plan.name.as_str()),
                    // The hosted hub's staff (operators and staff roles): the way to the operator page.
                    operator: state.passkeys.is_some() && state.hub.config.is_staff(&subject.id),
                },
                &machines,
            )
        }
        Who::SignedOut => see_other("/auth/login?return_to=/account", &[]),
        Who::Unavailable => unavailable(),
        Who::NotSetUp => not_set_up(),
    }
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    // Another site cannot sign you out, here or in your browser.
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Sign out from this hub's own page",
            "That sign-out came from another site, so nothing was changed.",
            Some(("/account", "Your account")),
        );
    }
    if let Some(hub) = state.passkeys.clone() {
        hub.end_session(&headers).await;
        return see_other("/signed-out", &[hub.cookie(hub.session_cookie(), "", 0)]);
    }
    let Some(web) = state.web.clone() else {
        return not_set_up();
    };
    web.end_session(&headers).await;
    see_other("/signed-out", &[web.cookie(web.session_cookie(), "", 0)])
}

async fn signed_out(State(state): State<AppState>) -> Response {
    let site = state.hub.config.site();
    let text = if state.passkeys.is_some() {
        format!(
            "You are signed out of this {} hub. Your passkey stays on your device for next time.",
            site.name()
        )
    } else {
        let provider = site.label("nomen", "Nomen");
        format!(
            "You are signed out of this {} hub. Your {provider} account stays signed in at {provider}.",
            site.name()
        )
    };
    pages::message(
        StatusCode::OK,
        "You are signed out",
        &text,
        Some(("/auth/login", "Sign in again")),
    )
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let json_error = |status: StatusCode, code: &str| {
        let mut response =
            (status, axum::Json(serde_json::json!({ "error": code }))).into_response();
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        response
    };
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            value
                .strip_prefix("Bearer ")
                .or_else(|| value.strip_prefix("bearer "))
        })
        .map(str::trim);
    let subject = match bearer {
        Some(token) => match state.verifier.verify(token).await {
            Ok(subject) => subject,
            Err(AuthError::Invalid(why)) => {
                crate::identity::bearer::log_refusal(why);
                return json_error(StatusCode::UNAUTHORIZED, "invalid_token");
            }
            Err(AuthError::Unavailable(_)) => {
                return json_error(StatusCode::SERVICE_UNAVAILABLE, "issuer_unavailable");
            }
        },
        None => match who(&state, &headers).await {
            Who::Person(subject) => subject,
            Who::SignedOut | Who::NotSetUp => {
                return json_error(StatusCode::UNAUTHORIZED, "signed_out");
            }
            Who::Unavailable => {
                return json_error(StatusCode::SERVICE_UNAVAILABLE, "issuer_unavailable");
            }
        },
    };
    let machines = state.hub.machine_status(&subject).await;
    let access = subject.access.as_ref().map(|access| {
        serde_json::json!({
            "state": if access.waiting { "waiting" } else { "admitted" },
            "waiting_since": access.waiting_since.filter(|_| access.waiting),
            "plan": state.hub.held_plan(&subject).map(|plan| plan.id),
        })
    });
    let mut response = axum::Json(serde_json::json!({
        "subject": subject.id,
        "via": subject.via,
        "name": subject.name,
        "owner": state.hub.config.is_owner(&subject.id),
        "access": access,
        "machines": machines,
    }))
    .into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// The account page's Set a password form (a hosted hub, `sign_in.rs`).
fn set_password_form() -> String {
    let words = &pages::site().messages.sign_in;
    format!(
        "<form method=\"post\" action=\"/auth/password/set\" id=\"password\">\
<label>Login email <input type=\"email\" name=\"email\" required autocomplete=\"email\" maxlength=\"254\"></label>\
<p class=\"meta\">This is a login name, not a verified email address. Email recovery works only \
after you prove mailbox access using a sign-in link.</p>\
<label>Current password, if you have one <input type=\"password\" name=\"current\" autocomplete=\"current-password\"></label>\
<label>{} <input type=\"password\" name=\"password\" required autocomplete=\"new-password\"></label>\
<p class=\"actions\"><button class=\"button\" type=\"submit\">{}</button></p></form>",
        pages::escape(&words.password),
        pages::escape(&words.set_password)
    )
}

#[derive(Deserialize)]
struct NewPassword {
    email: String,
    password: String,
    #[serde(default)]
    current: String,
}

/// `POST /auth/password/set`: the signed-in account's password, set or changed, by the rule
/// the Security page keeps (`Accounts::change_password`): the current one unless this browser
/// signed in within 10 minutes, and every other session ends.
async fn set_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<NewPassword>,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return not_set_up();
    };
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Set it on this hub's own page.",
            None,
        );
    }
    let person = match hub.who(&headers).await {
        Ok(Some(person)) => person,
        Ok(None) => return see_other("/auth/login?return_to=/account", &[]),
        Err(()) => return unavailable(),
    };
    let words = pages::site().messages.sign_in.clone();
    let token = super::cookie_value(&headers, hub.session_cookie()).unwrap_or_default();
    let current = Some(form.current.as_str()).filter(|typed| !typed.is_empty());
    match hub
        .accounts()
        .change_password(&person.id, &form.email, &form.password, current, &token)
        .await
    {
        Ok(()) => pages::message(
            StatusCode::OK,
            &words.set_password,
            "Done.",
            Some(("/account", "Your account")),
        ),
        Err(error) if error.code == "password_short" => pages::message(
            StatusCode::BAD_REQUEST,
            &words.set_password,
            &words
                .short
                .replace("{n}", &state.hub.config.live().password_min.to_string()),
            Some(("/account", "Back")),
        ),
        Err(error) if error.code == "email_taken" => pages::message(
            StatusCode::CONFLICT,
            &words.set_password,
            &words.taken,
            Some(("/account", "Back")),
        ),
        Err(error) if error.code == "invalid_email" => pages::message(
            StatusCode::BAD_REQUEST,
            &words.set_password,
            &error.message,
            Some(("/account", "Back")),
        ),
        Err(error) if error.code == "password_wrong" || error.code == "reauth_required" => {
            let said = if error.code == "password_wrong" {
                "Your current password is wrong."
            } else {
                "Enter your current password to change it."
            };
            pages::message(
                StatusCode::FORBIDDEN,
                &words.set_password,
                said,
                Some(("/account", "Back")),
            )
        }
        Err(error) if error.code == "sign_in_required" => {
            see_other("/auth/login?return_to=/account", &[])
        }
        Err(error) if error.code == "no_email" => pages::message(
            StatusCode::BAD_REQUEST,
            &words.set_password,
            &error.message,
            Some(("/account", "Back")),
        ),
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            unavailable()
        }
    }
}
