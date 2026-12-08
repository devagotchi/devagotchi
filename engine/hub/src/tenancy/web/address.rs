//! `/account/address`, on a hosted hub: where a person's AI apps reach their hub (each address
//! their tenant holds, `crate::tenancy::hosts`, else the hub's own), and taking a username for
//! it where their plan gives one (C13). Every word is the site's (`messages.json` `address`).

use axum::{
    Form,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;

use crate::{
    AppState,
    agenticff::web::approvals::same_origin,
    identity::Subject,
    site::Ctx,
    tenancy::hosts::{HostKind, http::base_url, store::hosts_of},
    web::{
        pages::{self, escape},
        routes::{see_other, unavailable},
    },
};

const PATH: &str = "/account/address";

/// The signed-in person on a hosted hub with its own accounts; any other hub has no such page.
async fn person(state: &AppState, headers: &HeaderMap) -> Result<Subject, Response> {
    let hub = (state.passkeys.as_ref())
        .filter(|_| state.hub.config.multi_tenant())
        .ok_or_else(super::operator::hidden)?;
    match hub.who(headers).await {
        Ok(Some(subject)) => Ok(subject),
        Ok(None) => Err(see_other(&format!("/auth/login?return_to={PATH}"), &[])),
        Err(()) => Err(unavailable()),
    }
}

pub async fn page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let subject = match person(&state, &headers).await {
        Ok(subject) => subject,
        Err(response) => return response,
    };
    let (Some(hub), Some(tenant)) = (&state.passkeys, subject.tenant.as_deref()) else {
        return super::operator::hidden();
    };
    let hosts = match hosts_of(hub.accounts().store(), tenant).await {
        Ok(hosts) => hosts,
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            return unavailable();
        }
    };
    let config = &state.hub.config;
    let site = pages::site();
    let copy = &site.messages.address;
    let ctx = Ctx::new(&site);
    // Where AI apps connect: each address the tenant holds, else the hub's own.
    let bases: Vec<String> = if hosts.is_empty() {
        vec![config.public_url.trim_end_matches('/').to_string()]
    } else {
        (hosts.iter())
            .map(|(host, _)| base_url(host, &config.public_url))
            .collect()
    };
    let addresses: String = (bases.iter())
        .map(|base| format!("<li><code>{}/mcp</code></li>", escape(base)))
        .collect();
    let domains = &config.tenancy.domains;
    let holds_username = hosts.iter().any(|(_, kind)| *kind == HostKind::Username);
    // A username: offered where the hub gives addresses and the tenant holds none yet.
    let username = if domains.is_empty() || holds_username {
        String::new()
    } else if let Some(plans) = state.hub.username_plans(&subject) {
        let paid = Ctx::new(&site).with("plans", plans).inline(&copy.paid);
        format!("<p class=\"note\" id=\"paid\">{paid}</p>")
    } else {
        let suffix = match domains.as_slice() {
            [only] => format!(
                "<input type=\"hidden\" name=\"suffix\" value=\"{}\">",
                escape(only)
            ),
            many => {
                let options: String = (many.iter())
                    .map(|domain| format!("<option>{}</option>", escape(domain)))
                    .collect();
                format!(
                    "<label>{}<select name=\"suffix\">{options}</select></label>",
                    escape(&copy.username_suffix)
                )
            }
        };
        format!(
            "<p>{}</p><form method=\"post\" action=\"/account/username\" id=\"username\">\
<label>{}<input type=\"text\" name=\"label\" required minlength=\"3\" maxlength=\"63\" \
pattern=\"[a-z0-9][a-z0-9\\-]*[a-z0-9]\" autocapitalize=\"none\" autocomplete=\"off\" \
spellcheck=\"false\"></label>{suffix}\
<p class=\"actions\"><button class=\"approve\" type=\"submit\">{}</button></p></form>",
            ctx.inline(&copy.username_intro),
            escape(&copy.username_label),
            escape(&copy.username_button),
        )
    };
    let username = if username.is_empty() {
        username
    } else {
        format!("<h2>{}</h2>{username}", escape(&copy.username_title))
    };
    let body = format!(
        "<h1>{}</h1><p>{}</p><ul class=\"addresses\" id=\"addresses\">{addresses}</ul>{username}",
        escape(&copy.title),
        ctx.inline(&copy.intro),
    );
    pages::html(StatusCode::OK, &copy.title, &body)
}

/// The username form.
#[derive(Deserialize)]
pub struct Take {
    label: String,
    suffix: String,
}

pub async fn take(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Take>,
) -> Response {
    let subject = match person(&state, &headers).await {
        Ok(subject) => subject,
        Err(response) => return response,
    };
    let site = pages::site();
    let copy = &site.messages.address;
    let back = Some((PATH, copy.title.as_str()));
    if !same_origin(&headers, &state.hub.config.public_url) {
        return pages::message(
            StatusCode::FORBIDDEN,
            &copy.title,
            &copy.not_from_here,
            back,
        );
    }
    let Some(hub) = &state.passkeys else {
        return super::operator::hidden();
    };
    let store = hub.accounts().store();
    match (state.hub)
        .take_username(store, &subject, &form.label, &form.suffix)
        .await
    {
        Ok(_) => see_other(PATH, &[]),
        Err(refused) => pages::message(
            StatusCode::CONFLICT,
            &copy.refused_title,
            &refused.message,
            back,
        ),
    }
}
