//! The one-time offer to make the same login on the suite's other products (ADR 0006, 0020): its
//! typed endpoints.
//!
//! - [`IDENTITY_PROPAGATION_GET`]: the offer, with exactly what it would send.
//! - [`IDENTITY_PROPAGATION_SET`]: the person's answer, recorded.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::get,
};
use devagotchi_contracts::{Endpoint, HttpMethod};

use super::super::http::{AI, answer, invalid, own, refused};
use super::super::model::PropagationSet;
use super::service;
use crate::AppState;
use crate::identity::http::{refuse, unavailable};
use crate::identity::web::passkeys::HubSignIn;

/// `identity_propagation_get`.
pub const IDENTITY_PROPAGATION_GET: Endpoint = Endpoint {
    name: "identity_propagation_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/propagation",
    input: None,
    output: "PropagationAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_propagation_set`.
pub const IDENTITY_PROPAGATION_SET: Endpoint = Endpoint {
    name: "identity_propagation_set",
    method: HttpMethod::Post,
    path: "/api/v1/identity/propagation",
    input: Some("PropagationSet"),
    output: "PropagationAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "invalid_request",
        "not_offered",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// The signed-in person, or the refusal.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    changing: bool,
) -> Result<(Arc<HubSignIn>, crate::identity::Subject), Response> {
    let hub = own(state, headers, changing, "/home")?;
    match hub.who(headers).await {
        Ok(Some(who)) => Ok((hub, who)),
        Ok(None) => Err(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in first.",
            "/auth/login?return_to=%2Fhome",
        )),
        Err(()) => Err(unavailable()),
    }
}

/// [`IDENTITY_PROPAGATION_GET`].
pub async fn identity_propagation_get(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let (hub, who) = match person(&state, &headers, false).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let issuer = service::issuer(&state.hub.config);
    match service::propagation(hub.accounts(), &who.id, issuer).await {
        Ok(view) => answer(view),
        Err(error) => refused(&error, "/home"),
    }
}

/// [`IDENTITY_PROPAGATION_SET`]: the answer recorded; nothing is sent to the issuer from here.
pub async fn identity_propagation_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<PropagationSet>, JsonRejection>,
) -> Response {
    let (hub, who) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, "/home"),
    };
    if input.answer != "yes" && input.answer != "no" {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "The answer is yes or no.",
            "/home",
        );
    }
    let Some(issuer) = service::issuer(&state.hub.config) else {
        return refuse(
            StatusCode::CONFLICT,
            "not_offered",
            "This hub names no sign-in issuer to make the login at.",
            "/home",
        );
    };
    let accounts = hub.accounts();
    let now = crate::engine::system::now_secs();
    if let Err(error) = super::store::keep(
        accounts,
        &who.id,
        &issuer.url,
        &input.answer,
        &service::FIELDS,
        now,
    )
    .await
    {
        return refused(&error, "/home");
    }
    match service::propagation(accounts, &who.id, Some(issuer)).await {
        Ok(view) => answer(view),
        Err(error) => refused(&error, "/home"),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(
        IDENTITY_PROPAGATION_GET.path,
        get(identity_propagation_get).post(identity_propagation_set),
    )
}
