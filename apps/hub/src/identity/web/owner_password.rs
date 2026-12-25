//! `/owner/password`: the owner's local email and password, set with the one-time owner link
//! (the claim's, or `devagotchi hub owner`'s) instead of a passkey: the page, its form and the
//! script that copies the link from the address's fragment into the form.

use axum::{
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

use crate::AppState;
use crate::ui::web::{pages, ui_build::welcome as to};

/// The owner's password setup page. The owner link is carried only in the URL fragment,
/// then copied into the POST body by the page's same-origin script.
pub async fn page(State(state): State<AppState>) -> Response {
    if state.passkeys.is_none() {
        return crate::ui::web::routes::not_set_up();
    }
    pages::scripted(
        StatusCode::OK,
        "Set owner sign-in",
        "<h1>Set owner sign-in</h1>\
<p>Choose an email-shaped login name and a password. The address is not verified and is used \
only as your local login name; no Google account or mail server is required.</p>\
<form method=\"post\" action=\"/owner/password\">\
<input type=\"hidden\" id=\"owner-link\" name=\"link\">\
<label>Login email <input type=\"email\" name=\"email\" required autocomplete=\"email\" maxlength=\"254\"></label>\
<label>Password <input type=\"password\" name=\"password\" required autocomplete=\"new-password\"></label>\
<p class=\"actions\"><button class=\"button primary\" id=\"owner-password-submit\" type=\"submit\" disabled>Set password and sign in</button></p>\
<p class=\"meta\" id=\"owner-password-status\" role=\"status\"></p></form>\
<p>Email recovery requires an email server and access to that mailbox. Without it, the hub \
operator can issue a replacement owner link.</p>",
        "/assets/owner-password.js",
    )
}

#[derive(Deserialize)]
pub struct Typed {
    link: String,
    email: String,
    password: String,
}

/// Redeem a host-issued owner link to create local credentials and sign in.
pub async fn set(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<Typed>,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::ui::web::routes::not_set_up();
    };
    if !crate::agenticff::web::approvals::same_origin(&headers, hub.config()) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Set your sign-in on this hub's own page.",
            None,
        );
    }
    match hub
        .accounts()
        .set_password_from_owner_link(&form.link, &form.email, &form.password)
        .await
    {
        Ok(account) => super::session::open_and_return(&hub, None, &account, to(&state), &[]).await,
        Err(error) if error.code == "password_short" || error.code == "invalid_email" => {
            pages::message(
                StatusCode::BAD_REQUEST,
                "Could not set owner sign-in",
                &error.message,
                Some(("/owner/password", "Try again with a new owner link")),
            )
        }
        Err(error) if error.code == "email_taken" => pages::message(
            StatusCode::CONFLICT,
            "Login email already in use",
            "Choose a different login email, then use a new owner link.",
            Some(("/owner/password", "Try again with a new owner link")),
        ),
        Err(error) if error.code == "invalid_link" => pages::message(
            StatusCode::BAD_REQUEST,
            "Owner link expired or used",
            "On the hub's host, run <code>devagotchi hub owner</code> to issue a new link.",
            None,
        ),
        Err(error) => {
            tracing::error!(
                target: "hub", "could not set owner password: {}",
                error.message
            );
            crate::ui::web::routes::unavailable()
        }
    }
}

pub async fn script() -> Response {
    let mut response = include_str!("../../ui/web/assets/owner-password.js").into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/javascript; charset=utf-8"),
    );
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}
