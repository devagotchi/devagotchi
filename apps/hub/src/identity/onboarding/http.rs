//! The first accounts' typed endpoints (`.ai/patterns/api.md`; ADR 0020, POA&M 87), listed in
//! identity's `ENDPOINTS` and mounted by identity's `routes()`:
//!
//! - [`IDENTITY_CLAIM_GET`], [`IDENTITY_CLAIM`]: the claim page. The code from the link and the
//!   built-in account's password claim the hub and sign the browser in as the built-in account.
//! - [`IDENTITY_MASTER_MAKE`]: then, signed in so, the person's own master account, which owns the
//!   hub: what staff need and no customer field; the browser is signed in as it and lands in Cloud
//!   Admin's setup guide (`CLAIMED_PATH`).
//! - [`IDENTITY_BUILTIN_GET`]: the built-in account and its sign-ins, for Cloud Admin.
//! - Sign-up (`signup/http.rs`), a fresh claim link by email (`claim_mail/http.rs`), the offer
//!   to make the same login elsewhere (`propagation/http.rs`) and the welcome page of a customer
//!   staff added (`welcome/http.rs`), which share this file's checks and answers.
//!
//! The changes come from this hub's own pages only; who is asking comes from the browser's session.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::model::{
    AccountMade, BuiltinAnswer, CLAIM_PATH, CLAIMED_PATH, ClaimAnswer, ClaimIn, ClaimState,
    OperatorIn,
};
use super::service;
use crate::AppState;
use crate::identity::accounts::builtin;
use crate::identity::http::{refuse, unavailable};
use crate::identity::profile::fields::model::AccountKind;
use crate::identity::web::passkeys::HubSignIn;
use crate::ops::audit::AuditEntry;

pub(super) const AI: Ai = Ai::PersonOnly(
    "sign-up and the claim: a person makes their own account and password, in their own browser",
);

/// What a person's fields may be refused for, each with its `next`.
pub(super) const PERSON_REFUSALS: [&str; 11] = [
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
];

/// `identity_claim_get`.
pub const IDENTITY_CLAIM_GET: Endpoint = Endpoint {
    name: "identity_claim_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/claim",
    input: None,
    output: "ClaimAnswer",
    refusals: &["not_found", "not_from_this_hub", "issuer_unavailable"],
    ai: AI,
    gate: None,
};

/// `identity_claim`.
pub const IDENTITY_CLAIM: Endpoint = Endpoint {
    name: "identity_claim",
    method: HttpMethod::Post,
    path: "/api/v1/identity/claim",
    input: Some("ClaimIn"),
    output: "ClaimAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "wrong_code",
        "claimed",
        "not_here",
        "password_short",
        "password_weak",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_master_make`.
pub const IDENTITY_MASTER_MAKE: Endpoint = Endpoint {
    name: "identity_master_make",
    method: HttpMethod::Post,
    path: "/api/v1/identity/master",
    input: Some("OperatorIn"),
    output: "AccountMade",
    refusals: &[
        "invalid_username",
        "username_reserved",
        "username_taken",
        "invalid_email",
        "email_taken",
        "invalid_name",
        "password_short",
        "password_weak",
        "not_found",
        "not_from_this_hub",
        "invalid_request",
        "sign_in_required",
        "not_builtin",
        "owner_exists",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_builtin_get`: the built-in account and its last sign-ins. `service:read`.
pub const IDENTITY_BUILTIN_GET: Endpoint = Endpoint {
    name: "identity_builtin_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/builtin",
    input: None,
    output: "BuiltinAnswer",
    refusals: &["not_found", "not_from_this_hub", "not_permitted"],
    ai: Ai::PersonOnly(
        "the hub's staff: the built-in account is watched by a person, in Cloud Admin",
    ),
    gate: None,
};

/// The hub's sign-in, for a request from its own pages (`changing`: a post, which must carry the
/// hub's own `Origin`).
pub(super) fn own(
    state: &AppState,
    headers: &HeaderMap,
    changing: bool,
    next: &str,
) -> Result<Arc<HubSignIn>, Response> {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    let foreign = site.is_some_and(|site| site != "same-origin")
        || changing && !crate::ui::web::from_this_hub(headers, &state.hub.config);
    if foreign {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages do that.",
            next,
        ));
    }
    state.passkeys.clone().ok_or_else(|| {
        refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no accounts of its own.",
            "/",
        )
    })
}

/// `body` with `cookies` set, kept by nothing.
pub(super) fn answer_setting(body: impl serde::Serialize, cookies: &[String]) -> Response {
    let mut response = ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response();
    for cookie in cookies {
        if let Ok(value) = HeaderValue::from_str(cookie) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    response
}

pub(super) fn answer(body: impl serde::Serialize) -> Response {
    answer_setting(body, &[])
}

pub(super) fn invalid(rejection: JsonRejection, next: &str) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &rejection.body_text(),
        next,
    )
}

/// A refusal the accounts gave, as the page reads it; the store failing as `unavailable`.
pub(super) fn refused(error: &BridgeError, next: &str) -> Response {
    let status = match error.code.as_str() {
        "username_taken" | "email_taken" | "claimed" | "owner_exists" | "no_owner_email" => {
            StatusCode::CONFLICT
        }
        "rate_limited" => StatusCode::TOO_MANY_REQUESTS,
        "wrong_code" | "sign_up_closed" | "not_here" => StatusCode::FORBIDDEN,
        code if PERSON_REFUSALS.contains(&code) || code == "invite_invalid" => {
            StatusCode::BAD_REQUEST
        }
        "invalid_account" => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_name",
                &error.message,
                next,
            );
        }
        _ => {
            tracing::error!(target: "hub", "onboarding: {}", error.message);
            return unavailable();
        }
    };
    refuse(status, &error.code, &error.message, next)
}

/// Record `tool` done by `subject` on the hub's audit chain: a refusal of the store is the
/// caller's to answer.
pub(super) async fn audited(
    state: &AppState,
    subject: &str,
    via: &str,
    tool: &str,
) -> Result<(), Response> {
    state
        .hub
        .audit
        .record(&AuditEntry {
            subject,
            via,
            tool,
            broker: "",
            operation_id: "",
            outcome: "ok",
        })
        .await
        .map(|_| ())
        .map_err(|error| {
            tracing::error!(target: "hub", "audit: {}", error.message);
            unavailable()
        })
}

/// Where the claim stands for this browser.
async fn claim_of(
    state: &AppState,
    hub: &HubSignIn,
    headers: &HeaderMap,
) -> Result<ClaimAnswer, Response> {
    let allowed = state.hub.config.claim_allowed();
    let claimable = hub.claimable().await.map_err(|()| unavailable())?;
    let who = hub.who(headers).await.map_err(|()| unavailable())?;
    let accounts = hub.accounts();
    let builtin = accounts
        .builtin_id()
        .await
        .map_err(|error| refused(&error, CLAIM_PATH))?;
    let has_master = !needs_master(accounts)
        .await
        .map_err(|error| refused(&error, CLAIM_PATH))?;
    let fields = accounts
        .fields_for(AccountKind::Staff, None)
        .await
        .map_err(|error| refused(&error, CLAIM_PATH))?;
    let state = service::claim_state(
        allowed,
        claimable,
        who.as_ref().map(|who| who.id.as_str()),
        builtin.as_deref(),
        has_master,
    );
    Ok(ClaimAnswer {
        state,
        password_min: accounts.password_min_length(),
        builtin_username: builtin::USERNAME.to_string(),
        next: crate::ui::web::ROOT.to_string(),
        mail: service::claim_mail(
            state,
            hub.config().live().owner_email.as_str(),
            hub.mail().available(),
            accounts.claim_minutes(),
        ),
        fields,
    })
}

/// Whether the hub's owner is missing, or made by the server with no sign-in yet: the master
/// account is still to be made.
async fn needs_master(accounts: &crate::identity::accounts::Accounts) -> Result<bool, BridgeError> {
    Ok(match accounts.owner().await? {
        None => true,
        Some(owner) => accounts
            .missing(&owner.id)
            .await?
            .is_some_and(|missing| missing.username && missing.email),
    })
}

/// [`IDENTITY_CLAIM_GET`].
pub async fn identity_claim_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let hub = match own(&state, &headers, false, CLAIM_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    match claim_of(&state, &hub, &headers).await {
        Ok(view) => answer(view),
        Err(refusal) => refusal,
    }
}

/// [`IDENTITY_CLAIM`].
pub async fn identity_claim(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ClaimIn>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, CLAIM_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, CLAIM_PATH),
    };
    if !state.hub.config.claim_allowed() {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_here",
            "This hub's owner was set when it was installed: it is not claimed in a browser.",
            "/auth/login",
        );
    }
    let accounts = hub.accounts().clone();
    // The claim and its audit row finish together even if the browser goes away.
    let done =
        tokio::spawn(async move { accounts.claim_builtin(&input.code, &input.password).await })
            .await;
    let made = match done {
        Ok(Ok(made)) => made,
        Ok(Err(error)) => return refused(&error, CLAIM_PATH),
        Err(_) => return unavailable(),
    };
    if let Err(refusal) = audited(&state, &made.id, "claim", "account.claim").await {
        return refusal;
    }
    if let Err(error) = hub.accounts().note_builtin_sign_in(&made.id, "claim").await {
        return refused(&error, CLAIM_PATH);
    }
    let fields = match hub.accounts().fields_for(AccountKind::Staff, None).await {
        Ok(fields) => fields,
        Err(error) => return refused(&error, CLAIM_PATH),
    };
    tracing::info!(target: "hub", "claimed; the built-in account is made, the master account is next");
    let cookies = match crate::identity::web::session::signed_in_as(&hub, &made).await {
        Ok(cookies) => cookies,
        Err(error) => return refused(&error, CLAIM_PATH),
    };
    answer_setting(
        ClaimAnswer {
            state: ClaimState::Master,
            password_min: hub.accounts().password_min_length(),
            builtin_username: builtin::USERNAME.to_string(),
            next: crate::ui::web::ROOT.to_string(),
            mail: None,
            fields,
        },
        &cookies,
    )
}

/// [`IDENTITY_MASTER_MAKE`].
pub async fn identity_master_make(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<OperatorIn>, JsonRejection>,
) -> Response {
    let hub = match own(&state, &headers, true, CLAIM_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    let who = match hub.who(&headers).await {
        Ok(Some(who)) => who,
        Ok(None) => {
            return refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in as the built-in account first: its username and the password you chose.",
                "/auth/login?return_to=%2Fclaim",
            );
        }
        Err(()) => return unavailable(),
    };
    match hub.accounts().is_builtin(&who.id).await {
        Ok(true) => {}
        Ok(false) => {
            return refuse(
                StatusCode::FORBIDDEN,
                "not_builtin",
                "Only the built-in account makes the master account, right after the claim.",
                "/",
            );
        }
        Err(error) => return refused(&error, CLAIM_PATH),
    }
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection, CLAIM_PATH),
    };
    let person = service::operator_of(input);
    let made = match hub.accounts().make_master(&person).await {
        Ok(made) => made,
        Err(error) => return refused(&error, CLAIM_PATH),
    };
    if let Err(refusal) = audited(&state, &made.id, "claim", "account.master").await {
        return refusal;
    }
    // The built-in account's session in this browser ends: the person goes on as themselves.
    hub.end_session(&headers).await;
    let cookies = match crate::identity::web::session::signed_in_as(&hub, &made).await {
        Ok(cookies) => cookies,
        Err(error) => return refused(&error, CLAIM_PATH),
    };
    answer_setting(
        AccountMade {
            username: person.username.trim().to_ascii_lowercase(),
            waiting: false,
            next: CLAIMED_PATH.to_string(),
            address: None,
        },
        &cookies,
    )
}

/// [`IDENTITY_BUILTIN_GET`].
pub async fn identity_builtin_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(refusal) = crate::identity::authz::http::allowed(
        &state,
        &headers,
        crate::identity::authz::model::Permission::ServiceRead,
    )
    .await
    {
        return refusal;
    }
    let Some(hub) = &state.passkeys else {
        return unavailable();
    };
    match hub.accounts().builtin_view(10).await {
        Ok(view) => answer(BuiltinAnswer {
            exists: view.is_some(),
            username: builtin::USERNAME.to_string(),
            created_at: view.as_ref().map(|view| view.created_at),
            sign_ins: view.map(|view| view.sign_ins).unwrap_or_default(),
            reset: "devagotchi hub builtin-password --state-dir … --config … --password-stdin"
                .to_string(),
        }),
        Err(error) => refused(&error, "/cloud"),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            IDENTITY_CLAIM_GET.path,
            get(identity_claim_get).post(identity_claim),
        )
        .route(IDENTITY_MASTER_MAKE.path, post(identity_master_make))
        .route(IDENTITY_BUILTIN_GET.path, get(identity_builtin_get))
        .merge(super::signup::http::routes())
        .merge(super::propagation::http::routes())
        .merge(super::reset::http::routes())
        .merge(super::claim_mail::http::routes())
        .merge(super::welcome::http::routes())
}
