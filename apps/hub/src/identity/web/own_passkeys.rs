//! A signed-in person's own passkeys, on their account page (`/account#passkeys`; ADR 0020
//! point 6: a passkey is offered after sign-up, never required). The page lists them; a secured
//! account adds one, or removes one, from a session that stepped up
//! (`identity::accounts::stepup`): signed in within the last few minutes, or with the account's
//! password confirmed again here ([`confirm`]). The registration excludes the passkeys the
//! account holds (`passkeys::register_options`), and a removal never takes the last way it signs
//! in ([`remove`]). The built-in account does the same (ADR 0020: MFA is offered to every
//! account); its password is still reset only from the server. Confirming the password is held
//! to the password sign-in's limit, per account and per address. Every passkey added or removed
//! is a step on the account's tenant's chain.

use std::sync::Arc;

use axum::{
    Form,
    extract::State,
    http::{Extensions, HeaderMap, StatusCode},
    response::Response,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use serde_json::json;

use super::passkeys::{HubSignIn, refuse, store_failed};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::accounts::{Passkey, stepup::PasskeySeen};
use crate::ui::web::pages::{escape, utc};
use crate::ui::web::routes::{not_set_up, see_other, unavailable};
use crate::ui::web::{cookie_value, encode};

/// Where the account page shows the passkeys.
pub(crate) const PASSKEYS: &str = "/account#passkeys";

/// The account page again, saying what happened (`passkeys=<what>`, read by [`section`]).
fn back(what: &str) -> Response {
    see_other(&format!("/account?passkeys={}#passkeys", encode(what)), &[])
}

/// The browser session behind `headers` that may add a passkey to its account, with its token:
/// an account nobody secured yet (its first passkey, on the session's authority alone), or a
/// secured one whose session stepped up, the built-in account among them. The refusal otherwise.
pub(crate) async fn adding_session(
    hub: &Arc<HubSignIn>,
    headers: &HeaderMap,
) -> Result<(Subject, String), Response> {
    let expired = || {
        refuse(
            StatusCode::BAD_REQUEST,
            "expired",
            "This sign-in timed out or was already used. Start again.",
        )
    };
    let Some(token) = cookie_value(headers, hub.session_cookie()) else {
        return Err(expired());
    };
    let subject = match hub.who(headers).await {
        Ok(Some(subject)) => subject,
        Ok(None) => return Err(expired()),
        Err(()) => return Err(store_failed("a session could not be checked")),
    };
    if subject.provisional_until.is_some() {
        return Ok((subject, token));
    }
    let stepped_up = match hub.accounts().stepped_up(&subject.id, &token).await {
        Ok(stepped_up) => stepped_up,
        Err(error) => return Err(store_failed(&error.message)),
    };
    if !stepped_up {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "step_up_required",
            "Confirm your password again on your account page, then add the passkey.",
        ));
    }
    Ok((subject, token))
}

/// The browser's options to make a passkey for `subject`, never one of `exclude` again.
pub(crate) fn creation_options(
    hub: &HubSignIn,
    challenge: &[u8],
    subject: &Subject,
    exclude: &[Passkey],
) -> serde_json::Value {
    let name = subject.name.clone().unwrap_or_else(|| subject.id.clone());
    let exclude: Vec<_> = exclude
        .iter()
        .map(|p| json!({ "type": "public-key", "id": URL_SAFE_NO_PAD.encode(&p.id) }))
        .collect();
    json!({
        "challenge": URL_SAFE_NO_PAD.encode(challenge),
        "rp": { "id": hub.rp_id(), "name": hub.config().site().name() },
        "user": {
            "id": URL_SAFE_NO_PAD.encode(subject.id.as_bytes()),
            "name": name,
            "displayName": name,
        },
        // Ed25519 first, then P-256 (nearly every passkey), then RSA (older Windows Hello).
        "pubKeyCredParams": [
            { "type": "public-key", "alg": -8 },
            { "type": "public-key", "alg": -7 },
            { "type": "public-key", "alg": -257 },
        ],
        "timeout": crate::identity::accounts::CHALLENGE_TTL_SECS * 1000,
        "attestation": "none",
        "authenticatorSelection": {
            "residentKey": "required",
            "requireResidentKey": true,
            "userVerification": "required",
        },
        "excludeCredentials": exclude,
    })
}

#[derive(Deserialize)]
pub(crate) struct ConfirmIn {
    password: String,
}

#[derive(Deserialize)]
pub(crate) struct RemoveIn {
    /// The passkey's id, base64url.
    id: String,
}

/// The signed-in person and their session's token, from this hub's own page: or where to go.
async fn person(state: &AppState, headers: &HeaderMap) -> Result<(Subject, String), Response> {
    let Some(hub) = state.passkeys.clone() else {
        return Err(not_set_up());
    };
    if !crate::ui::web::from_this_hub(headers, &state.hub.config) {
        return Err(crate::ui::web::pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Change your passkeys on this hub's own account page.",
            Some((PASSKEYS, "Your account")),
        ));
    }
    let signed_in = see_other("/auth/login?return_to=/account", &[]);
    let Some(token) = cookie_value(headers, hub.session_cookie()) else {
        return Err(signed_in);
    };
    match hub.who(headers).await {
        Ok(Some(subject)) => Ok((subject, token)),
        Ok(None) => Err(signed_in),
        Err(()) => Err(unavailable()),
    }
}

/// `POST /account/confirm`: the person's password, confirmed again; the account page then lets
/// this session add or remove a passkey for a few minutes. Past the password sign-in's limit for
/// the account or the address it comes from, it is refused (429) and nothing opens.
pub(crate) async fn confirm(
    State(state): State<AppState>,
    headers: HeaderMap,
    extensions: Extensions,
    Form(form): Form<ConfirmIn>,
) -> Response {
    let (subject, token) = match person(&state, &headers).await {
        Ok(found) => found,
        Err(page) => return page,
    };
    let Some(hub) = &state.passkeys else {
        return not_set_up();
    };
    let address =
        crate::commercial::tenancy::web::hosted::client_address(&state, &extensions, &headers);
    match hub
        .accounts()
        .confirm_password(&subject.id, &token, &form.password, address)
        .await
    {
        Ok(()) => back("confirmed"),
        Err(error) if error.code == "slow_down" => {
            let mut page = back("slow_down");
            *page.status_mut() = StatusCode::TOO_MANY_REQUESTS;
            page
        }
        Err(error)
            if matches!(
                error.code.as_str(),
                "wrong_password" | "no_password" | "sign_in_required"
            ) =>
        {
            back(&error.code)
        }
        Err(error) => store_failed(&error.message),
    }
}

/// `POST /account/passkeys/remove`: one of the person's passkeys removed, from a session that
/// stepped up; never the last way the account signs in.
pub(crate) async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<RemoveIn>,
) -> Response {
    let (subject, token) = match person(&state, &headers).await {
        Ok(found) => found,
        Err(page) => return page,
    };
    let Some(hub) = &state.passkeys else {
        return not_set_up();
    };
    let accounts = hub.accounts();
    match accounts.stepped_up(&subject.id, &token).await {
        Ok(true) => {}
        Ok(false) => return back("step_up_required"),
        Err(error) => return store_failed(&error.message),
    }
    let Ok(id) = URL_SAFE_NO_PAD.decode(form.id.trim()) else {
        return back("unknown_passkey");
    };
    match accounts.remove_passkey(&subject.id, &id).await {
        Ok(true) => back("removed"),
        Ok(false) => back("unknown_passkey"),
        Err(error) if error.code == "last_sign_in" => back("last_sign_in"),
        Err(error) => store_failed(&error.message),
    }
}

/// What the account page shows for each `passkeys=<what>` it was sent back with.
fn said(what: &str) -> Option<&'static str> {
    Some(match what {
        "added" => "Your passkey is added: it signs you in from now on.",
        "removed" => "The passkey is removed: it no longer signs you in here.",
        "confirmed" => "Password confirmed: add or remove a passkey in the next few minutes.",
        "wrong_password" => "That is not your password. Nothing changed.",
        "no_password" => {
            "Your account has no password to confirm: sign out and in again, then change your passkeys."
        }
        "step_up_required" => "Confirm your password first. Nothing changed.",
        "last_sign_in" => {
            "That passkey is the last way you sign in: add another first. Nothing changed."
        }
        "unknown_passkey" => "That passkey is not one of yours. Nothing changed.",
        "slow_down" => "Too many tries: wait a few minutes, then confirm again. Nothing changed.",
        "sign_in_required" => "Sign in again first.",
        _ => return None,
    })
}

/// What the account page's Passkeys section knows.
pub(crate) struct Section<'a> {
    pub seen: &'a [PasskeySeen],
    /// The session may add or remove one now.
    pub stepped_up: bool,
    /// The hub's built-in account: the page says its password is reset only from the server.
    pub builtin: bool,
    /// What it was sent back with (`passkeys=<what>`).
    pub note: Option<&'a str>,
}

/// The account page's Passkeys section (`id="passkeys"`): each passkey with when it was made and
/// last used, and, as the session allows, the way to add one and to remove each, or the password
/// to confirm first.
pub(crate) fn section(section: &Section<'_>) -> String {
    let note = section
        .note
        .and_then(said)
        .map(|text| format!("<p class=\"note\" role=\"status\">{}</p>", escape(text)))
        .unwrap_or_default();
    let builtin = if section.builtin {
        "<p class=\"meta\">A passkey here signs the hub's built-in account in beside its password; \
the password itself is reset only on the server (<code>devagotchi hub builtin-password</code>).</p>"
    } else {
        ""
    };
    let rows: String = section
        .seen
        .iter()
        .map(|passkey| {
            let remove = if section.stepped_up {
                format!(
                    "<form method=\"post\" action=\"/account/passkeys/remove\">\
<input type=\"hidden\" name=\"id\" value=\"{}\"><button class=\"deny\" type=\"submit\">Remove</button></form>",
                    URL_SAFE_NO_PAD.encode(&passkey.id)
                )
            } else {
                String::new()
            };
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{remove}</td></tr>",
                escape(&passkey.label),
                utc(passkey.created_at),
                passkey.last_used_at.map(utc).unwrap_or_else(|| "—".into()),
            )
        })
        .collect();
    let list = if rows.is_empty() {
        "<p class=\"empty\">No passkey yet. A passkey signs you in with your phone's or computer's \
fingerprint, face or PIN, and nobody can phish it.</p>"
            .to_string()
    } else {
        format!(
            "<table class=\"passkeys\"><thead><tr><th>Passkey</th><th>Made</th><th>Last used</th>\
<th></th></tr></thead><tbody>{rows}</tbody></table>"
        )
    };
    let act = if section.stepped_up {
        "<p class=\"actions\"><button class=\"button primary\" id=\"passkey-add\" \
data-return-to=\"/account?passkeys=added\" disabled>Add a passkey</button></p>\
<p class=\"meta\" id=\"passkey-status\" role=\"status\"></p>"
            .to_string()
    } else {
        "<form method=\"post\" action=\"/account/confirm\" id=\"confirm\">\
<p class=\"meta\">To add or remove a passkey, confirm your password again.</p>\
<label>Your password <input type=\"password\" name=\"password\" required autocomplete=\"current-password\"></label>\
<p class=\"actions\"><button class=\"button\" type=\"submit\">Confirm</button></p></form>"
            .to_string()
    };
    format!("<h2 id=\"passkeys\">Passkeys</h2>{note}{builtin}{list}{act}")
}
