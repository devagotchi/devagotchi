//! `/auth/recovery`: signing in with a recovery code (`identity/accounts/recovery`), when the
//! other way in is lost. The built-in account's are given at the claim; like its password, a code
//! of the built-in account signs in only on the operations panel's own address. A code is used
//! once; the person sets a new password after (`/account`).

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;

use crate::AppState;
use crate::web::{pages, safe_return_to};

#[derive(Deserialize)]
pub struct Back {
    #[serde(default)]
    return_to: Option<String>,
}

fn form(return_to: &str, notice: Option<&str>) -> String {
    let e = pages::escape;
    format!(
        "<h1>Use a recovery code</h1>\
<p>Each recovery code signs you in once. The built-in account's work only here, at this server's own address.</p>\
{notice}\
<form method=\"post\" action=\"/auth/recovery\"><input type=\"hidden\" name=\"return_to\" value=\"{to}\">\
<label>Username or email <input type=\"text\" name=\"login\" required autocomplete=\"username\" maxlength=\"254\"></label>\
<label>Recovery code <input type=\"text\" name=\"code\" required autocomplete=\"one-time-code\" autocapitalize=\"characters\" spellcheck=\"false\" maxlength=\"40\" placeholder=\"XXXX-XXXX-XXXX-XXXX\"></label>\
<p class=\"actions\"><button class=\"button primary\" type=\"submit\">Sign in</button></p></form>\
<p><a href=\"/auth/login\">Back to sign-in</a></p>",
        notice = notice
            .map(|text| format!("<p class=\"notice\" role=\"alert\">{}</p>", e(text)))
            .unwrap_or_default(),
        to = e(return_to),
    )
}

/// `GET /auth/recovery`: the form.
pub async fn page(State(state): State<AppState>, Query(back): Query<Back>) -> Response {
    if state.passkeys.is_none() {
        return crate::web::routes::not_set_up();
    }
    let return_to = safe_return_to(back.return_to.as_deref().unwrap_or(crate::web::ROOT));
    pages::sign_in("Use a recovery code", &form(return_to, None))
}

#[derive(Deserialize)]
pub struct Typed {
    login: String,
    code: String,
    #[serde(default)]
    return_to: Option<String>,
}

/// `POST /auth/recovery`: a right, unused code signs its account in and is used up.
pub async fn sign_in(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::Form(typed): axum::Form<Typed>,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::web::routes::not_set_up();
    };
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Sign in on this hub's own page.",
            None,
        );
    }
    let return_to =
        safe_return_to(typed.return_to.as_deref().unwrap_or(crate::web::ROOT)).to_string();
    let refused = |status: StatusCode, notice: &str| {
        let mut response = pages::sign_in("Use a recovery code", &form(&return_to, Some(notice)));
        *response.status_mut() = status;
        response
    };
    let account = match hub
        .accounts()
        .sign_in_recovery(&typed.login, &typed.code)
        .await
    {
        Ok(account) => account,
        Err(error) => {
            return match error.code.as_str() {
                "recovery_wrong" => refused(StatusCode::BAD_REQUEST, "That code is wrong or used."),
                "slow_down" => refused(
                    StatusCode::TOO_MANY_REQUESTS,
                    "Too many tries. Wait a few minutes.",
                ),
                "account_disabled" => refused(StatusCode::FORBIDDEN, &error.message),
                _ => {
                    eprintln!("devagotchi-hub: account store: {}", error.message);
                    crate::web::routes::unavailable()
                }
            };
        }
    };
    let host = super::sign_in::request_host(&headers);
    match hub.accounts().is_builtin(&account.id).await {
        Ok(true) if !state.hub.config.on_panel(&host) => {
            return refused(
                StatusCode::FORBIDDEN,
                "The built-in account signs in only at the operations panel, this server's own address.",
            );
        }
        Ok(_) => {}
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            return crate::web::routes::unavailable();
        }
    }
    let current = hub.who(&headers).await.ok().flatten();
    super::session::open_and_return(&hub, current.as_ref(), &account, &return_to, &[]).await
}
