//! Notify's typed endpoints (`.ai/engine/patterns/api.md`): a person's phone notifications, for the app's
//! opt-in (`apps/web/src/coldlight/patterns/PushOptIn`). The page script's `/push/subscribe`
//! (`notify/web`) keeps the same subscriptions through the same [`keep`], and the approvals page's
//! "Send me a test approval" sends the same test through the same [`send_test`].
//!
//! - [`NOTIFY_PUSH_GET`]: whether this hub notifies, the key a browser subscribes with, and how
//!   many of the person's phones it notifies.
//! - [`NOTIFY_PUSH_SUBSCRIBE`]: keep this browser's subscription for the person.
//! - [`NOTIFY_PUSH_UNSUBSCRIBE`]: forget it: the person turned this browser's notifications off.
//! - [`NOTIFY_PUSH_TEST`]: send the person a test approval that runs nothing, so they see a
//!   notification arrive and their answer come back.
//!
//! Who is asking comes from the browser's session, never from the request; a change comes only
//! from this hub's own pages. Each is behind the release flag `notify.push` (`model::PUSH`): off,
//! a person who may call it is answered `not_available`.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, Gate, HttpMethod};
use serde_json::json;

use super::model::{PUSH, PushAnswer, PushSubscribe, PushTested, PushUnsubscribe};
use super::web::{NotKept, keep};
use crate::AppState;
use crate::agenticff::web::approvals::{NotTested, send_test};
use crate::identity::Subject;
use crate::ui::web::routes::{Who, who};

const OWN: Ai = Ai::PersonOnly("a person's notifications are their own browser's, turned on there");

/// Where the opt-in is: the person's Home.
const HOME: &str = "/home";

/// `notify_push_get`: whether this hub notifies, its public key, the person's phones.
pub const NOTIFY_PUSH_GET: Endpoint = Endpoint {
    name: "notify_push_get",
    method: HttpMethod::Get,
    path: "/api/v1/notify/push",
    input: None,
    output: "PushAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_a_person",
        "not_available",
        "issuer_unavailable",
    ],
    ai: OWN,
    gate: Some(Gate::flag(PUSH.key)),
};

/// `notify_push_subscribe`: keep this browser's subscription for the person.
pub const NOTIFY_PUSH_SUBSCRIBE: Endpoint = Endpoint {
    name: "notify_push_subscribe",
    method: HttpMethod::Post,
    path: "/api/v1/notify/push/subscribe",
    input: Some("PushSubscribe"),
    output: "PushAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_a_person",
        "not_available",
        "invalid_request",
        "push_not_set_up",
        "bad_subscription",
        "issuer_unavailable",
    ],
    ai: OWN,
    gate: Some(Gate::flag(PUSH.key)),
};

/// `notify_push_unsubscribe`: forget this browser's subscription; the person turned it off.
pub const NOTIFY_PUSH_UNSUBSCRIBE: Endpoint = Endpoint {
    name: "notify_push_unsubscribe",
    method: HttpMethod::Post,
    path: "/api/v1/notify/push/unsubscribe",
    input: Some("PushUnsubscribe"),
    output: "PushAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_a_person",
        "not_available",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: OWN,
    gate: Some(Gate::flag(PUSH.key)),
};

/// `notify_push_test`: a test approval to the person's phones.
pub const NOTIFY_PUSH_TEST: Endpoint = Endpoint {
    name: "notify_push_test",
    method: HttpMethod::Post,
    path: "/api/v1/notify/push/test",
    input: None,
    output: "PushTested",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_a_person",
        "not_available",
        "early_access",
        "push_not_set_up",
        "no_board",
        "no_phone",
        "issuer_unavailable",
    ],
    ai: OWN,
    gate: Some(Gate::flag(PUSH.key)),
};

/// Every notify endpoint, its mail sub-domain's with them (`super::mail::http`), for the API's
/// list and its generated client.
pub const ENDPOINTS: &[Endpoint] = &[
    NOTIFY_PUSH_GET,
    NOTIFY_PUSH_SUBSCRIBE,
    NOTIFY_PUSH_UNSUBSCRIBE,
    NOTIFY_PUSH_TEST,
    super::mail::http::NOTIFY_MAIL_GET,
    super::mail::http::NOTIFY_MAIL_SAVE,
    super::mail::http::NOTIFY_MAIL_TEST,
    super::mail::records::http::NOTIFY_MAIL_RECORDS_GET,
    super::mail::records::http::NOTIFY_MAIL_RECORDS_SET,
];

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(NOTIFY_PUSH_GET.path, get(push_get))
        .route(NOTIFY_PUSH_SUBSCRIBE.path, post(push_subscribe))
        .route(NOTIFY_PUSH_UNSUBSCRIBE.path, post(push_unsubscribe))
        .route(NOTIFY_PUSH_TEST.path, post(push_test))
        .merge(super::mail::http::routes())
}

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn unavailable() -> Response {
    refuse(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not reach its store just now. Nothing changed; try again.",
        HOME,
    )
}

/// The person this browser is signed in to, asked from this hub's own pages only (a change must
/// also carry this hub's origin), who gets approvals (`Hub::may_approve`), with `endpoint`'s flag
/// on for them.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    endpoint: &Endpoint,
) -> Result<Subject, Response> {
    let changing = endpoint.method != HttpMethod::Get;
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    if site.is_some_and(|site| site != "same-origin")
        || (changing && !crate::ui::web::from_this_hub(headers, &state.hub.config))
    {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Turn notifications on from this hub's own pages.",
            HOME,
        ));
    }
    match who(state, headers).await {
        Who::Person(subject) if state.hub.may_approve(&subject) => {
            match crate::ops::flags::http::gate(state, endpoint, Some(&subject)) {
                Some(refused) => Err(refused),
                None => Ok(subject),
            }
        }
        Who::Person(_) => Err(refuse(
            StatusCode::FORBIDDEN,
            "not_a_person",
            "Only a person's own account gets notifications here.",
            HOME,
        )),
        Who::SignedOut => Err(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to turn notifications on for this phone.",
            "/auth/login?return_to=%2Fhome",
        )),
        Who::NotSetUp => Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub keeps no accounts of its own, so it notifies nobody.",
            HOME,
        )),
        Who::Unavailable => Err(unavailable()),
    }
}

async fn answer_for(state: &AppState, subject: &Subject) -> PushAnswer {
    let push = state.hub.push.clone();
    let phones = match &push {
        Some(push) => push.phones_for(std::slice::from_ref(&subject.id)).await,
        None => 0,
    };
    PushAnswer {
        available: push.is_some(),
        public_key: push.map(|p| p.public_key.clone()),
        phones: u32::try_from(phones).unwrap_or(u32::MAX),
    }
}

/// [`NOTIFY_PUSH_GET`].
pub async fn push_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match person(&state, &headers, &NOTIFY_PUSH_GET).await {
        Ok(me) => answer(answer_for(&state, &me).await),
        Err(refused) => refused,
    }
}

/// [`NOTIFY_PUSH_SUBSCRIBE`].
pub async fn push_subscribe(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<PushSubscribe>, JsonRejection>,
) -> Response {
    let me = match person(&state, &headers, &NOTIFY_PUSH_SUBSCRIBE).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    let Ok(Json(sub)) = input else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Send the browser's subscription as PushSubscription.toJSON() gives it.",
            HOME,
        );
    };
    match keep(
        &state,
        &me.id,
        &sub.endpoint,
        &sub.keys.p256dh,
        &sub.keys.auth,
    )
    .await
    {
        Ok(()) => answer(answer_for(&state, &me).await),
        Err(NotKept::NotSetUp) => refuse(
            StatusCode::NOT_FOUND,
            "push_not_set_up",
            "This hub sends no notifications.",
            HOME,
        ),
        Err(NotKept::Bad) => refuse(
            StatusCode::BAD_REQUEST,
            "bad_subscription",
            "This browser's subscription is not one the hub can use. Turn notifications off and on again in the browser's site settings.",
            HOME,
        ),
        Err(NotKept::Store) => unavailable(),
    }
}

/// [`NOTIFY_PUSH_UNSUBSCRIBE`]. Forgetting a subscription the person does not have changes
/// nothing and answers the same: the browser that asked is off either way.
pub async fn push_unsubscribe(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<PushUnsubscribe>, JsonRejection>,
) -> Response {
    let me = match person(&state, &headers, &NOTIFY_PUSH_UNSUBSCRIBE).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    let Ok(Json(sub)) = input else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Send the browser's subscription endpoint.",
            HOME,
        );
    };
    if let Some(push) = state.hub.push.clone()
        && push
            .devices()
            .drop_push_of(&me.id, &sub.endpoint)
            .await
            .is_err()
    {
        return unavailable();
    }
    answer(answer_for(&state, &me).await)
}

/// [`NOTIFY_PUSH_TEST`].
pub async fn push_test(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match person(&state, &headers, &NOTIFY_PUSH_TEST).await {
        Ok(me) => me,
        Err(refused) => return refused,
    };
    match send_test(&state, &me).await {
        Ok(phones) => answer(PushTested {
            phones: u32::try_from(phones).unwrap_or(u32::MAX),
        }),
        Err(NotTested::Waiting(refused)) => refuse(
            StatusCode::FORBIDDEN,
            "early_access",
            &refused.message,
            HOME,
        ),
        Err(NotTested::NoPush) => refuse(
            StatusCode::NOT_FOUND,
            "push_not_set_up",
            "This hub sends no notifications.",
            HOME,
        ),
        Err(NotTested::NoBoard) => refuse(
            StatusCode::FORBIDDEN,
            "no_board",
            "This account decides approvals on no board yet, so there is nothing to test with.",
            HOME,
        ),
        Err(NotTested::NoPhone) => refuse(
            StatusCode::CONFLICT,
            "no_phone",
            "Turn on notifications for this phone first; then the test reaches it.",
            HOME,
        ),
        Err(NotTested::Unavailable | NotTested::Unanswered) => unavailable(),
    }
}
