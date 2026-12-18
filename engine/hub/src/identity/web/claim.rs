//! `/claim`: a new hub claimed from a browser (16c). Whoever has the claim code the hub
//! printed to its log names the owner and establishes a durable sign-in on one page; the code
//! and why it is a code are in `identity/accounts/claim/mod.rs`.
//!
//! - The page takes the code from `/claim#<code>` (the link the log prints), which a browser
//!   never sends, so it stays out of every request line and log; or it is typed in.
//! - `POST /claim` answers only this hub's own page (the same origin checks as the passkey
//!   endpoints), and answers a right code with the passkey's registration options and a
//!   one-time owner link. The browser may make a passkey or use that link to set a password.
//! - Either credential path signs the owner in and ends the claim code.
//! - A hosted hub's claim is its operations panel's first page (commercial-launch 1.7): the
//!   built-in account's password first (`identity/accounts/builtin`), then its recovery codes,
//!   shown once (`identity/accounts/recovery`), then the founder's own account on the owner
//!   link's password page. No passkey here: a browser makes none for an IP.

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

use super::passkeys;
use crate::web::pages;
use crate::{AppState, ops::audit::AuditEntry};

/// `GET /claim`: the claim form on a hub that can be claimed, hosted or not: a hosted hub nobody
/// is set to run is claimed by its founder here, who then runs it (`HubConfig::claim_allowed`,
/// `HubConfig::is_operator`). Once its owner is decided, a pointer to sign-in; on a hosted hub
/// (its operators set at deploy, or its founder's claim made) customers have nothing to claim.
pub async fn page(State(state): State<AppState>) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::web::routes::not_set_up();
    };
    match hub.claimable().await {
        Ok(true) if state.hub.config.hosting().is_hosted() => {
            passkeys::scripted("Claim your operations panel", PANEL_FORM)
        }
        Ok(true) => passkeys::scripted("Claim this hub", FORM),
        Ok(false) if state.hub.config.hosting().is_hosted() => {
            crate::tenancy::web::hosted::nothing_to_claim()
        }
        Ok(false) => decided(),
        Err(()) => crate::web::routes::unavailable(),
    }
}

fn decided() -> Response {
    pages::message(
        StatusCode::OK,
        "This hub has an owner",
        "Its owner is decided already. If that is you, sign in with a configured provider, local password or passkey; on the hub's host, devagotchi hub owner issues a setup link.",
        Some(("/auth/login", "Sign in")),
    )
}

const FORM: &str = "<h1>Claim your hub</h1>\
<p>This hub has no owner yet. Whoever claims it owns it: they run it, reach every machine on it \
and approve every AI that connects to it.</p>\
<p><strong>The claim code is only an installation formality.</strong> It proves you are the \
one who installed this hub, and it works once. If you opened the link the installation gave \
you, or your AI pasted it in your chat, it is already filled in below. Next you choose your own \
password (or a passkey): there is no built-in password to keep.</p>\
<p class=\"meta\">No link? The hub printed it in its log when it started: with Docker Compose, \
on its host, <code>docker compose logs hub</code>.</p>\
<form id=\"claim-form\">\
<label>Claim code <input id=\"claim-code\" type=\"text\" required autocomplete=\"off\" \
autocapitalize=\"characters\" spellcheck=\"false\" maxlength=\"64\" \
placeholder=\"XXXX-XXXX-XXXX-XXXX-XXXX-XXXX\"></label>\
<label>Your name <input id=\"claim-name\" type=\"text\" maxlength=\"64\" autocomplete=\"name\" \
placeholder=\"Owner\"></label>\
<p class=\"actions\"><button class=\"button primary\" id=\"passkey-claim\" type=\"submit\" disabled>\
Claim this hub and make my passkey</button>\
<button class=\"button\" id=\"claim-password\" type=\"button\" disabled>Choose an email and password instead</button></p></form>\
<p class=\"meta\" id=\"passkey-status\" role=\"status\"></p>\
<p class=\"meta\">A passkey is optional. The claim code stops working after either sign-in \
method is established. If the code has expired, restarting the hub prints a new one.</p>\
<noscript><p>Claiming this hub needs JavaScript for this page.</p></noscript>";

/// A hosted hub's claim: the built-in account's password, then the founder's own account.
const PANEL_FORM: &str = "<h1>Claim your operations panel</h1>\
<p>This server runs a new service that nobody has claimed yet. Claiming it takes two steps: the \
built-in account's password here, then your own account, which owns the service.</p>\
<p class=\"meta\">The claim code proves you installed it; the installer printed this page's link \
with the code in it. No link? On the server, <code>docker compose logs hub</code>.</p>\
<form id=\"claim-form\">\
<label>Claim code <input id=\"claim-code\" type=\"text\" required autocomplete=\"off\" \
autocapitalize=\"characters\" spellcheck=\"false\" maxlength=\"64\" \
placeholder=\"XXXX-XXXX-XXXX-XXXX-XXXX-XXXX\"></label>\
<h2>Step 1: the built-in account</h2>\
<p>The built-in account, <code>admin</code>, signs in only here, at this server's own address, \
never on your public site. It is the way in if your own sign-in is ever lost: keep its password \
somewhere safe.</p>\
<input type=\"text\" autocomplete=\"username\" value=\"admin\" hidden>\
<label>Built-in account password <input id=\"claim-builtin\" type=\"password\" required \
autocomplete=\"new-password\" minlength=\"8\"></label>\
<h2>Step 2: your own account</h2>\
<p>Next you choose your email and password, then your name and username. Your account owns the \
service and runs it from Cloud Admin.</p>\
<label>Your name <input id=\"claim-name\" type=\"text\" maxlength=\"64\" autocomplete=\"name\" \
placeholder=\"Owner\"></label>\
<p class=\"actions\"><button class=\"button primary\" id=\"claim-password\" type=\"submit\" \
disabled>Claim and create my account</button></p></form>\
<p class=\"meta\" id=\"passkey-status\" role=\"status\"></p>\
<noscript><p>Claiming needs JavaScript for this page.</p></noscript>";

#[derive(Deserialize)]
pub struct ClaimIn {
    code: String,
    #[serde(default)]
    name: Option<String>,
    /// The built-in account's password: a hosted hub's claim needs it.
    #[serde(default)]
    builtin_password: Option<String>,
}

/// `POST /claim`: a right code makes the owner (once) and answers with passkey options and
/// the owner link used by either credential setup path.
pub async fn claim(
    State(state): State<AppState>,
    headers: HeaderMap,
    raw: axum::body::Bytes,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::web::routes::not_set_up();
    };
    if !hub.from_own_page(&headers) {
        return passkeys::not_own_page();
    }
    let input: ClaimIn = match passkeys::body(&headers, &raw) {
        Ok(input) => input,
        Err(refused) => return refused,
    };
    // A hub whose owner is decided (by its config, or by a passkey) answers from memory or
    // a read, never a write.
    match hub.claimable().await {
        Ok(true) => {}
        Ok(false) => return refused_claimed(),
        Err(()) => return passkeys::store_failed("a claim could not be checked"),
    }
    let name = input.name.filter(|name| !name.trim().is_empty());
    let hosted = state.hub.config.hosting().is_hosted();
    let builtin = input
        .builtin_password
        .filter(|password| hosted && !password.is_empty());
    if hosted && builtin.is_none() {
        return passkeys::refuse(
            StatusCode::BAD_REQUEST,
            "builtin_password",
            "Choose the built-in account's password.",
        );
    }
    let accounts = hub.accounts().clone();
    let audit = state.hub.audit.clone();
    // The claim and its audit row finish together even if the browser goes away: a claim
    // that cannot be recorded is refused, and its link is never handed out.
    let done = tokio::spawn(async move {
        let claimed = accounts
            .claim(&input.code, name.as_deref(), builtin.as_deref())
            .await?;
        audit
            .record(&AuditEntry {
                subject: &claimed.owner.id,
                via: "claim",
                tool: "account.claim",
                broker: "",
                operation_id: "",
                outcome: "ok",
            })
            .await?;
        Ok::<_, devagotchi_contracts::BridgeError>(claimed)
    })
    .await;
    match done {
        Ok(Ok(claimed)) => {
            eprintln!(
                "devagotchi-hub: claimed by {:?} ({}); preparing owner sign-in",
                claimed.owner.name, claimed.owner.id
            );
            if let Some(builtin) = &claimed.builtin {
                let operator = crate::identity::accounts::roles::Role::Operator;
                state.hub.config.know_role(builtin, operator, true);
            }
            if hosted {
                // The panel's claim: the owner link for the founder's own account next, and the
                // built-in account's recovery codes, which the page shows this once.
                let answer = serde_json::json!({
                    "link": claimed.link,
                    "recovery_codes": claimed.recovery_codes,
                });
                return ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response();
            }
            passkeys::registration(hub, claimed.link, true).await
        }
        Ok(Err(error)) => match error.code.as_str() {
            "wrong_code" => passkeys::refuse(
                StatusCode::FORBIDDEN,
                "wrong_code",
                "That is not this hub's claim code. Use the newest one in the hub's log: it prints a new one each time it starts.",
            ),
            "claimed" => refused_claimed(),
            "password_short" => passkeys::refuse(
                StatusCode::BAD_REQUEST,
                "builtin_password",
                &format!("The built-in account's password: {}.", error.message),
            ),
            "invalid_account" => passkeys::refuse(
                StatusCode::BAD_REQUEST,
                "invalid_name",
                "A name is 1 to 64 characters on one line.",
            ),
            _ => passkeys::store_failed(&error.message),
        },
        Err(_) => passkeys::store_failed("a claim did not complete"),
    }
}

fn refused_claimed() -> Response {
    passkeys::refuse(
        StatusCode::CONFLICT,
        "claimed",
        "This hub already has an owner with a sign-in method.",
    )
}
