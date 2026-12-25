//! Adding a customer's typed endpoints (`.ai/engine/patterns/api.md`, POA&M 325), listed with the
//! operator's (`tenancy::operator::http::ENDPOINTS`), one `tenancy` client: Cloud Admin ›
//! Customers › Add a customer. Each passes the one gate (`crate::identity::authz::http::allowed`), from the
//! hub's own pages, for staff holding `customers:manage`: [`TENANCY_CUSTOMER_FORM`] what the form
//! offers, [`TENANCY_CUSTOMER_MAKE`] the customer made, and from a customer's page
//! [`TENANCY_WELCOME_SEND`] their welcome again, a fresh link. The welcome is emailed to them when the hub
//! sends mail; otherwise, or when the mail server refuses, its link and whole message are answered
//! for staff to hand over. The link is answered this once and never logged.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::model::{
    ADD_PATH, CustomerForm, CustomerMade, CustomerMake, PlanFields, WELCOME_DAYS,
    WELCOME_DAYS_DEFAULT, WelcomeSend, WelcomeSent,
};
use super::service;
use crate::AppState;
use crate::commercial::tenancy::invites::model::InviteMessage;
use crate::identity::authz::http::{allowed, refuse};
use crate::identity::authz::model::Permission;
use crate::identity::onboarding::model::JOIN_PATH;
use crate::identity::web::passkeys::HubSignIn;

const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "invalid_email",
    "invalid_name",
    "email_taken",
    "invalid_invite",
    "invalid_address",
    "unknown_plan",
    "sign_up_closed",
];

/// What sending a welcome again answers with, each with its `next` (a customer's page).
const WELCOME_REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "invalid_invite",
    "unknown_tenant",
    "not_added_directly",
    "welcome_not_needed",
    "account_disabled",
];

const STAFF_ONLY: Ai = Ai::PersonOnly(
    "the hub's staff: who becomes a customer, and on what, is a person's to decide, in Cloud Admin",
);

/// `tenancy_customer_form`: what Customers › Add a customer offers. `customers:manage`.
pub const TENANCY_CUSTOMER_FORM: Endpoint = Endpoint {
    name: "tenancy_customer_form",
    method: HttpMethod::Get,
    path: "/api/v1/tenancy/customers",
    input: None,
    output: "CustomerForm",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// `tenancy_customer_make`: a customer added directly, their account and space made at once on
/// what the form chose, and their welcome link. `customers:manage`.
pub const TENANCY_CUSTOMER_MAKE: Endpoint = Endpoint {
    name: "tenancy_customer_make",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/customers",
    input: Some("CustomerMake"),
    output: "CustomerMade",
    refusals: REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

/// `tenancy_welcome_send`: a customer staff added who has not chosen a password yet gets their
/// welcome again, a fresh link that supersedes the old one. `customers:manage`.
pub const TENANCY_WELCOME_SEND: Endpoint = Endpoint {
    name: "tenancy_welcome_send",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/welcome",
    input: Some("WelcomeSend"),
    output: "WelcomeSent",
    refusals: WELCOME_REFUSALS,
    ai: STAFF_ONLY,
    gate: None,
};

fn answer(body: impl serde::Serialize) -> Response {
    (
        [(axum::http::header::CACHE_CONTROL, "no-store")],
        Json(body),
    )
        .into_response()
}

/// A refusal the invite or the accounts gave, as the page reads it; the store failing as
/// `unavailable`.
fn refused(error: &BridgeError) -> Response {
    let status = match error.code.as_str() {
        "invalid_request" | "invalid_email" | "invalid_name" | "invalid_invite"
        | "invalid_address" | "unknown_plan" => StatusCode::BAD_REQUEST,
        "email_taken" | "sign_up_closed" => StatusCode::CONFLICT,
        _ => {
            tracing::error!(target: "hub", "adding a customer: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    refuse(status, &error.code, &error.message, ADD_PATH)
}

/// [`TENANCY_CUSTOMER_FORM`].
pub async fn tenancy_customer_form(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(refusal) = allowed(&state, &headers, Permission::CustomersManage).await {
        return refusal;
    }
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let accounts = hub.accounts();
    let site = accounts.site();
    let plans = crate::commercial::tenancy::invites::service::plans(&site);
    // What each plan's customers are asked, so the form asks staff only that.
    let mut plan_fields = Vec::with_capacity(plans.len());
    for plan in &plans {
        match accounts.customer_fields(Some(&plan.id)).await {
            Ok(fields) => plan_fields.push(PlanFields {
                plan: plan.id.clone(),
                fields,
            }),
            Err(error) => return refused(&error),
        }
    }
    let fields = match accounts.customer_fields(None).await {
        Ok(fields) => fields,
        Err(error) => return refused(&error),
    };
    answer(CustomerForm {
        plans,
        note: site.info.early_access.invite.note.clone(),
        mail: hub.mail().available(),
        address_suffix: accounts.address_suffix().map(str::to_string),
        days: WELCOME_DAYS.to_vec(),
        days_default: WELCOME_DAYS_DEFAULT,
        fields,
        plan_fields,
    })
}

/// [`TENANCY_CUSTOMER_MAKE`].
pub async fn tenancy_customer_make(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<CustomerMake>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::CustomersManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &rejection.body_text(),
                ADD_PATH,
            );
        }
    };
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let make = match service::invite_of(&input) {
        Ok(make) => make,
        Err(error) => return refused(&error),
    };
    let accounts = hub.accounts().clone();
    let (first, last, by) = (input.first_name, input.last_name, me.id.clone());
    // A task of its own, so the customer, their space and their link are made whole even if the
    // browser goes away; still the request's, so its lines in the log keep its id.
    let done = tokio::spawn(crate::identity::accounts::sessions::carried(async move {
        accounts.provision(&make, &first, &last, &by).await
    }))
    .await;
    let made = match done {
        Ok(Ok(made)) => made,
        Ok(Err(error)) => return refused(&error),
        Err(_) => return crate::ui::web::routes::unavailable(),
    };
    // The page on the name the app answers on (ADR 0011); the token after `#` reaches no log.
    let base = state.hub.config.app_url();
    let link = format!("{}{JOIN_PATH}#{}", base.trim_end_matches('/'), made.token);
    let given = (made.address.as_ref()).filter(|address| address.given);
    let address = given.and_then(|address| address.answers.as_deref());
    let site = hub.accounts().site();
    let message = service::welcome(&site, &made.invite, &link, input.days, address);
    let (mailed, email_error) = deliver(hub, &made.invite.id, &message, &me.id).await;
    answer(CustomerMade {
        account: made.account.id,
        tenant: made.account.tenant,
        name: made.account.name,
        email: message.to.clone().unwrap_or_default(),
        invite: made.invite.id,
        link,
        expires_at: made.expires_at,
        mailed,
        email_error,
        message,
        address: made.address,
    })
}

/// Email `message` to its person when the hub sends mail, else leave it for staff to hand over,
/// and keep how it went on invite `invite` (`email` or `link`), by `by`: whether it was emailed,
/// and why not when the mail server refused. The customer is made by now and the link is their
/// way in, so a failure to keep how it went is logged and the link is still answered.
pub(in crate::commercial::tenancy::console) async fn deliver(
    hub: &HubSignIn,
    invite: &str,
    message: &InviteMessage,
    by: &str,
) -> (bool, Option<String>) {
    let mail = hub.mail();
    let (mailed, refused) = match (&message.to, mail.available()) {
        (Some(to), true) => {
            let purpose = crate::clients::notify::mail::model::Purpose::Invite;
            match mail
                .send(purpose, to, &message.subject, &message.body)
                .await
            {
                Ok(_) => (true, None),
                Err(error) => {
                    tracing::warn!(target: "hub", "a welcome was not emailed: {error}");
                    (false, Some(error.to_string()))
                }
            }
        }
        _ => (false, None),
    };
    let via = if mailed { "email" } else { "link" };
    let now = crate::engine::system::now_secs();
    let store = hub.accounts().store();
    if let Err(error) =
        crate::commercial::tenancy::invites::store::sent(store, invite, via, by, now).await
    {
        tracing::error!(target: "hub", "how a welcome went out was not kept: {}", error.message);
    }
    (mailed, refused)
}

/// [`TENANCY_WELCOME_SEND`].
pub async fn tenancy_welcome_send(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<WelcomeSend>, JsonRejection>,
) -> Response {
    use crate::commercial::tenancy::console::customer::model::CUSTOMER_PATH;
    let me = match allowed(&state, &headers, Permission::CustomersManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let refused = |status: StatusCode, error: &BridgeError| {
        refuse(status, &error.code, &error.message, CUSTOMER_PATH)
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => {
            let error = BridgeError::new("invalid_request", rejection.body_text());
            return refused(StatusCode::BAD_REQUEST, &error);
        }
    };
    if !WELCOME_DAYS.contains(&input.days) {
        let why = format!("a welcome link works for {WELCOME_DAYS:?} days");
        return refused(
            StatusCode::BAD_REQUEST,
            &BridgeError::new("invalid_invite", why),
        );
    }
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let accounts = hub.accounts();
    let view = match accounts.tenant_view(&input.tenant).await {
        Ok(Some(view)) => view,
        Ok(None) => {
            let error = BridgeError::new("unknown_tenant", "no customer has that space here");
            return refused(StatusCode::NOT_FOUND, &error);
        }
        Err(_) => return crate::ui::web::routes::unavailable(),
    };
    let Some(account) = view.accounts.first() else {
        let error = BridgeError::new("not_added_directly", "this space has no account to welcome");
        return refused(StatusCode::CONFLICT, &error);
    };
    let again = match accounts.welcome_again(account, input.days, &me.id).await {
        Ok(again) => again,
        Err(error) => {
            let status = match error.code.as_str() {
                "not_added_directly" | "welcome_not_needed" | "account_disabled" => {
                    StatusCode::CONFLICT
                }
                "unknown_account" => StatusCode::NOT_FOUND,
                _ => {
                    tracing::error!(target: "hub", "a welcome again: {}", error.message);
                    return crate::ui::web::routes::unavailable();
                }
            };
            return refused(status, &error);
        }
    };
    // The page on the name the app answers on (ADR 0011); the token after `#` reaches no log.
    let base = state.hub.config.app_url();
    let link = format!("{}{JOIN_PATH}#{}", base.trim_end_matches('/'), again.token);
    let public = &state.hub.config.public_url;
    let address = (view.hosts.iter())
        .find(|(_, kind)| *kind == crate::commercial::tenancy::hosts::HostKind::Username)
        .map(|(host, _)| crate::commercial::tenancy::hosts::http::base_url(host, public));
    let site = accounts.site();
    let message = service::welcome(&site, &again.invite, &link, input.days, address.as_deref());
    let (mailed, email_error) = deliver(hub, &again.invite.id, &message, &me.id).await;
    answer(WelcomeSent {
        tenant: view.tenant,
        email: message.to.clone().unwrap_or_default(),
        link,
        expires_at: again.expires_at,
        mailed,
        email_error,
        message,
    })
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            TENANCY_CUSTOMER_FORM.path,
            get(tenancy_customer_form).post(tenancy_customer_make),
        )
        .route(TENANCY_WELCOME_SEND.path, post(tenancy_welcome_send))
}
