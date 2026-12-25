//! A new sign-in whose verified address another account already has joins that account only
//! with its person's consent (the identity pattern's P5): the page that offers it, the sealed
//! cookie the sign-in waits in, and the answer (`POST /auth/provider/link`). Until they confirm,
//! the sign-in reaches nothing. They confirm with that account's password here, or, when it has
//! none, by signing in to it and adding the sign-in from their account page (`link=1`, as any
//! sign-in is added). Keep separate signs in apart from that account. The refusals every
//! sign-in answers with are here too ([`refused`]); the sign-in itself is `providers.rs`.

use std::sync::Arc;

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use devagotchi_contracts::BridgeError;
use serde::{Deserialize, Serialize};

use super::providers::failed;
use crate::ui::web::{cookie_value_up_to, pages};
use crate::{
    AppState,
    engine::system::now_secs,
    identity::{accounts::identities::Proven, model::CONFIRM_LINK, web::passkeys::HubSignIn},
};

/// How long the link page waits for its answer.
const LINK_SECS: u64 = 300;

/// A proven sign-in waiting on the link page, sealed in its cookie.
#[derive(Serialize, Deserialize)]
struct Waiting {
    p: String,
    s: String,
    e: Option<String>,
    n: Option<String>,
    /// Where to go after.
    r: String,
    t: u64,
}

fn link_cookie(hub: &HubSignIn) -> &'static str {
    if hub.secure() {
        "__Host-dg_link"
    } else {
        "dg_link"
    }
}

/// "<email> already has an account here. Add <provider> to it?": with that account's
/// password, Link; when it has none, how to add it from that account. Keep separate either
/// way. `notice` is why it is shown again (a wrong password).
pub(super) async fn link_page(
    hub: &Arc<HubSignIn>,
    proven: &Proven,
    return_to: &str,
    notice: Option<&str>,
) -> Response {
    let password = match hub.accounts().password_account_for(proven).await {
        Ok(account) => account.is_some(),
        Err(error) => {
            tracing::error!(target: "hub", "account store: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    let waiting = Waiting {
        p: proven.provider.clone(),
        s: proven.subject.clone(),
        e: proven.verified_email.clone(),
        n: proven.name.clone(),
        r: return_to.to_string(),
        t: now_secs(),
    };
    let json = serde_json::to_vec(&waiting).unwrap_or_default();
    let tag = hub.accounts().mac("link sign-in", &json);
    let sealed = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(&json),
        URL_SAFE_NO_PAD.encode(tag)
    );
    let site = hub.site();
    let words = &site.messages.sign_in;
    // What the sign-in page calls it (the email link has no provider entry: its own name).
    let fallback = match hub.providers.get(&proven.provider) {
        Some(provider) => provider.config.label(),
        None => proven.provider.clone(),
    };
    let label = site.label(&proven.provider, &fallback).to_string();
    let email = proven.verified_email.as_deref().unwrap_or_default();
    let fill = |text: &str| text.replace("{email}", email).replace("{provider}", &label);
    let title = fill(&words.link_title);
    let e = pages::escape;
    let notice = notice.map(|text| format!("<p class=\"notice\" role=\"alert\">{}</p>", e(text)));
    let confirm = if password {
        format!(
            "<p>{explain}</p><form method=\"post\" action=\"/auth/provider/link\">\
<input type=\"hidden\" name=\"decision\" value=\"link\">\
<label>{password} for {email} <input type=\"password\" name=\"password\" required autocomplete=\"current-password\"></label>\
<p class=\"actions\"><button class=\"button primary\" type=\"submit\">{link}</button></p></form>",
            explain = e(&fill(&words.link_password)),
            password = e(&words.password),
            email = e(email),
            link = e(&words.link),
        )
    } else {
        format!("<p>{}</p>", e(&fill(&words.link_sign_in_first)))
    };
    let forgot = if password {
        format!(
            "<p><a href=\"/auth/password/forgot\">{}</a></p>",
            e(&words.forgot)
        )
    } else {
        String::new()
    };
    let body = format!(
        "<h1>{title}</h1>{notice}{confirm}\
<form method=\"post\" action=\"/auth/provider/link\"><input type=\"hidden\" name=\"decision\" value=\"separate\">\
<p class=\"actions\"><button class=\"button\" type=\"submit\">{separate}</button></p></form>{forgot}",
        title = e(&title),
        notice = notice.unwrap_or_default(),
        separate = e(&words.keep_separate),
    );
    let mut response = pages::html(StatusCode::OK, &title, &body);
    super::session::form_may_return(&mut response, return_to);
    let headers = response.headers_mut();
    headers.insert(
        axum::http::header::REFERRER_POLICY,
        axum::http::HeaderValue::from_static("same-origin"),
    );
    if let Ok(value) =
        axum::http::HeaderValue::from_str(&hub.cookie(link_cookie(hub), &sealed, LINK_SECS))
    {
        headers.append(axum::http::header::SET_COOKIE, value);
    }
    response
}

#[derive(Deserialize)]
pub struct LinkDecision {
    decision: String,
    /// The password account's password: Link only.
    #[serde(default)]
    password: String,
}

/// `POST /auth/provider/link`: the link page's answer. Link adds the sign-in to the account
/// its address has, when that account's password is right; Keep separate signs in apart from
/// that account (on a hosted hub, an account of its own).
pub async fn link(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<LinkDecision>,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::ui::web::routes::not_set_up();
    };
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return failed(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Answer on this hub's own page.",
        );
    }
    let waiting = cookie_value_up_to(&headers, link_cookie(&hub), 2048).and_then(|cookie| {
        let (json, tag) = cookie.split_once('.')?;
        let (json, tag) = (
            URL_SAFE_NO_PAD.decode(json).ok()?,
            URL_SAFE_NO_PAD.decode(tag).ok()?,
        );
        let ok = hub.accounts().mac_ok("link sign-in", &json, &tag);
        let waiting: Waiting = serde_json::from_slice(&json).ok().filter(|_| ok)?;
        (now_secs() < waiting.t.saturating_add(LINK_SECS)).then_some(waiting)
    });
    let Some(waiting) = waiting else {
        return failed(
            StatusCode::BAD_REQUEST,
            "This sign-in expired",
            "Start again.",
        );
    };
    let proven = Proven {
        provider: waiting.p,
        subject: waiting.s,
        verified_email: waiting.e,
        name: waiting.n,
    };
    let accounts = hub.accounts().clone();
    let done = match form.decision.as_str() {
        "link" => match accounts.password_account_for(&proven).await {
            // Linking takes the password: whoever signed up with this address first may not
            // be the person the provider just proved it for.
            Ok(Some(account)) => {
                let email = proven.verified_email.as_deref().unwrap_or_default();
                match accounts.sign_in_password(email, &form.password).await {
                    Ok(holder) if holder.id == account => {
                        accounts.link_identity(&account, &proven).await
                    }
                    Ok(_) => Err(BridgeError::new("password_wrong", "wrong")),
                    Err(error) => Err(error),
                }
            }
            // No password to confirm with here: its person signs in to it and adds this.
            Ok(None) => Err(BridgeError::new(CONFIRM_LINK, "sign in to it first")),
            Err(error) => Err(error),
        },
        "separate" => accounts.sign_in_identity_apart(&proven).await,
        _ => {
            return failed(
                StatusCode::BAD_REQUEST,
                "Choose Link or Keep separate",
                "Answer on the page that asked.",
            );
        }
    };
    let words = hub.site().messages.sign_in.clone();
    let account = match done {
        Ok(account) => account,
        Err(error) => {
            let (status, notice) = match error.code.as_str() {
                "password_wrong" => (StatusCode::BAD_REQUEST, &words.link_wrong),
                "slow_down" => (StatusCode::TOO_MANY_REQUESTS, &words.slow_down),
                code if code == CONFIRM_LINK => {
                    (StatusCode::BAD_REQUEST, &words.link_sign_in_first)
                }
                _ => return refused(&error),
            };
            let mut page = link_page(&hub, &proven, &waiting.r, Some(notice)).await;
            *page.status_mut() = status;
            return page;
        }
    };
    let cookies = [
        hub.cookie(link_cookie(&hub), "", 0),
        super::sign_in::fresh_cookie(&hub, &waiting.r),
    ];
    super::session::open_and_return(&hub, None, &account, &waiting.r, &cookies).await
}

/// The page a sign-in that was refused answers with: what the person can do about it, or, for a
/// failure of the store, that the hub is unavailable.
pub(super) fn refused(error: &BridgeError) -> Response {
    let (status, title, text) = match error.code.as_str() {
        "no_account" => (
            StatusCode::FORBIDDEN,
            "No account here for that sign-in",
            "This hub has no account for it. Ask its owner, or sign in another way.",
        ),
        "identity_taken" => (
            StatusCode::CONFLICT,
            "That sign-in is someone else's here",
            "It already reaches another account on this hub, so it was not added to yours.",
        ),
        "operator_identity" => (
            StatusCode::CONFLICT,
            "That is the operator's sign-in",
            "It signs in as this hub's operator. Sign out, then sign in with it.",
        ),
        "account_disabled" => (
            StatusCode::FORBIDDEN,
            "This account is disabled",
            "Ask the hub's owner.",
        ),
        _ => {
            tracing::error!(target: "hub", "account store: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    failed(status, title, text)
}
