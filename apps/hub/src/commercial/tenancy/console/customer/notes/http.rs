//! The staff's notes' typed endpoints (`.ai/engine/patterns/api.md`, POA&M 77), listed with the
//! operator's (`tenancy::operator::http::ENDPOINTS`), one `tenancy` client: on a customer's page,
//! [`TENANCY_NOTE_ADD`] a note and [`TENANCY_NOTE_DELETE`] one's own, each answering the notes as
//! they now stand. Each passes the one gate (`crate::identity::authz::http::allowed`) from the hub's own
//! pages, for staff holding `customers:manage`; the notes are read with the page
//! (`customers:read`, `tenancy_customer_get`), and the database holds the same rule
//! (`store.rs`).

use std::collections::BTreeMap;

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use devagotchi_contracts::{Ai, BridgeError, BridgeResult, Endpoint, HttpMethod};

use super::model::{NOTE_MAX, NoteAdd, NoteDelete, NotesAnswer, StaffNote};
use super::store;
use crate::AppState;
use crate::commercial::tenancy::console::customer::model::CUSTOMER_PATH;
use crate::identity::accounts::Accounts;
use crate::identity::authz::http::{allowed, refuse};
use crate::identity::authz::model::Permission;

const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "invalid_note",
    "unknown_tenant",
    "unknown_note",
    "not_your_note",
];

const STAFF_ONLY: Ai = Ai::PersonOnly(
    "the hub's staff: what staff keep about a customer is a person's to write, on the customer's page",
);

/// `tenancy_note_add`: a note about a customer, by the staff member writing it.
/// `customers:manage`.
pub const TENANCY_NOTE_ADD: Endpoint = Endpoint {
    name: "tenancy_note_add",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/notes",
    input: Some("NoteAdd"),
    output: "NotesAnswer",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// `tenancy_note_delete`: one of the staff member's own notes deleted. `customers:manage`.
pub const TENANCY_NOTE_DELETE: Endpoint = Endpoint {
    name: "tenancy_note_delete",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/notes/delete",
    input: Some("NoteDelete"),
    output: "NotesAnswer",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// The notes about `tenant` as `me` sees them, each with its author's name.
pub(in crate::commercial::tenancy::console::customer) async fn notes_of(
    accounts: &Accounts,
    me: &str,
    tenant: &str,
) -> BridgeResult<Vec<StaffNote>> {
    let kept = store::list(accounts.store(), me, tenant).await?;
    let mut names: BTreeMap<String, Option<String>> = BTreeMap::new();
    for note in &kept {
        if !names.contains_key(&note.author) {
            let name = accounts
                .get(&note.author)
                .await?
                .map(|account| account.name);
            names.insert(note.author.clone(), name);
        }
    }
    Ok(kept
        .into_iter()
        .map(|note| StaffNote {
            author_name: names.get(&note.author).cloned().flatten(),
            own: note.author == me,
            id: note.id,
            at: note.created_at,
            author: note.author,
            text: note.body,
        })
        .collect())
}

/// A note's id: `note_` and 16 lowercase base32 characters.
fn new_id(random: [u8; 10]) -> String {
    let plain = crate::identity::accounts::new_account_id({
        let mut wide = [0u8; 16];
        wide[..10].copy_from_slice(&random);
        wide
    });
    format!("note_{}", &plain["acct_".len().."acct_".len() + 16])
}

/// A refusal of the notes', with its status; the store failing as `unavailable`.
fn refused(error: &BridgeError) -> Response {
    let status = match error.code.as_str() {
        "invalid_request" | "invalid_note" => StatusCode::BAD_REQUEST,
        "unknown_tenant" | "unknown_note" => StatusCode::NOT_FOUND,
        "not_your_note" => StatusCode::FORBIDDEN,
        _ => {
            tracing::error!(target: "hub", "staff notes: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    refuse(status, &error.code, &error.message, CUSTOMER_PATH)
}

/// The staff member behind a change, their input and the accounts, or the refusal.
async fn changing<'a, T>(
    state: &'a AppState,
    headers: &HeaderMap,
    input: Result<Json<T>, JsonRejection>,
) -> Result<(String, T, &'a Accounts), Response> {
    let me = allowed(state, headers, Permission::CustomersManage).await?;
    let Json(input) = input.map_err(|rejection| {
        refused(&BridgeError::new("invalid_request", rejection.body_text()))
    })?;
    let hub = state
        .passkeys
        .as_ref()
        .ok_or_else(crate::ui::web::routes::unavailable)?;
    Ok((me.id, input, hub.accounts()))
}

/// The notes about `tenant` now, as `me` sees them.
async fn answered(accounts: &Accounts, me: &str, tenant: &str) -> Response {
    match notes_of(accounts, me, tenant).await {
        Ok(notes) => (
            [(axum::http::header::CACHE_CONTROL, "no-store")],
            Json(NotesAnswer {
                tenant: tenant.to_string(),
                notes,
            }),
        )
            .into_response(),
        Err(error) => refused(&error),
    }
}

/// [`TENANCY_NOTE_ADD`].
pub async fn tenancy_note_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<NoteAdd>, JsonRejection>,
) -> Response {
    let (me, input, accounts) = match changing(&state, &headers, input).await {
        Ok(changing) => changing,
        Err(refusal) => return refusal,
    };
    let text = input.text.trim();
    if text.is_empty() || text.chars().count() > NOTE_MAX {
        let why = format!("a note says something, in at most {NOTE_MAX} characters");
        return refused(&BridgeError::new("invalid_note", why));
    }
    let id = new_id(crate::engine::system::random::<10>());
    let now = crate::engine::system::now_secs();
    let tenant = input.tenant.as_str();
    if let Err(error) = store::add(accounts.store(), (&me, tenant), &id, text, now).await {
        return refused(&error);
    }
    answered(accounts, &me, tenant).await
}

/// [`TENANCY_NOTE_DELETE`].
pub async fn tenancy_note_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<NoteDelete>, JsonRejection>,
) -> Response {
    let (me, input, accounts) = match changing(&state, &headers, input).await {
        Ok(changing) => changing,
        Err(refusal) => return refusal,
    };
    let now = crate::engine::system::now_secs();
    let tenant = input.tenant.as_str();
    if let Err(error) = store::delete(accounts.store(), (&me, tenant), &input.note, now).await {
        return refused(&error);
    }
    answered(accounts, &me, tenant).await
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(TENANCY_NOTE_ADD.path, post(tenancy_note_add))
        .route(TENANCY_NOTE_DELETE.path, post(tenancy_note_delete))
}
