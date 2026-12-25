//! `identity_session_get` over HTTP: [`IDENTITY_SESSION_GET`], declared beside its handler.

use std::collections::BTreeMap;

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, HeaderValue, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::model::SessionAnswer;
use crate::AppState;

/// `identity_session_get`: the one answer the UI renders from (ADR 0027 point 2): who the
/// browser is signed in as (or that it is not), whether they are on the hosted hub's staff, an
/// operator, or run the hub's settings, and what they may do, what is on for them and what their
/// plan includes.
pub const IDENTITY_SESSION_GET: Endpoint = Endpoint {
    name: "identity_session_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/session",
    input: None,
    output: "SessionAnswer",
    refusals: &[],
    ai: Ai::PersonOnly("sign-in: it says who the browser itself is signed in as"),
    gate: None,
};

/// [`IDENTITY_SESSION_GET`]. Signed out is an answer, not a refusal: the shell shows sign-in.
pub async fn identity_session_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    use crate::ui::web::routes::{Who, who};
    let session = match who(&state, &headers).await {
        Who::Person(subject) => {
            // What every account says that this one still lacks: the shell sends it to finish
            // its account first (the profile gate, ADR 0020). The built-in account lacks nothing.
            let (builtin, needs_profile) = match &state.passkeys {
                Some(hub) => {
                    let accounts = hub.accounts();
                    let builtin = match accounts.is_builtin(&subject.id).await {
                        Ok(builtin) => builtin,
                        Err(_) => return crate::ui::web::routes::unavailable(),
                    };
                    let missing = match accounts.missing(&subject.id).await {
                        Ok(missing) => missing.is_some_and(|missing| missing.any()),
                        Err(_) => return crate::ui::web::routes::unavailable(),
                    };
                    (builtin, missing)
                }
                None => (false, false),
            };
            SessionAnswer {
                builtin,
                needs_profile,
                signed_in: true,
                // A name the person gave, never the stand-in a new account carries until they do
                // ("Your account", or a claim's "Owner"): the app then greets them without one.
                name: subject.name.clone().filter(|name| {
                    name != crate::identity::accounts::identities::UNNAMED
                        && name != crate::identity::accounts::claim::DEFAULT_NAME
                }),
                staff: crate::identity::authz::http::on_staff(&state, &subject.id),
                // Who runs the staff (`staff:manage`), as the shell names them.
                operator: crate::identity::authz::http::on_staff(&state, &subject.id)
                    && crate::identity::authz::http::can(
                        &state,
                        &subject.id,
                        crate::identity::authz::model::Permission::StaffManage,
                    ),
                settings: crate::ops::settings::web::owner::is_owner(&state, &subject),
                permissions: crate::identity::authz::http::holds(&state, &subject.id)
                    .into_iter()
                    .collect(),
                flags: crate::ops::flags::http::for_ui(&state, Some(&subject)),
                entitlements: BTreeMap::new(),
            }
        }
        // Signed out is told what is on too: the sign-up page and Connect read the same rule.
        Who::SignedOut | Who::NotSetUp => SessionAnswer {
            builtin: false,
            needs_profile: false,
            signed_in: false,
            name: None,
            staff: false,
            operator: false,
            settings: false,
            permissions: Vec::new(),
            flags: crate::ops::flags::http::for_ui(&state, None),
            entitlements: BTreeMap::new(),
        },
        Who::Unavailable => return crate::ui::web::routes::unavailable(),
    };
    (
        [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
        Json(session),
    )
        .into_response()
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(IDENTITY_SESSION_GET.path, get(identity_session_get))
}
