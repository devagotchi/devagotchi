//! A guest's browser proving a sign-in that reaches another account (`connect-scopes-and-guest-merge.md`
//! §B rule 1): instead of the refusal it once got, it hears what would move into that account
//! and where to decide, and holds the pair in a short-lived sealed cookie. The preview and
//! the confirm (`identity::http`) take the pair from it, and the guest from the session: the
//! cookie says this browser proved the account's sign-in, the session that it is the guest's.

use std::sync::Arc;

use axum::{
    http::{HeaderMap, HeaderValue, StatusCode, header::SET_COOKIE},
    response::Response,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

use crate::identity::{Subject, accounts::identities::Proven, service, web::passkeys::HubSignIn};
use crate::{engine::system::now_secs, ui::web::cookie_value_up_to, ui::web::pages};

/// How long a browser may take to decide.
pub(crate) const MOVE_SECS: u64 = 15 * 60;

/// What the cookie seals: the guest, the account, when.
#[derive(Serialize, Deserialize)]
struct Moving {
    guest: String,
    into: String,
    at: u64,
}

const PURPOSE: &str = "move guest";

fn cookie_name(hub: &HubSignIn) -> &'static str {
    if hub.secure() {
        "__Host-dg_move"
    } else {
        "dg_move"
    }
}

/// The cookie that lets this browser move `guest` into `into` for [`MOVE_SECS`].
pub(crate) fn seal(hub: &HubSignIn, guest: &str, into: &str) -> String {
    let moving = Moving {
        guest: guest.to_string(),
        into: into.to_string(),
        at: now_secs(),
    };
    let json = serde_json::to_vec(&moving).expect("a move serializes");
    let tag = hub.accounts().mac(PURPOSE, &json);
    let sealed = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(&json),
        URL_SAFE_NO_PAD.encode(tag)
    );
    hub.cookie(cookie_name(hub), &sealed, MOVE_SECS)
}

/// The cookie's end, once the move is done.
pub(crate) fn cleared(hub: &HubSignIn) -> String {
    hub.cookie(cookie_name(hub), "", 0)
}

/// The guest and the account this browser may move, from its cookie: `None` when there is
/// none, it is not this hub's, or it is older than [`MOVE_SECS`].
pub(crate) fn unseal(hub: &HubSignIn, headers: &HeaderMap) -> Option<(String, String)> {
    let cookie = cookie_value_up_to(headers, cookie_name(hub), 1024)?;
    let (json, tag) = cookie.split_once('.')?;
    let (json, tag) = (
        URL_SAFE_NO_PAD.decode(json).ok()?,
        URL_SAFE_NO_PAD.decode(tag).ok()?,
    );
    if !hub.accounts().mac_ok(PURPOSE, &json, &tag) {
        return None;
    }
    let moving: Moving = serde_json::from_slice(&json).ok()?;
    (now_secs() < moving.at.saturating_add(MOVE_SECS)).then_some((moving.guest, moving.into))
}

/// The page a guest's browser gets when `proven` reaches another account: what would move,
/// the way to decide, and the cookie that lets it.
pub(crate) async fn offer(
    hub: &Arc<HubSignIn>,
    current: Option<&Subject>,
    proven: &Proven,
) -> Response {
    let accounts = hub.accounts().clone();
    let into = match accounts.linked_to(proven).await {
        Ok(Some(into)) => into,
        Ok(None) => {
            return pages::message(
                StatusCode::CONFLICT,
                "Start again",
                "That sign-in reaches no account here any more.",
                Some(("/account", "Your account")),
            );
        }
        Err(error) => return store_failed(&error.message),
    };
    let Some(guest) = current else {
        return pages::message(
            StatusCode::BAD_REQUEST,
            "Sign in first",
            "Moving a guest account takes being signed in to it, in this browser.",
            Some(("/account", "Your account")),
        );
    };
    let offer = match service::move_guest_offer(&accounts, &guest.id, &into.id).await {
        Ok(offer) => offer,
        Err(error) if error.code == "account_store" => return store_failed(&error.message),
        Err(error) => {
            return pages::message(
                StatusCode::CONFLICT,
                "This account cannot move",
                &error.message,
                Some(("/account", "Your account")),
            );
        }
    };
    let mut page = pages::message(
        StatusCode::CONFLICT,
        &format!("Move your guest account into {}?", into.name),
        &offer.message,
        Some((&offer.next, "Choose what moves")),
    );
    if let Ok(value) = HeaderValue::from_str(&seal(hub, &guest.id, &into.id)) {
        page.headers_mut().append(SET_COOKIE, value);
    }
    page
}

fn store_failed(message: &str) -> Response {
    tracing::error!(target: "hub", "account store: {message}");
    crate::ui::web::routes::unavailable()
}
