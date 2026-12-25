//! The records' typed endpoints, for Cloud Admin › Settings › Email, listed with notify's:
//!
//! - [`NOTIFY_MAIL_RECORDS_GET`]: the records the sending domain needs for the provider in use, as
//!   DNS answers them (`service:read`).
//! - [`NOTIFY_MAIL_RECORDS_SET`]: those the hub can set, set through the DNS provider in use
//!   (`service:manage`, as every DNS change is, `dns_fix`), each on the home tenant's chain.
//!
//! Who asks, the origin and the refusals' shape are mail's (`super::super::http`).

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::get,
};
use devagotchi_contracts::{Endpoint, HttpMethod};

use super::model::{MailRecordsSet, MailRecordsSetAnswer};
use super::service::{self as records, Reach};
use crate::AppState;
use crate::clients::notify::mail::http::{
    OPERATOR, READ, answer_with, audited, not_found, person, refuse, refused, unavailable,
};
use crate::clients::notify::mail::model::EMAIL_PATH;
use crate::identity::Subject;
use crate::identity::authz::http::can;
use crate::identity::authz::model::Permission;
use crate::ops::providers::model::PROVIDERS_PATH;

/// `notify_mail_records_get`: the records the sending domain needs.
pub const NOTIFY_MAIL_RECORDS_GET: Endpoint = Endpoint {
    name: "notify_mail_records_get",
    method: HttpMethod::Get,
    path: "/api/v1/notify/mail/records",
    input: None,
    output: "MailRecordsAnswer",
    refusals: READ,
    ai: OPERATOR,
    gate: None,
};

/// `notify_mail_records_set`: set them through the DNS provider in use.
pub const NOTIFY_MAIL_RECORDS_SET: Endpoint = Endpoint {
    name: "notify_mail_records_set",
    method: HttpMethod::Post,
    path: "/api/v1/notify/mail/records",
    input: Some("MailRecordsSet"),
    output: "MailRecordsSetAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "issuer_unavailable",
        "invalid_request",
        "mail_no_sender",
        "unknown_record",
        "not_settable",
        "dns_no_provider",
        "dns_not_supported",
        "dns_no_zone",
        "dns_failed",
    ],
    ai: OPERATOR,
    gate: None,
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(
        NOTIFY_MAIL_RECORDS_GET.path,
        get(records_get).post(records_set),
    )
}

/// How the records are reached for `subject`.
fn reach<'a>(
    state: &'a AppState,
    mail: &'a crate::clients::notify::mail::service::Mail,
    providers: &'a crate::ops::providers::service::Providers,
    resolver: &'a crate::commercial::tenancy::address::lookup::service::Resolver,
    subject: &Subject,
) -> Reach<'a> {
    Reach {
        mail,
        providers,
        resolver,
        untried: crate::ops::flags::http::on(
            state,
            crate::deployment::dns::model::UNTRIED_ADAPTERS.key,
            Some(subject),
        ),
        may_set: can(state, &subject.id, Permission::ServiceManage),
        base: state.hub.dns.base(),
    }
}

async fn records_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let subject = match person(&state, &headers, Permission::ServiceRead, false).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let (Some(hub), Some(providers)) = (state.passkeys.clone(), state.hub.providers.clone()) else {
        return not_found();
    };
    let mail = hub.mail().clone();
    let resolver = state.hub.domains.resolver();
    match records::read(&reach(&state, &mail, &providers, &resolver, &subject)).await {
        Ok((answer, _)) => answer_with(answer),
        Err(error) => unavailable(&error),
    }
}

async fn records_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<MailRecordsSet>, JsonRejection>,
) -> Response {
    let subject = match person(&state, &headers, Permission::ServiceManage, true).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => {
            return refused(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &format!("Not a MailRecordsSet: {}", rejection.body_text()),
            );
        }
    };
    let (Some(hub), Some(providers)) = (state.passkeys.clone(), state.hub.providers.clone()) else {
        return not_found();
    };
    let mail = hub.mail().clone();
    let resolver = state.hub.domains.resolver();
    let reach = reach(&state, &mail, &providers, &resolver, &subject);
    match records::set(&reach, hub.accounts(), &subject.id, &input.keys).await {
        Ok((changed, answer)) => {
            if let Err(refusal) =
                audited(&state, &subject.id, NOTIFY_MAIL_RECORDS_SET.audit_name()).await
            {
                return refusal;
            }
            answer_with(MailRecordsSetAnswer { changed, answer })
        }
        Err(error) => {
            let (status, next) = match error.code.as_str() {
                "invalid_request" | "unknown_record" | "not_settable" | "mail_no_sender" => {
                    (StatusCode::BAD_REQUEST, EMAIL_PATH)
                }
                "dns_no_provider" | "dns_not_supported" | "dns_no_zone" => {
                    (StatusCode::CONFLICT, PROVIDERS_PATH)
                }
                "dns_failed" => (StatusCode::BAD_GATEWAY, EMAIL_PATH),
                _ => return unavailable(&error),
            };
            refuse(status, &error.code, &error.message, next)
        }
    }
}
