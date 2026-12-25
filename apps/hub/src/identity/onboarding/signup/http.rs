//! Sign-up's typed endpoints (ADR 0020, POA&M 87): every account on a hosted hub but the master,
//! with an invite code or by the sign-up rule, each field held to every account's rules.
//!
//! - [`IDENTITY_SIGN_UP_GET`]: the rule now, and the age and password it asks for.
//! - [`IDENTITY_INVITE_CHECK`]: what a code gives, before the form is sent: for an invite sent to
//!   a person (POA&M 316), what it says to them, and whether their address has an account already;
//!   its first check is kept as its opening.
//! - [`IDENTITY_SIGN_UP`]: the account, made and signed in.
//! - [`IDENTITY_INVITE_ACCEPT`]: an invite taken into the account signed in (the owner inviting
//!   their own address, or a customer by theirs): its plan, grant and offers on that account's space.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::HeaderMap,
    response::Response,
    routing::post,
};
use devagotchi_contracts::{BridgeError, Endpoint, HttpMethod};

use super::super::http::{AI, answer, answer_setting, audited, invalid, own, refused};
use super::super::model::{
    AccountMade, InviteCheck, InviteCheckIn, InviteTaken, SIGN_UP_PATH, SignUpAnswer, SignUpIn,
};
use super::super::service;
use crate::AppState;
use crate::identity::http::unavailable;

/// `identity_sign_up_get`.
pub const IDENTITY_SIGN_UP_GET: Endpoint = Endpoint {
    name: "identity_sign_up_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/sign-up",
    input: None,
    output: "SignUpAnswer",
    refusals: &["not_found", "not_from_this_hub", "issuer_unavailable"],
    ai: AI,
    gate: None,
};

/// `identity_invite_check`.
pub const IDENTITY_INVITE_CHECK: Endpoint = Endpoint {
    name: "identity_invite_check",
    method: HttpMethod::Post,
    path: "/api/v1/identity/sign-up/invite",
    input: Some("InviteCheckIn"),
    output: "InviteCheck",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_invite_accept`.
pub const IDENTITY_INVITE_ACCEPT: Endpoint = Endpoint {
    name: "identity_invite_accept",
    method: HttpMethod::Post,
    path: "/api/v1/identity/sign-up/invite/accept",
    input: Some("InviteCheckIn"),
    output: "InviteTaken",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "sign_in_required",
        "invite_invalid",
        "invite_for_another",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_sign_up`.
pub const IDENTITY_SIGN_UP: Endpoint = Endpoint {
    name: "identity_sign_up",
    method: HttpMethod::Post,
    path: "/api/v1/identity/sign-up",
    input: Some("SignUpIn"),
    output: "AccountMade",
    refusals: &[
        "invalid_username",
        "username_reserved",
        "username_taken",
        "invalid_email",
        "email_taken",
        "invalid_name",
        "too_young",
        "password_short",
        "password_weak",
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "sign_up_closed",
        "invite_invalid",
        "invite_for_another",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// [`IDENTITY_SIGN_UP_GET`].
pub async fn identity_sign_up_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let hub = match own(&state, &headers, false, SIGN_UP_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let mode = crate::commercial::tenancy::access::Admission::of(&state.hub.config).as_str();
    let fields = match hub.accounts().customer_fields(None).await {
        Ok(fields) => fields,
        Err(error) => return refused(&error, SIGN_UP_PATH),
    };
    answer(SignUpAnswer {
        mode: mode.to_string(),
        password_min: hub.accounts().password_min_length(),
        age: hub.accounts().age_for_plan(None),
        sign_in: "/auth/login".to_string(),
        fields,
    })
}

/// [`IDENTITY_INVITE_CHECK`].
pub async fn identity_invite_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<InviteCheckIn>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, SIGN_UP_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, SIGN_UP_PATH),
    };
    let accounts = hub.accounts();
    let invite =
        match crate::commercial::tenancy::invites::service::live(accounts, &input.code).await {
            Ok(Some(invite)) => invite,
            Ok(None) => {
                let fields = match accounts.customer_fields(None).await {
                    Ok(fields) => fields,
                    Err(error) => return refused(&error, SIGN_UP_PATH),
                };
                return answer(InviteCheck {
                    live: false,
                    plan_name: None,
                    age: accounts.age_for_plan(None),
                    fields,
                    cohort: None,
                    receives: None,
                    note: None,
                    offers: None,
                    email: None,
                    account: None,
                    yours: None,
                    address: None,
                    address_free: None,
                });
            }
            Err(error) => return refused(&error, SIGN_UP_PATH),
        };
    let site = accounts.site();
    let plan_name = invite.plan.as_ref().and_then(|id| {
        site.info
            .plans
            .iter()
            .find(|plan| &plan.id == id)
            .map(|plan| crate::site::Ctx::new(&site).plain(&plan.name))
    });
    // Whether the address it was sent to has an account, and whether the caller is it.
    let (account, yours) = match &invite.email {
        Some(email) => {
            let reached = match accounts.reset_target(email).await {
                Ok(reached) => reached,
                Err(error) => return refused(&error, SIGN_UP_PATH),
            };
            let me = hub.who(&headers).await.ok().flatten().map(|me| me.id);
            let yours = reached
                .as_ref()
                .is_some_and(|target| Some(&target.account) == me.as_ref());
            (Some(reached.is_some()), Some(yours))
        }
        None => (None, None),
    };
    let now = crate::engine::system::now_secs();
    if let Some(hash) = crate::commercial::tenancy::invites::service::kept(&input.code)
        && let Err(error) =
            crate::commercial::tenancy::invites::store::opened(accounts.store(), &hash, now).await
    {
        return refused(&error, SIGN_UP_PATH);
    }
    // The friendly address it proposes (POA&M 322): among what they receive while their space
    // would get it, else said taken.
    let address = match accounts.invite_address_now(&invite).await {
        Ok(address) => address,
        Err(error) => return refused(&error, SIGN_UP_PATH),
    };
    let promised = (address.as_ref())
        .filter(|(_, free)| *free)
        .map(|(url, _)| url.as_str());
    let message =
        crate::commercial::tenancy::invites::service::message(&site, &invite, "", 0, promised);
    let fields = match accounts.customer_fields(invite.plan.as_deref()).await {
        Ok(fields) => fields,
        Err(error) => return refused(&error, SIGN_UP_PATH),
    };
    answer(InviteCheck {
        live: true,
        plan_name,
        age: accounts.age_for_plan(invite.plan.as_deref()),
        fields,
        cohort: (!invite.cohort.is_empty()).then(|| invite.cohort.clone()),
        receives: Some(message.receives),
        note: Some(message.note),
        offers: Some(message.offers),
        email: invite.email.clone(),
        account,
        yours,
        address_free: address.as_ref().map(|(_, free)| *free),
        address: address.map(|(url, _)| url),
    })
}

/// [`IDENTITY_INVITE_ACCEPT`].
pub async fn identity_invite_accept(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<InviteCheckIn>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, SIGN_UP_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    // Who first: a caller signed in to no account is told so whatever it sent.
    let me = match hub.who(&headers).await {
        Ok(Some(me)) => me,
        Ok(None) => {
            return crate::identity::http::refuse(
                axum::http::StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in with the account this invite was sent to, then open it again.",
                "/auth/login",
            );
        }
        Err(()) => return unavailable(),
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, SIGN_UP_PATH),
    };
    let address = match hub.accounts().accept_invite(&me.id, &input.code).await {
        Ok((_, address)) => address,
        Err(error) => return refused(&error, SIGN_UP_PATH),
    };
    if let Err(refusal) = audited(&state, &me.id, "invite", "account.invite_taken").await {
        return refusal;
    }
    answer(InviteTaken {
        next: crate::ui::web::ROOT.to_string(),
        address,
    })
}

/// [`IDENTITY_SIGN_UP`].
pub async fn identity_sign_up(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<SignUpIn>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, SIGN_UP_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, SIGN_UP_PATH),
    };
    let next =
        crate::ui::web::safe_return_to(input.return_to.as_deref().unwrap_or(crate::ui::web::ROOT));
    let next = next.to_string();
    let person = service::person_of(input.person);
    let accounts = hub.accounts().clone();
    let invite = input.invite.clone();
    // A task of its own, so a dropped connection never leaves half an account; still the
    // request's, so its lines in the log keep its id.
    let done = tokio::spawn(crate::identity::accounts::sessions::carried(async move {
        let (made, address) = accounts.sign_up_person(&person, invite.as_deref()).await?;
        let waiting = accounts
            .account_access(&made.id)
            .await?
            .is_some_and(|access| access.waiting);
        Ok::<_, BridgeError>((made, waiting, person.username, address))
    }))
    .await;
    let (made, waiting, username, address) = match done {
        Ok(Ok(made)) => made,
        Ok(Err(error)) => return refused(&error, SIGN_UP_PATH),
        Err(_) => return unavailable(),
    };
    let via = if input.invite.is_some() {
        "invite"
    } else {
        "sign-up"
    };
    if let Err(refusal) = audited(&state, &made.id, via, "account.sign_up").await {
        return refusal;
    }
    hub.end_session(&headers).await;
    let cookies = match crate::identity::web::session::signed_in_as(&hub, &made).await {
        Ok(cookies) => cookies,
        Err(error) => return refused(&error, SIGN_UP_PATH),
    };
    answer_setting(
        AccountMade {
            username: username.trim().to_ascii_lowercase(),
            waiting,
            next,
            address,
        },
        &cookies,
    )
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            IDENTITY_SIGN_UP_GET.path,
            axum::routing::get(identity_sign_up_get).post(identity_sign_up),
        )
        .route(IDENTITY_INVITE_CHECK.path, post(identity_invite_check))
        .route(IDENTITY_INVITE_ACCEPT.path, post(identity_invite_accept))
}
