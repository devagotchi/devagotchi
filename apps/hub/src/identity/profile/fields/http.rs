//! The sign-up fields' typed endpoints (`.ai/engine/patterns/api.md`), listed in identity's
//! `ENDPOINTS` and mounted by identity's `routes()`: Cloud Admin › Settings › Sign-up fields.
//!
//! - [`IDENTITY_FIELDS_GET`]: the table (every customer, each of the site's plans, staff), each
//!   cell as set, in force and why it is locked; the latest changes, with who and when; and whether
//!   the person reading changes it. Staff whose roles include `service:read`, as the Settings
//!   section's pages are read.
//! - [`IDENTITY_FIELDS_SET`]: cells changed, all or none, `settings:manage` from this hub's own
//!   pages, in force at once and each change on the home tenant's chain.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::model::{
    CHANGED_EVENT, FIELDS_PATH, FieldsAnswer, FieldsChange, FieldsSet, HISTORY_MAX, change_of,
};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::accounts::Accounts;
use crate::identity::authz::http::{allowed, can, refuse};
use crate::identity::authz::model::Permission;

const STAFF_ONLY: Ai = Ai::PersonOnly(
    "the hub's staff: what each kind of account is asked is a person's to decide, in Cloud Admin",
);

/// `identity_fields_get`: the sign-up fields of every kind of account. `service:read`.
pub const IDENTITY_FIELDS_GET: Endpoint = Endpoint {
    name: "identity_fields_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/fields",
    input: None,
    output: "FieldsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "issuer_unavailable",
    ],
    ai: STAFF_ONLY,
    gate: None,
};

/// `identity_fields_set`: cells of the table changed. `settings:manage`.
pub const IDENTITY_FIELDS_SET: Endpoint = Endpoint {
    name: "identity_fields_set",
    method: HttpMethod::Post,
    path: "/api/v1/identity/fields",
    input: Some("FieldsSet"),
    output: "FieldsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "field_locked",
        "unknown_plan",
        "issuer_unavailable",
    ],
    ai: STAFF_ONLY,
    gate: None,
};

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// A refusal the accounts gave, as the page reads it; the store failing as `unavailable`.
fn refused(error: &BridgeError) -> Response {
    let status = match error.code.as_str() {
        "invalid_request" | "field_locked" | "unknown_plan" => StatusCode::BAD_REQUEST,
        _ => {
            tracing::error!(target: "hub", code = %error.code, "sign-up fields: {}", error.message);
            return crate::identity::http::unavailable();
        }
    };
    refuse(status, &error.code, &error.message, FIELDS_PATH)
}

/// Who `actor` is to `me`: their name (their account's id when they gave none), or the word for
/// what is not an account, and whether it is `me`.
async fn who(accounts: &Accounts, me: &Subject, actor: &str) -> (String, bool) {
    let name = match accounts.get(actor).await {
        Ok(Some(account)) if !account.name.is_empty() => account.name,
        _ => actor.to_string(),
    };
    (name, actor == me.id)
}

/// The latest changes, from the home tenant's chain, each with who made it.
async fn changes(accounts: &Accounts, me: &Subject) -> Result<Vec<FieldsChange>, BridgeError> {
    let home = accounts.home_tenant().await?;
    let events = accounts
        .events_of(&home, CHANGED_EVENT, HISTORY_MAX)
        .await?;
    let mut out = Vec::with_capacity(events.len());
    for event in events {
        let Some(change) = change_of(&event.detail) else {
            continue;
        };
        let (by, you) = who(accounts, me, &event.actor).await;
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(event.at);
        out.push(FieldsChange {
            at: devagotchi_contracts::utc_rfc3339(at),
            by,
            you,
            kind: change.kind,
            plan: change.plan,
            field: change.field,
            ask: change.ask,
        });
    }
    Ok(out)
}

/// The page's answer for `me`.
async fn table(
    accounts: &Accounts,
    me: &Subject,
    can_change: bool,
) -> Result<FieldsAnswer, BridgeError> {
    Ok(FieldsAnswer {
        rows: accounts.fields_table().await?,
        changes: changes(accounts, me).await?,
        can_change,
    })
}

/// [`IDENTITY_FIELDS_GET`].
pub async fn identity_fields_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match allowed(&state, &headers, Permission::ServiceRead).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Some(hub) = &state.passkeys else {
        return crate::identity::http::unavailable();
    };
    let can_change = can(&state, &me.id, Permission::SettingsManage);
    match table(hub.accounts(), &me, can_change).await {
        Ok(found) => answer(found),
        Err(error) => refused(&error),
    }
}

/// [`IDENTITY_FIELDS_SET`].
pub async fn identity_fields_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<FieldsSet>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::SettingsManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => {
            let why = format!("{} Nothing was changed.", rejection.body_text());
            return refused(&BridgeError::new("invalid_request", why));
        }
    };
    let Some(hub) = &state.passkeys else {
        return crate::identity::http::unavailable();
    };
    let accounts = hub.accounts().clone();
    let by = me.id.clone();
    // A task of its own, so the cells and their records on the chain are kept whole even if the
    // browser goes away; still the request's, so its lines in the log keep its id.
    let done = tokio::spawn(crate::identity::accounts::sessions::carried(async move {
        accounts.set_fields(&by, &input.changes).await
    }))
    .await;
    match done {
        Ok(Ok(_)) => {}
        Ok(Err(error)) => return refused(&error),
        Err(_) => return crate::identity::http::unavailable(),
    }
    match table(hub.accounts(), &me, true).await {
        Ok(found) => answer(found),
        Err(error) => refused(&error),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(
        IDENTITY_FIELDS_GET.path,
        get(identity_fields_get).post(identity_fields_set),
    )
}
