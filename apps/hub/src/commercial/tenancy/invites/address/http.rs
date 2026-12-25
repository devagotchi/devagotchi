//! The friendly address's typed endpoint (`.ai/engine/patterns/api.md`, POA&M 322), listed with the
//! invites' (`tenancy::operator::http::ENDPOINTS`) in the one `tenancy` client: Cloud Admin ›
//! Sign-ups › Invites asks it as staff type. It passes the one gate (`crate::identity::authz::http::allowed`)
//! with `invites:manage`, as making an invite does. It changes nothing: a label checked free is
//! not held for the invite, and the space that takes it first has it.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::HeaderMap,
    response::Response,
    routing::post,
};
use devagotchi_contracts::{Endpoint, HttpMethod};

use super::super::http::{REFUSALS, STAFF_ONLY, answer, invalid, refused};
use super::model::InviteAddressIn;
use crate::AppState;
use crate::identity::authz::http::allowed;
use crate::identity::authz::model::Permission;

/// `tenancy_invite_address`: the friendly address for the space an invite makes, as typed or
/// proposed from who it is for, where it stands now and its words.
pub const TENANCY_INVITE_ADDRESS: Endpoint = Endpoint {
    name: "tenancy_invite_address",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/invites/address",
    input: Some("InviteAddressIn"),
    output: "InviteAddress",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// [`TENANCY_INVITE_ADDRESS`].
pub async fn tenancy_invite_address(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<InviteAddressIn>, JsonRejection>,
) -> Response {
    if let Err(refusal) = allowed(&state, &headers, Permission::InvitesManage).await {
        return refusal;
    }
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection),
    };
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    match hub.accounts().invite_address(&input).await {
        Ok(address) => answer(address),
        Err(error) => refused(&error),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(TENANCY_INVITE_ADDRESS.path, post(tenancy_invite_address))
}
