//! Identity's typed endpoints (`.ai/patterns/api.md`): each one declared in [`ENDPOINTS`],
//! served by its handler here, and mounted from its declaration, so its path is written once.
//!
//! - [`IDENTITY_CONSENT_GET`]: what the connect screen shows before a person lets an AI app
//!   in. The answer is applied by the approval form (`POST /oauth/authorize`, `web/oauth.rs`
//!   `decide`), which reads the same switches; the connect screen's own POST comes with it
//!   (`connect-scopes-and-guest-merge.md` M4).

use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Endpoint, HttpMethod};
use serde_json::json;

use super::model::{AuthorizeQuery, ConsentAnswer, ConsentScope, NEVER, SessionHours};
use super::web::authorize::{self, Refused};
use crate::AppState;
use crate::config::{AI_SESSION_HOURS, DEFAULT_AI_SESSION_HOURS};
use crate::web::encode;

/// `identity_consent_get`: the app asking, the account it would act as, one switch per scope
/// it asked for, what it can never do, and the connection lengths offered.
pub const IDENTITY_CONSENT_GET: Endpoint = Endpoint {
    name: "identity_consent_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/consent",
    input: Some("AuthorizeQuery"),
    output: "ConsentAnswer",
    refusals: &[
        "not_found",
        "client_unknown",
        "redirect_unregistered",
        "unsupported_response_type",
        "invalid_request",
        "invalid_target",
        "invalid_scope",
        "sign_in_required",
        "issuer_unavailable",
    ],
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[IDENTITY_CONSENT_GET];

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

fn unavailable() -> Response {
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its store.",
        "Try again in a moment.",
    )
}

/// A request that does not check out, as JSON: an error the client may hear carries, as
/// `next`, its redirect address with the error on it, so leaving the screen tells the app.
fn refused(refused: Refused) -> Response {
    match refused {
        Refused::NotSetUp => refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub does not connect AI apps itself.",
            "Ask the hub's operator how to connect an AI app here.",
        ),
        Refused::Unavailable => unavailable(),
        Refused::Unsendable { code, why } => refuse(
            StatusCode::BAD_REQUEST,
            code,
            why,
            "Add this hub to the app again, then connect from the app.",
        ),
        Refused::ToClient {
            code,
            description,
            to,
        } => refuse(StatusCode::BAD_REQUEST, code, &description, &to),
    }
}

/// [`IDENTITY_CONSENT_GET`]. It changes nothing: approving is the approval form's.
pub async fn identity_consent_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AuthorizeQuery>,
) -> Response {
    let checked = match authorize::check(&state, &query).await {
        Ok(checked) => checked,
        Err(refusal) => return refused(refusal),
    };
    let hub = state.passkeys.clone().expect("checked");
    // As the approval page: on a hosted hub with `anonymous_connect`, Connect makes the
    // account of someone with no session; elsewhere they sign in or up first.
    let anonymous = state.hub.config.multi_tenant() && state.hub.config.live().anonymous_connect;
    let account = match hub.who(&headers).await {
        Ok(Some(person)) => Some(person.name.clone().unwrap_or(person.id)),
        Ok(None) if anonymous => None,
        Ok(None) => {
            let back = authorize::this_request(&query);
            return refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in to connect this app to your account.",
                &format!("/auth/login?return_to={}", encode(&back)),
            );
        }
        Err(()) => return unavailable(),
    };
    let Some(origin) = crate::identity::web::passkeys::origin_of(&checked.redirect_uri) else {
        return refused(Refused::Unsendable {
            code: "redirect_unregistered",
            why: "Its redirect address has no origin.",
        });
    };
    let hours = |hours: u64| u32::try_from(hours).expect("a session is a few hours");
    let answer = ConsentAnswer {
        app: checked.client.name.clone(),
        origin,
        account,
        scopes: checked
            .scopes
            .list()
            .into_iter()
            .map(|scope| ConsentScope {
                id: scope,
                label: scope.words().label.to_string(),
                tip: scope.words().tip.to_string(),
                on: true,
            })
            .collect(),
        never: NEVER.iter().map(|line| line.to_string()).collect(),
        session_hours: SessionHours {
            offered: AI_SESSION_HOURS.into_iter().map(hours).collect(),
            default: hours(DEFAULT_AI_SESSION_HOURS),
        },
    };
    ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response()
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(IDENTITY_CONSENT_GET.path, get(identity_consent_get))
}
