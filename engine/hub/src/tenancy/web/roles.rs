//! Staff roles on a hosted hub's pages (`identity::accounts::roles`): one account, the roles it
//! holds, and a way in that shows only to those who hold one.
//!
//! - `/account/role#<token>`: the page a one-time role link opens. Its token is after `#`,
//!   which no browser sends: `/assets/role.js` keeps it in this tab's session storage, so it
//!   survives signing in or up first, and puts it in the form. Taking the role needs an
//!   account that is secured (a password, a passkey or a linked sign-in). Then the account
//!   page leads to the operator page, and the account keeps its own space.
//! - The Staff section of `/operator`: who holds which role, and for an operator a one-time
//!   staff or operator link (shown once) and a way to take a role away. Staff see the page;
//!   a change they try is answered "only an operator can change this".
//! - Posts are taken only from this hub's own pages (`same_origin`); every word is the site's
//!   (`messages.roles`, `site/roles_copy.rs`).

use axum::{
    Form, Router,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;

use crate::{
    AppState,
    agenticff::web::approvals::same_origin,
    identity::{
        Subject,
        accounts::{LINK_TTL_SECS, roles::Role},
    },
    site::{Ctx, Site},
    web::{
        pages::{self, escape, utc},
        routes::{Who, see_other, unavailable, who},
    },
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/account/role", get(take_page).post(take))
        .route("/assets/role.js", get(script))
        .route("/operator/role-link", post(make_link))
        .route("/operator/role-remove", post(remove))
}

/// What a role is called on the pages.
fn role_name(site: &Site, role: Role) -> &str {
    match role {
        Role::Operator => &site.messages.roles.operator,
        Role::Staff => &site.messages.roles.staff,
    }
}

/// A signed-in person on this hosted hub's staff: what may see the operator page.
pub(crate) async fn staff(state: &AppState, headers: &HeaderMap) -> Option<Subject> {
    if !state.hub.config.multi_tenant() {
        return None;
    }
    let hub = state.passkeys.as_ref()?;
    // The panel's own session (ADR 0011), never the same person's session as a customer.
    let subject = hub.staff_who(headers).await.ok().flatten()?;
    is_staff(state, &subject.id).then_some(subject)
}

/// Who runs this hub, behind a request to one of the panel's endpoints: on a hosted hub a staff
/// member by the panel's own session (its own cookie, ADR 0011), else (a hub with one owner) the
/// person by their session. A customer's session is theirs, so the panel answers them as it
/// answers anyone not on the staff (with nothing); `Who::SignedOut` when there is no session, or a
/// staff member's session as a customer alone: they sign in again for the panel.
pub(crate) async fn runner(state: &AppState, headers: &HeaderMap) -> crate::web::routes::Who {
    use crate::web::routes::Who;
    if !state.hub.config.hosting().keeps_staff_sessions() {
        return crate::web::routes::who(state, headers).await;
    }
    let Some(hub) = state.passkeys.as_ref() else {
        return Who::NotSetUp;
    };
    match hub.staff_who(headers).await {
        Ok(Some(subject)) => Who::Person(subject),
        Ok(None) => match hub.who(headers).await {
            Ok(Some(subject)) if !is_staff(state, &subject.id) => Who::Person(subject),
            Ok(_) => Who::SignedOut,
            Err(()) => Who::Unavailable,
        },
        Err(()) => Who::Unavailable,
    }
}

/// Whether `id` is on this hosted hub's staff: an operator, or an account holding any role
/// (`crate::authz`: Admin, Billing, Support, Operations, Read-only, or one of the hub's own). What
/// each may do there is its permissions' to say (`tenancy::console::http::can`).
pub(crate) fn is_staff(state: &AppState, id: &str) -> bool {
    let config = &state.hub.config;
    config.is_staff(id)
        || (config.hosting().is_hosted()
            && state
                .passkeys
                .as_ref()
                .is_some_and(|hub| hub.accounts().authz().holds_any(id)))
}

/// The operator behind a change: an operator goes on; staff are told only an operator can
/// change it; anyone else gets the empty 404 an unknown path gets.
pub(crate) async fn acting(state: &AppState, headers: &HeaderMap) -> Result<Subject, Response> {
    let Some(subject) = staff(state, headers).await else {
        return Err(super::operator::hidden());
    };
    if state.hub.config.is_operator(&subject.id) {
        Ok(subject)
    } else {
        let site = pages::site();
        Err(pages::message(
            StatusCode::FORBIDDEN,
            &site.messages.operator.title,
            &site.messages.roles.needs_operator,
            Some(("/operator", &site.messages.operator.title)),
        ))
    }
}

/// The operator page's Staff section: who holds which role, and, for an operator, the links
/// and the way to take a role away.
pub(crate) async fn section(state: &AppState, site: &Site, me: &Subject) -> Result<String, ()> {
    let copy = &site.messages.roles;
    let hub = state.passkeys.as_ref().ok_or(())?;
    let accounts = hub.accounts();
    let holders = accounts.role_holders().await.map_err(|error| {
        eprintln!("devagotchi-hub: account store: {}", error.message);
    })?;
    let operator = state.hub.config.is_operator(&me.id);
    let mut rows = String::new();
    for holder in &holders {
        let shown = match accounts.get(&holder.account).await {
            Ok(Some(account)) if !account.name.is_empty() => account.name,
            _ => holder.account.clone(),
        };
        let shown = if holder.account == me.id {
            format!("{} ({})", escape(&shown), escape(&copy.you))
        } else {
            escape(&shown)
        };
        let by = if holder.granted_by == "server" {
            escape(&copy.server)
        } else if holder.granted_by == me.id {
            escape(&copy.you)
        } else {
            escape(&holder.granted_by)
        };
        let action = if operator {
            format!(
                "<form method=\"post\" action=\"/operator/role-remove\"><input type=\"hidden\" name=\"account\" value=\"{}\">\
<input type=\"hidden\" name=\"role\" value=\"{}\"><button class=\"deny\" type=\"submit\">{}</button></form>",
                escape(&holder.account),
                holder.role.as_str(),
                escape(&copy.remove),
            )
        } else {
            String::new()
        };
        rows.push_str(&format!(
            "<tr><td>{shown}</td><td>{}</td><td>{by}</td><td>{}</td><td>{action}</td></tr>",
            escape(role_name(site, holder.role)),
            escape(&utc(holder.granted_at)),
        ));
    }
    let table = if holders.is_empty() {
        format!(
            "<p class=\"note\" id=\"staff-none\">{}</p>",
            escape(&copy.none)
        )
    } else {
        format!(
            "<table id=\"staff\"><thead><tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th></th></tr></thead><tbody>{rows}</tbody></table>",
            escape(&copy.account),
            escape(&copy.role),
            escape(&copy.given_by),
            escape(&copy.since),
        )
    };
    let make = if operator {
        format!(
            "<form method=\"post\" action=\"/operator/role-link\" class=\"row\">\
<button class=\"button\" type=\"submit\" name=\"role\" value=\"staff\" id=\"make-staff\">{}</button>\
<button class=\"button\" type=\"submit\" name=\"role\" value=\"operator\" id=\"make-operator\">{}</button></form>",
            escape(&copy.make_staff),
            escape(&copy.make_operator),
        )
    } else {
        String::new()
    };
    Ok(format!(
        "<h2 id=\"staff-title\">{}</h2><p class=\"meta\">{}</p>{table}{make}",
        escape(&copy.title),
        escape(&copy.text),
    ))
}

#[derive(Deserialize)]
pub struct RoleField {
    role: String,
}

/// An operator makes a one-time role link; the page shows it once.
pub async fn make_link(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(field): Form<RoleField>,
) -> Response {
    let operator = match acting(&state, &headers).await {
        Ok(subject) => subject,
        Err(response) => return response,
    };
    if !same_origin(&headers, &state.hub.config) {
        return super::operator::not_from_here();
    }
    let Some(role) = Role::parse(&field.role) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(hub) = &state.passkeys else {
        return unavailable();
    };
    let token = match hub.accounts().issue_role_link(role, &operator.id).await {
        Ok(token) => token,
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            return unavailable();
        }
    };
    let site = pages::site();
    let copy = &site.messages.roles;
    let link = format!(
        "{}/account/role#{token}",
        state.hub.config.public_url.trim_end_matches('/')
    );
    let ctx = Ctx::new(&site)
        .with("role", role_name(&site, role))
        .with("minutes", (LINK_TTL_SECS / 60).to_string());
    let title = ctx.plain(&copy.link_title);
    let body = format!(
        "<h1>{}</h1><p>{}</p><p><code id=\"role-link\">{}</code></p><p><a class=\"button\" href=\"/operator\">{}</a></p>",
        escape(&title),
        escape(&ctx.plain(&copy.link_text)),
        escape(&link),
        escape(&site.messages.operator.title),
    );
    let mut response = pages::html(StatusCode::OK, &title, &body);
    no_store(&mut response);
    response
}

#[derive(Deserialize)]
pub struct RemoveFields {
    account: String,
    role: String,
}

/// An operator takes a role away.
pub async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(fields): Form<RemoveFields>,
) -> Response {
    let operator = match acting(&state, &headers).await {
        Ok(subject) => subject,
        Err(response) => return response,
    };
    if !same_origin(&headers, &state.hub.config) {
        return super::operator::not_from_here();
    }
    let Some(role) = Role::parse(&fields.role) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(hub) = &state.passkeys else {
        return unavailable();
    };
    match hub
        .accounts()
        .remove_role(&fields.account, role, &operator.id)
        .await
    {
        Ok(_) => {
            state.hub.config.know_role(&fields.account, role, false);
            see_other("/operator?done=role", &[])
        }
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            unavailable()
        }
    }
}

/// The page a role link opens: signed in and secured, a button that takes the role; signed
/// out, the way to sign in or up first and come back.
pub async fn take_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !state.hub.config.multi_tenant() {
        return super::operator::hidden();
    }
    let site = pages::site();
    let copy = &site.messages.roles;
    let body = match who(&state, &headers).await {
        Who::Person(subject) if subject.provisional_until.is_some() => format!(
            "<h1>{}</h1><p>{}</p><p class=\"note\" id=\"role-unsecured\">{}</p><p><a class=\"button primary\" href=\"/account\">{}</a></p>",
            escape(&copy.take_title),
            escape(&copy.take_text),
            escape(&copy.take_unsecured),
            escape(&copy.account_page),
        ),
        Who::Person(_) => format!(
            "<h1>{}</h1><p>{}</p><p class=\"note\" id=\"role-missing\" hidden>{}</p>\
<form method=\"post\" action=\"/account/role\" id=\"role-form\"><input type=\"hidden\" name=\"token\" id=\"role-token\">\
<button class=\"button primary\" type=\"submit\" id=\"role-take\">{}</button></form>",
            escape(&copy.take_title),
            escape(&copy.take_text),
            escape(&copy.take_missing),
            escape(&copy.take_button),
        ),
        Who::SignedOut => format!(
            "<h1>{}</h1><p>{}</p><p class=\"note\">{}</p>\
<p><a class=\"button primary\" href=\"/auth/login?tab=in&amp;return_to=%2Faccount%2Frole\" id=\"role-sign-in\">{}</a> \
<a class=\"button\" href=\"/auth/login?tab=up&amp;return_to=%2Faccount%2Frole\" id=\"role-sign-up\">{}</a></p>",
            escape(&copy.take_title),
            escape(&copy.take_text),
            escape(&copy.take_signed_out),
            escape(&copy.take_sign_in),
            escape(&copy.take_sign_up),
        ),
        Who::Unavailable | Who::NotSetUp => return unavailable(),
    };
    let mut response = pages::scripted(StatusCode::OK, &copy.take_title, &body, "/assets/role.js");
    no_store(&mut response);
    response
}

#[derive(Deserialize)]
pub struct TokenField {
    token: String,
}

/// Take the role a link gives, for the signed-in, secured account; then the operator page.
pub async fn take(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(field): Form<TokenField>,
) -> Response {
    if !state.hub.config.multi_tenant() {
        return super::operator::hidden();
    }
    let site = pages::site();
    let copy = &site.messages.roles;
    if !same_origin(&headers, &state.hub.config) {
        return super::operator::not_from_here();
    }
    let subject = match who(&state, &headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut => return see_other("/account/role", &[]),
        Who::Unavailable | Who::NotSetUp => return unavailable(),
    };
    if subject.provisional_until.is_some() {
        return pages::message(
            StatusCode::CONFLICT,
            &copy.take_title,
            &copy.take_unsecured,
            Some(("/account", &copy.take_title)),
        );
    }
    let Some(hub) = &state.passkeys else {
        return unavailable();
    };
    match hub
        .accounts()
        .spend_role_link(&field.token, &subject.id)
        .await
    {
        Ok(role) => {
            state.hub.config.know_role(&subject.id, role, true);
            // The operator console (`ui/src/routes/(cloud)/cloud/`).
            see_other("/cloud/customers/accounts", &[])
        }
        Err(error) if error.code == "invalid_link" => pages::message(
            StatusCode::CONFLICT,
            &copy.take_title,
            &error.message,
            Some(("/account", &copy.take_title)),
        ),
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            unavailable()
        }
    }
}

pub async fn script() -> Response {
    let mut response = include_str!("../../web/assets/role.js").into_response();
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

fn no_store(response: &mut Response) {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
}
