//! A root step's page, `/machines/root-steps/{id}`, for the account whose AI asked: the exact
//! command first and largest, then the machine, the client, the shell, the directory and the
//! time limit; "Approve with passkey" and "Deny". Approving takes a passkey assertion made for
//! this step alone (`passkey.js`, `passkey-confirm`); the hub then signs the step. And
//! `/machines/root-steps/key`: the hub's public root-step key, which the installer pins.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD as BASE64, URL_SAFE_NO_PAD},
};
use devagotchi_contracts::{
    ROOT_STEP_FORMAT, ROOT_STEP_STARTABLE_MS, RootStep, root_step_signing_message,
};
use ed25519_dalek::Signer;
use serde::Deserialize;

use super::model::{PAGE, Status, Step, hub_origin};
use super::service::{key_sha256, now_ms};
use super::store::{self, Decision};
use crate::{
    AppState,
    agenticff::web::approvals::same_origin,
    identity::{
        Subject,
        accounts::{
            CHALLENGE_TTL_SECS,
            passkey::{Assertion, check_confirm},
        },
    },
    ops::audit::AuditEntry,
    ui::web::{
        encode,
        pages::{self, escape},
        routes::{Who, not_set_up, see_other, unavailable, who},
    },
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/machines/root-steps/key", get(key))
        .route("/machines/root-steps/{id}", get(page))
        .route("/machines/root-steps/{id}/options", post(options))
        .route("/machines/root-steps/{id}/approve", post(approve))
        .route("/machines/root-steps/{id}/deny", post(deny))
}

/// A JSON refusal, as `passkey.js` shows it.
fn refuse(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(serde_json::json!({ "code": code, "message": message })),
    )
        .into_response()
}

fn gone() -> Response {
    pages::message(
        StatusCode::NOT_FOUND,
        "This root step is not here",
        "It was asked by another account's AI, or its link is wrong. Ask your AI again.",
        Some(("/approvals", "Approvals")),
    )
}

/// What a confirmation is made for: this step and exactly what it runs.
fn what(step: &Step) -> String {
    format!("root-step:{}:{}", step.id, step.digest)
}

/// The signed-in person, or where to go first.
async fn signed_in(state: &AppState, headers: &HeaderMap, id: &str) -> Result<Subject, Response> {
    match who(state, headers).await {
        Who::Person(subject) => Ok(subject),
        Who::SignedOut => Err(see_other(
            &format!("/auth/login?return_to={}", encode(&format!("{PAGE}/{id}"))),
            &[],
        )),
        Who::Unavailable => Err(unavailable()),
        Who::NotSetUp => Err(not_set_up()),
    }
}

/// `person`'s own step `id`.
async fn own(state: &AppState, person: &Subject, id: &str) -> Result<Step, Response> {
    let (Some(sign_in), Some(tenant)) = (state.passkeys.as_ref(), person.tenant.as_deref()) else {
        return Err(gone());
    };
    match store::load(&sign_in.accounts().store, tenant, id).await {
        Ok(Some(step)) if step.ask.account == person.id => Ok(step),
        Ok(_) => Err(gone()),
        Err(_) => Err(unavailable()),
    }
}

fn limit(ms: u64) -> String {
    match ms / 1000 {
        s if s % 3600 == 0 => format!("{} h", s / 3600),
        s if s % 60 == 0 => format!("{} min", s / 60),
        s => format!("{s} s"),
    }
}

/// The page's body for `step` at `now`.
pub(crate) fn body(step: &Step, now: u64) -> String {
    let id = escape(&step.id);
    let act = match step.status {
        Status::Waiting if step.waiting(now) => format!(
            "<p class=\"actions\"><button type=\"button\" class=\"approve\" id=\"passkey-confirm\" \
data-options=\"{PAGE}/{id}/options\" data-confirm=\"{PAGE}/{id}/approve\" disabled>Approve with passkey</button></p>\
<form method=\"post\" action=\"{PAGE}/{id}/deny\"><button type=\"submit\" id=\"deny\">Deny</button></form>\
<p id=\"passkey-status\" role=\"status\"></p>\
<p class=\"meta\">Approve only a command you asked your AI for and understand. It runs once, as root, within ten minutes of your approval.</p>"
        ),
        Status::Waiting | Status::Expired => {
            "<p class=\"note\" id=\"decided\" role=\"status\">This root step expired unanswered. Nothing ran.</p>".into()
        }
        Status::Approved => format!(
            "<p class=\"note\" id=\"decided\" role=\"status\">Approved. It runs once on {} when your AI calls again.</p>",
            escape(&step.ask.machine)
        ),
        Status::Denied => {
            "<p class=\"note\" id=\"decided\" role=\"status\">Denied. Nothing ran; it is on the record.</p>".into()
        }
        Status::Ran => format!(
            "<p class=\"note\" id=\"decided\" role=\"status\">It ran: {}, exit code {}.</p>",
            escape(step.outcome.as_deref().unwrap_or("unknown")),
            step.exit_code
                .map(|code| code.to_string())
                .unwrap_or_else(|| "none".into())
        ),
    };
    format!(
        "<h1>Run as root?</h1>\
<p class=\"meta\"><strong>{client}</strong> asks to run this as root on <strong>{machine}</strong>:</p>\
<pre class=\"root-command\" id=\"command\">{command}</pre>\
<p class=\"meta\">In <code>{shell}</code>, in <code>{cwd}</code>, for at most {limit}.</p>{act}",
        client = escape(&step.ask.client),
        machine = escape(&step.ask.machine),
        command = escape(&step.ask.command),
        shell = escape(&step.ask.shell),
        cwd = escape(&step.ask.cwd),
        limit = limit(step.ask.timeout_ms),
    )
}

async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let person = match signed_in(&state, &headers, &id).await {
        Ok(person) => person,
        Err(response) => return response,
    };
    match own(&state, &person, &id).await {
        Ok(step) => pages::scripted(
            StatusCode::OK,
            "Run as root?",
            &body(&step, now_ms()),
            "/assets/passkey.js",
        ),
        Err(response) => response,
    }
}

/// The hub's public root-step key, for `install-devagotchi.sh --root-helper`.
async fn key(State(state): State<AppState>) -> Response {
    let Some(sign_in) = state.passkeys.clone() else {
        return not_set_up();
    };
    match store::key(&sign_in.accounts().store).await {
        Ok(key) => Json(serde_json::json!({
            "url": state.hub.config.public_url,
            "hub": hub_origin(&state.hub.config.public_url),
            "key": BASE64.encode(key.verifying_key().as_bytes()),
            "key_sha256": key_sha256(&key),
        }))
        .into_response(),
        Err(_) => unavailable(),
    }
}

/// The signed-in person's own step `id`, still waiting, for one of its JSON endpoints.
async fn waiting(
    state: &AppState,
    headers: &HeaderMap,
    id: &str,
) -> Result<(Subject, Step), Response> {
    let Some(sign_in) = state.passkeys.as_ref() else {
        return Err(not_set_up());
    };
    if !sign_in.from_own_page(headers) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_own_page",
            "Use the step's own page.",
        ));
    }
    let Who::Person(person) = who(state, headers).await else {
        return Err(refuse(
            StatusCode::UNAUTHORIZED,
            "signed_out",
            "Sign in again, then approve it.",
        ));
    };
    let step = own(state, &person, id).await.map_err(|_| {
        refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This root step is not yours, or not here.",
        )
    })?;
    if !step.waiting(now_ms()) {
        return Err(refuse(
            StatusCode::CONFLICT,
            "not_waiting",
            "This root step is not waiting any more. Reload the page.",
        ));
    }
    Ok((person, step))
}

/// The passkey ceremony's options: a challenge for this account and this step, and the
/// account's own passkeys.
async fn options(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let (person, step) = match waiting(&state, &headers, &id).await {
        Ok(found) => found,
        Err(response) => return response,
    };
    let Some(sign_in) = state.passkeys.as_ref() else {
        return not_set_up();
    };
    let accounts = sign_in.accounts();
    let passkeys = match accounts.passkeys_of(&person.id).await {
        Ok(passkeys) if !passkeys.is_empty() => passkeys,
        Ok(_) => {
            return refuse(
                StatusCode::CONFLICT,
                "passkey_required",
                "Add a passkey on your account page first: a root step is approved with one.",
            );
        }
        Err(_) => return unavailable(),
    };
    let challenge = accounts.confirm_challenge(&person.id, &what(&step));
    Json(serde_json::json!({
        "challenge": URL_SAFE_NO_PAD.encode(&challenge),
        "rpId": sign_in.rp_id(),
        "timeout": CHALLENGE_TTL_SECS * 1000,
        "userVerification": "required",
        "allowCredentials": passkeys
            .iter()
            .map(|p| serde_json::json!({ "type": "public-key", "id": URL_SAFE_NO_PAD.encode(&p.id) }))
            .collect::<Vec<_>>(),
    }))
    .into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApproveIn {
    challenge: String,
    id: String,
    #[serde(rename = "clientDataJSON")]
    client_data_json: String,
    authenticator_data: String,
    signature: String,
}

fn bytes(field: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(field.trim_end_matches('=')).ok()
}

/// Approve with the passkey's answer: checked as a confirmation of this step by this account,
/// then the step is signed and kept approved.
async fn approve(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<ApproveIn>,
) -> Response {
    let (person, step) = match waiting(&state, &headers, &id).await {
        Ok(found) => found,
        Err(response) => return response,
    };
    let Some(sign_in) = state.passkeys.clone() else {
        return not_set_up();
    };
    let refused = || {
        refuse(
            StatusCode::BAD_REQUEST,
            "refused",
            "That passkey did not approve it. Use this account's own passkey, and try again.",
        )
    };
    let (
        Some(challenge),
        Some(credential),
        Some(client_data),
        Some(authenticator),
        Some(signature),
    ) = (
        bytes(&input.challenge),
        bytes(&input.id),
        bytes(&input.client_data_json),
        bytes(&input.authenticator_data),
        bytes(&input.signature),
    )
    else {
        return refused();
    };
    let accounts = sign_in.accounts();
    let Ok(Some(passkey)) = accounts.passkey(&credential).await else {
        return refused();
    };
    if passkey.account != person.id {
        return refused();
    }
    let origins = sign_in.origins();
    let Ok(asserted) = check_confirm(
        sign_in.relying(&origins),
        &challenge,
        &passkey,
        Assertion {
            credential_id: &credential,
            client_data_json: &client_data,
            authenticator_data: &authenticator,
            signature: &signature,
        },
    ) else {
        return refused();
    };
    let passkey_id = match accounts.confirm(&asserted, &person.id, &what(&step)).await {
        Ok(id) => id,
        Err(error) if error.code == "invalid_ceremony" => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "expired",
                "That took too long. Press Approve again.",
            );
        }
        Err(error) if error.code == "account_store" => return unavailable(),
        Err(_) => return refused(),
    };
    let now = now_ms();
    let statement = RootStep {
        format: ROOT_STEP_FORMAT,
        id: step.id.clone(),
        hub: hub_origin(&state.hub.config.public_url),
        machine: step.ask.machine.clone(),
        generation: step.ask.generation.clone(),
        account: step.ask.account.clone(),
        client: step.ask.client.clone(),
        argv: step.ask.argv(),
        cwd: step.ask.cwd.clone(),
        timeout_ms: step.ask.timeout_ms,
        approved_at: now,
        startable_until: now + ROOT_STEP_STARTABLE_MS,
    };
    if statement.check().is_err() {
        return refuse(
            StatusCode::CONFLICT,
            "invalid_root_step",
            "This step cannot be signed as it is. Ask your AI again.",
        );
    }
    let (Ok(key), Ok(text)) = (
        store::key(&accounts.store).await,
        serde_json::to_string(&statement),
    ) else {
        return unavailable();
    };
    let signature = BASE64.encode(key.sign(&root_step_signing_message(&text)).to_bytes());
    let decided = store::decide(
        &accounts.store,
        &step.tenant,
        &step.id,
        &person.id,
        Decision::Approve {
            passkey: hex::encode(passkey_id),
            statement: text,
            signature,
        },
        now,
    )
    .await;
    match decided {
        Ok(Some(step)) => {
            record(&state, &person, &step, "root_step.approved").await;
            Json(serde_json::json!({ "next": format!("{PAGE}/{}", step.id) })).into_response()
        }
        Ok(None) => refuse(
            StatusCode::CONFLICT,
            "not_waiting",
            "This root step is not waiting any more. Reload the page.",
        ),
        Err(_) => unavailable(),
    }
}

async fn deny(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Use the step's own page.",
            Some((&format!("{PAGE}/{id}"), "The step")),
        );
    }
    let person = match signed_in(&state, &headers, &id).await {
        Ok(person) => person,
        Err(response) => return response,
    };
    let step = match own(&state, &person, &id).await {
        Ok(step) => step,
        Err(response) => return response,
    };
    let Some(sign_in) = state.passkeys.as_ref() else {
        return not_set_up();
    };
    match store::decide(
        &sign_in.accounts().store,
        &step.tenant,
        &step.id,
        &person.id,
        Decision::Deny,
        now_ms(),
    )
    .await
    {
        Ok(Some(step)) => record(&state, &person, &step, "root_step.denied").await,
        Ok(None) => {}
        Err(_) => return unavailable(),
    }
    see_other(&format!("{PAGE}/{id}"), &[])
}

/// The decision in the hub's audit, beside the tenant's chain entry.
async fn record(state: &AppState, person: &Subject, step: &Step, tool: &str) {
    state
        .hub
        .audit
        .record_after(&AuditEntry {
            subject: &person.id,
            via: "web",
            tool,
            broker: &step.ask.machine,
            operation_id: &step.id,
            outcome: "ok",
        })
        .await;
}
