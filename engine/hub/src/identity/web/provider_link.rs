//! Linking a proven sign-in to the account signed in here (`POST /auth/provider/link`): the
//! page that asks, the sealed cookie the sign-in waits in, and the answer. The sign-in itself
//! is `providers.rs`.

use std::sync::Arc;

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

use super::providers::failed;
use crate::web::{cookie_value_up_to, pages};
use crate::{
    AppState,
    identity::{accounts::identities::Proven, web::passkeys::HubSignIn},
    machines::now_secs,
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

/// "<email> already has an account. Link Google to it?": Link (with that account's
/// password), or Keep separate. `notice` is why it is shown again (a wrong password).
pub(super) fn link_page(
    hub: &Arc<HubSignIn>,
    proven: &Proven,
    return_to: &str,
    notice: Option<&str>,
) -> Response {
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
    let words = &hub.site().messages.sign_in;
    let email = proven.verified_email.as_deref().unwrap_or_default();
    let title = words.link_title.replace("{email}", email);
    let e = pages::escape;
    let notice = notice.map(|text| format!("<p class=\"notice\" role=\"alert\">{}</p>", e(text)));
    let body = format!(
        "<h1>{title}</h1>{notice}<p>{explain}</p><form method=\"post\" action=\"/auth/provider/link\">\
<input type=\"hidden\" name=\"decision\" value=\"link\">\
<label>{password} for {email} <input type=\"password\" name=\"password\" required autocomplete=\"current-password\"></label>\
<p class=\"actions\"><button class=\"button primary\" type=\"submit\">{link}</button></p></form>\
<form method=\"post\" action=\"/auth/provider/link\"><input type=\"hidden\" name=\"decision\" value=\"separate\">\
<p class=\"actions\"><button class=\"button\" type=\"submit\">{separate}</button></p></form>\
<p><a href=\"/auth/password/forgot\">{forgot}</a></p>",
        title = e(&title),
        notice = notice.unwrap_or_default(),
        explain = e(&words.link_password),
        password = e(&words.password),
        email = e(email),
        link = e(&words.link),
        separate = e(&words.keep_separate),
        forgot = e(&words.forgot),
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

/// `POST /auth/provider/link`: the link page's answer. Link adds the sign-in to the password
/// account its address has; Keep separate signs in as any new sign-in does.
pub async fn link(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<LinkDecision>,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::web::routes::not_set_up();
    };
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config.public_url) {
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
            // be the person Google just proved it for.
            Ok(Some(account)) => {
                let email = proven.verified_email.as_deref().unwrap_or_default();
                match accounts.sign_in_password(email, &form.password).await {
                    Ok(holder) if holder.id == account => {
                        accounts.link_identity(&account, &proven).await
                    }
                    Ok(_) => Err(devagotchi_contracts::BridgeError::new(
                        "password_wrong",
                        "wrong",
                    )),
                    Err(error) => Err(error),
                }
            }
            Ok(None) => accounts.sign_in_identity_from(&proven, None).await,
            Err(error) => Err(error),
        },
        _ => accounts.sign_in_identity_from(&proven, None).await,
    };
    let words = hub.site().messages.sign_in.clone();
    let again = |status: StatusCode, notice: &str| {
        let mut page = link_page(&hub, &proven, &waiting.r, Some(notice));
        *page.status_mut() = status;
        page
    };
    let account = match done {
        Ok(account) => account,
        Err(error) if error.code == "password_wrong" => {
            return again(StatusCode::BAD_REQUEST, &words.link_wrong);
        }
        Err(error) if error.code == "slow_down" => {
            return again(StatusCode::TOO_MANY_REQUESTS, &words.slow_down);
        }
        Err(error) if error.code == "account_disabled" => {
            return failed(
                StatusCode::FORBIDDEN,
                "This account is disabled",
                "Ask the hub's owner.",
            );
        }
        Err(error) => {
            eprintln!("devagotchi-hub: account store: {}", error.message);
            return crate::web::routes::unavailable();
        }
    };
    let cookies = [
        hub.cookie(link_cookie(&hub), "", 0),
        super::sign_in::fresh_cookie(&hub, &waiting.r),
    ];
    super::session::open_and_return(&hub, None, &account, &waiting.r, &cookies).await
}
