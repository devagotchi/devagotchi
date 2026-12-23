//! Identity's typed endpoints (`.ai/patterns/api.md`): each one declared in [`ENDPOINTS`],
//! served by its handler here, and mounted from its declaration, so its path is written once.
//!
//! - [`IDENTITY_CONSENT_GET`]: what the approval screen (`/oauth/authorize`, served from the
//!   UI's build: `ui/src/routes/oauth/authorize/`) shows before a person lets an AI app in, and
//!   the form it posts. The browser posts that form itself to `POST /oauth/authorize`
//!   (`web/oauth.rs` `decide`), which reads the same switches and answers with the redirect to
//!   the app (`connect-scopes-and-guest-merge.md` M4).
//! - The connected apps (`identity::apps::http`): the person's AI apps, their switches and when
//!   each session ends; changing the switches and ending a session (rule 7).
//! - [`IDENTITY_SESSION_GET`]: who the browser is signed in as, and which of the hub's own pages
//!   (the operator console, the settings) the app's navigation shows them.
//! - [`IDENTITY_MOVE_GUEST_PREVIEW`] and [`IDENTITY_MOVE_GUEST_CONFIRM`]: moving the guest
//!   account a browser is signed in to into the account its proven sign-in reached (§B). The
//!   decisions are `service::move_guest`'s; the browser needs its session and the move cookie
//!   the sign-in set (`web/move_guest.rs`).

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Query, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};
use serde_json::json;

use super::accounts::sessions::SESSION_MAX_SECS;
use super::consent::{self, Asked};
use super::model::{AuthorizeQuery, MOVE_GUEST_PATH, MoveGuestConfirm};
use super::service;
use super::web::authorize::{self, Refused};
use super::web::{move_guest, passkeys::HubSignIn};
use crate::AppState;
use crate::ops::audit::AuditEntry;
use crate::web::encode;

/// `identity_consent_get`: the app asking, the account it would act as, one switch per scope
/// it asked for, what it can never do, the connection lengths offered, and the approval form
/// the screen posts (`identity::consent`).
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
        "sign_in_required",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly("consent: only the person lets an AI app act for them"),
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[
    IDENTITY_CONSENT_GET,
    IDENTITY_SESSION_GET,
    IDENTITY_MOVE_GUEST_PREVIEW,
    IDENTITY_MOVE_GUEST_CONFIRM,
    super::apps::http::IDENTITY_APPS_LIST,
    super::apps::http::IDENTITY_APP_SCOPES_SET,
    super::apps::http::IDENTITY_APP_END,
    super::profile::http::IDENTITY_PROFILE_GET,
    super::profile::http::IDENTITY_USERNAME_CHECK,
    super::profile::http::IDENTITY_PROFILE_SET,
    super::security::http::IDENTITY_SECURITY_GET,
    super::security::http::IDENTITY_SESSION_END,
    super::security::http::IDENTITY_SESSIONS_END_OTHERS,
    super::security::http::IDENTITY_PASSWORD_CHANGE,
    super::onboarding::http::IDENTITY_CLAIM_GET,
    super::onboarding::http::IDENTITY_CLAIM,
    super::onboarding::http::IDENTITY_MASTER_MAKE,
    super::onboarding::signup::http::IDENTITY_SIGN_UP_GET,
    super::onboarding::signup::http::IDENTITY_INVITE_CHECK,
    super::onboarding::signup::http::IDENTITY_SIGN_UP,
    super::onboarding::http::IDENTITY_BUILTIN_GET,
    super::onboarding::propagation::http::IDENTITY_PROPAGATION_GET,
    super::onboarding::propagation::http::IDENTITY_PROPAGATION_SET,
    super::onboarding::reset::http::IDENTITY_PASSWORD_RESET_GET,
    super::onboarding::reset::http::IDENTITY_PASSWORD_RESET_ASK,
    super::onboarding::reset::http::IDENTITY_PASSWORD_RESET,
];

/// `identity_session_get`: who the browser is signed in as (or that it is not), and whether
/// they are on the hosted hub's staff, an operator, or run the hub's settings.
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
    use crate::web::routes::{Who, who};
    let session = match who(&state, &headers).await {
        Who::Person(subject) => {
            // What every account says that this one still lacks: the shell sends it to finish
            // its account first (the profile gate, ADR 0020). The built-in account lacks nothing.
            let (builtin, needs_profile) = match &state.passkeys {
                Some(hub) => {
                    let accounts = hub.accounts();
                    let builtin = match accounts.is_builtin(&subject.id).await {
                        Ok(builtin) => builtin,
                        Err(_) => return crate::web::routes::unavailable(),
                    };
                    let missing = match accounts.missing(&subject.id).await {
                        Ok(missing) => missing.is_some_and(|missing| missing.any()),
                        Err(_) => return crate::web::routes::unavailable(),
                    };
                    (builtin, missing)
                }
                None => (false, false),
            };
            super::model::SessionAnswer {
                builtin,
                needs_profile,
                signed_in: true,
                // A name the person gave, never the stand-in a new account carries until they do
                // ("Your account", or a claim's "Owner"): the app then greets them without one.
                name: subject.name.clone().filter(|name| {
                    name != super::accounts::identities::UNNAMED
                        && name != super::accounts::claim::DEFAULT_NAME
                }),
                staff: crate::authz::http::on_staff(&state, &subject.id),
                // Who runs the staff (`staff:manage`), as the shell names them.
                operator: crate::authz::http::on_staff(&state, &subject.id)
                    && crate::authz::http::can(
                        &state,
                        &subject.id,
                        crate::authz::model::Permission::StaffManage,
                    ),
                settings: crate::settings::web::owner::is_owner(&state, &subject),
                permissions: if crate::authz::http::on_staff(&state, &subject.id) {
                    crate::authz::http::holds(&state, &subject.id)
                        .into_iter()
                        .map(|permission| permission.as_str().to_string())
                        .collect()
                } else {
                    Vec::new()
                },
            }
        }
        Who::SignedOut | Who::NotSetUp => super::model::SessionAnswer {
            builtin: false,
            needs_profile: false,
            signed_in: false,
            name: None,
            staff: false,
            operator: false,
            settings: false,
            permissions: Vec::new(),
        },
        Who::Unavailable => return crate::web::routes::unavailable(),
    };
    (
        [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
        Json(session),
    )
        .into_response()
}

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
pub(crate) fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

pub(crate) fn unavailable() -> Response {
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
    let anonymous = state.hub.config.connects_anonymously();
    let sign_in = format!(
        "/auth/login?return_to={}",
        encode(&authorize::this_request(&query))
    );
    let account = match hub.who(&headers).await {
        Ok(Some(person)) => Some(person.name.clone().unwrap_or(person.id)),
        Ok(None) if anonymous => None,
        Ok(None) => {
            return refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in to connect this app to your account.",
                &sign_in,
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
    let answer = consent::answer(Asked {
        app: &checked.client.name,
        origin,
        account,
        scopes: &checked.scopes,
        request: [
            ("client_id", checked.client.id.clone()),
            ("redirect_uri", checked.redirect_uri.clone()),
            ("code_challenge", checked.challenge.clone()),
            ("resource", checked.resource.clone()),
            ("scope", checked.scopes.claim()),
            ("state", checked.state.clone().unwrap_or_default()),
        ],
        sign_in,
    });
    ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response()
}

/// `identity_move_guest_preview`: what moving the guest this browser is signed in to into the
/// account its proven sign-in reached would do, with every clash to answer. It writes nothing.
pub const IDENTITY_MOVE_GUEST_PREVIEW: Endpoint = Endpoint {
    name: "identity_move_guest_preview",
    method: HttpMethod::Get,
    path: "/api/v1/identity/move-guest",
    input: None,
    output: "MoveGuestPreview",
    refusals: MOVE_REFUSALS,
    ai: Ai::PersonOnly("sign-in: it shows the move the browser's own sign-in proved"),
    gate: None,
};

/// `identity_move_guest_confirm`: move it, with an answer for every clash, in one transaction;
/// the receipt. The browser is signed in to the account afterwards, and the guest's sessions
/// have ended.
pub const IDENTITY_MOVE_GUEST_CONFIRM: Endpoint = Endpoint {
    name: "identity_move_guest_confirm",
    method: HttpMethod::Post,
    path: "/api/v1/identity/move-guest",
    input: Some("MoveGuestConfirm"),
    output: "MoveGuestReceipt",
    refusals: MOVE_REFUSALS,
    ai: Ai::PersonOnly(
        "sign-in: it moves the guest into the account the browser's own sign-in proved",
    ),
    gate: None,
};

/// What the move answers with, each with its `next` ([`move_refused`]).
const MOVE_REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "move_expired",
    "no_account",
    "same_account",
    "not_a_guest",
    "account_disabled",
    "guest_in_organisation",
    "clash_unanswered",
    "clash_unknown",
    "choice_unavailable",
    "invalid_request",
    "invalid_name",
    "name_taken",
    "board_workflow_kept",
    "too_many_boards",
    "issuer_unavailable",
];

/// A move's refusal, with what to do next: a choice to make again on the move screen, or the
/// account page.
fn move_refused(error: &BridgeError) -> Response {
    let (status, next) = match error.code.as_str() {
        "account_store" => return unavailable(),
        "account_disabled" => (StatusCode::FORBIDDEN, "Ask the hub's owner."),
        "no_account" => (StatusCode::CONFLICT, "/account#secure"),
        "same_account" | "not_a_guest" | "guest_in_organisation" => {
            (StatusCode::CONFLICT, "/account")
        }
        "clash_unknown" | "choice_unavailable" | "invalid_request" | "invalid_name" => {
            (StatusCode::BAD_REQUEST, MOVE_GUEST_PATH)
        }
        _ => (StatusCode::CONFLICT, MOVE_GUEST_PATH),
    };
    refuse(status, &error.code, &error.message, next)
}

/// The guest this browser is signed in to and the account its sign-in reached: the session
/// says the first, the move cookie (`web/move_guest.rs`) the pair, and they must agree.
async fn moving(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(Arc<HubSignIn>, String, String), Response> {
    let Some(hub) = state.passkeys.clone() else {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no accounts of its own.",
            "Ask the hub's operator.",
        ));
    };
    let guest = match hub.who(headers).await {
        Ok(Some(guest)) => guest,
        Ok(None) => {
            return Err(refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Moving a guest account takes this browser signed in to it.",
                "/account",
            ));
        }
        Err(()) => return Err(unavailable()),
    };
    match move_guest::unseal(&hub, headers) {
        Some((sealed, into)) if sealed == guest.id => Ok((hub, guest.id, into)),
        _ => Err(refuse(
            StatusCode::CONFLICT,
            "move_expired",
            "Sign in with your own account again, from this guest account's page, to move it.",
            "/account#secure",
        )),
    }
}

/// [`IDENTITY_MOVE_GUEST_PREVIEW`]. Only the hub's own pages read it.
pub async fn identity_move_guest_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin") {
        return not_from_this_hub();
    }
    let (hub, guest, into) = match moving(&state, &headers).await {
        Ok(moving) => moving,
        Err(refusal) => return refusal,
    };
    match service::move_guest_preview(hub.accounts(), &guest, &into).await {
        Ok(preview) => ([(header::CACHE_CONTROL, "no-store")], Json(preview)).into_response(),
        Err(error) => move_refused(&error),
    }
}

fn not_from_this_hub() -> Response {
    refuse(
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
        "Only this hub's own pages move an account.",
        "/account",
    )
}

/// [`IDENTITY_MOVE_GUEST_CONFIRM`]: the move, its audit line, then a new session for the
/// account (a different account signs in: identity-and-config K4).
pub async fn identity_move_guest_confirm(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<MoveGuestConfirm>, JsonRejection>,
) -> Response {
    let (hub, guest, into) = match moving(&state, &headers).await {
        Ok(moving) => moving,
        Err(refusal) => return refusal,
    };
    if !hub.from_own_page(&headers) {
        return not_from_this_hub();
    }
    let Ok(Json(input)) = input else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "The answer is `{choices: [{kind, name, choice, rename?}]}`.",
            MOVE_GUEST_PATH,
        );
    };
    let accounts = hub.accounts().clone();
    let audit = state.hub.audit.clone();
    let (moved_guest, moved_into) = (guest.clone(), into.clone());
    // The move and its audit line finish together even if the browser goes away.
    let done = tokio::spawn(async move {
        let receipt =
            service::move_guest(&accounts, &moved_guest, &moved_into, &input.choices).await;
        let outcome = receipt
            .as_ref()
            .map_or_else(|error| error.code.clone(), |_| "ok".into());
        let entry = AuditEntry {
            subject: &moved_guest,
            via: "passkey",
            tool: IDENTITY_MOVE_GUEST_CONFIRM.name,
            broker: "",
            operation_id: &moved_into,
            outcome: &outcome,
        };
        if let Err(error) = audit.record(&entry).await {
            tracing::error!(target: "hub", "identity: audit: {error}");
        }
        receipt
    })
    .await;
    let receipt = match done {
        Ok(Ok(receipt)) => receipt,
        Ok(Err(error)) => return move_refused(&error),
        Err(_) => return unavailable(),
    };
    let accounts = hub.accounts();
    if let Ok(Some(account)) = accounts.get(&into).await
        && account.owner
    {
        hub.learn_owner_of(&account.id);
    }
    let mut cookies = vec![move_guest::cleared(&hub)];
    match accounts.open_session(&into, None).await {
        Ok(token) => cookies.push(hub.cookie(hub.session_cookie(), &token, SESSION_MAX_SECS)),
        // Moved and committed: the receipt stands, and the person signs in again.
        Err(error) => tracing::error!(target: "hub", "account store: {}", error.message),
    }
    let mut response = ([(header::CACHE_CONTROL, "no-store")], Json(receipt)).into_response();
    for cookie in cookies {
        if let Ok(value) = HeaderValue::from_str(&cookie) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    response
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .merge(super::apps::http::routes())
        .merge(super::profile::http::routes())
        .merge(super::security::http::routes())
        .merge(super::onboarding::http::routes())
        .route(IDENTITY_CONSENT_GET.path, get(identity_consent_get))
        .route(IDENTITY_SESSION_GET.path, get(identity_session_get))
        .route(
            IDENTITY_MOVE_GUEST_PREVIEW.path,
            get(identity_move_guest_preview),
        )
        .route(
            IDENTITY_MOVE_GUEST_CONFIRM.path,
            post(identity_move_guest_confirm),
        )
}
