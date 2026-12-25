//! Authz over HTTP: the one gate every Cloud Admin endpoint passes ([`allowed`], [`can`],
//! [`holds`], [`on_staff`]; platform-foundations R3), and [`ENDPOINTS`], the typed endpoints of
//! the roles screen (`roles/http.rs`) and the staff screen (`staff/http.rs`; R4).
//!
//! The gate answers by permission alone. Someone who holds none (a customer, signed in or not) is
//! answered `not_found`, as an unknown path is, so Cloud Admin is not seen to exist; staff whose
//! roles lack the permission are told which one, and nothing changes. The owner holds every
//! permission. Each change is on the home tenant's chain (`service.rs`).

use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::rejection::JsonRejection,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};
use serde_json::json;

use super::model::Permission;
use super::service::Authz;
use crate::AppState;
use crate::identity::Subject;

/// Why only a person calls the roles and staff endpoints: who runs the service is a person's to decide, on its pages.
const PEOPLE: Ai =
    Ai::PersonOnly("staff and roles: who may run the service is decided by a person, on its pages");

const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
    "unknown_role",
    "unknown_account",
    "unknown_permission",
    "not_offered",
    "invalid_role",
    "invalid_grant",
    "role_exists",
    "role_held",
    "builtin_role",
    "beyond_your_permissions",
];

/// The roles screen and the staff screen in the UI.
pub const ROLES_PATH: &str = "/cloud/customers/roles";
pub const STAFF_PATH: &str = "/cloud/customers/staff";

/// An endpoint of the roles or staff screen: a person's only, with the same refusals.
pub(super) const fn endpoint(
    name: &'static str,
    method: HttpMethod,
    path: &'static str,
    input: Option<&'static str>,
    output: &'static str,
) -> Endpoint {
    Endpoint {
        name,
        method,
        path,
        input,
        output,
        refusals: REFUSALS,
        ai: PEOPLE,
        gate: None,
    }
}

pub const ENDPOINTS: &[Endpoint] = &[
    super::roles::http::AUTHZ_ROLES_GET,
    super::roles::http::AUTHZ_ROLE_MAKE,
    super::roles::http::AUTHZ_ROLE_EDIT,
    super::roles::http::AUTHZ_ROLE_DELETE,
    super::staff::http::AUTHZ_STAFF_GET,
    super::staff::http::AUTHZ_GRANT,
    super::staff::http::AUTHZ_REVOKE,
];

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
pub(crate) fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

pub(super) fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// Whether `account` may do `permission` now: the owner always, anyone else through the roles it
/// holds (`Authz::can`).
pub(crate) fn can(state: &AppState, account: &str, permission: Permission) -> bool {
    state.hub.config.is_owner(account)
        || state
            .passkeys
            .as_ref()
            .is_some_and(|hub| hub.accounts().authz().can(false, account, permission))
}

/// Every permission `account` holds now.
pub(crate) fn holds(state: &AppState, account: &str) -> BTreeSet<Permission> {
    Permission::ALL
        .into_iter()
        .filter(|&permission| can(state, account, permission))
        .collect()
}

/// A signed-in person on this hosted hub's staff, holding a permission
/// ([`on_staff`]): what may see the operator page. What each may do there is its
/// permissions' to say.
pub(crate) async fn staff(state: &AppState, headers: &HeaderMap) -> Option<Subject> {
    if !state.hub.config.hosting().is_hosted() {
        return None;
    }
    let hub = state.passkeys.as_ref()?;
    // The panel's own session (ADR 0011), never the same person's session as a customer.
    let subject = hub.staff_who(headers).await.ok().flatten()?;
    on_staff(state, &subject.id).then_some(subject)
}

/// Who runs this hub, behind a request to one of the panel's endpoints: on a hosted hub a staff
/// member by the panel's own session (its own cookie, ADR 0011), else (a hub with one owner) the
/// person by their session. A customer's session is theirs, so the panel answers them as it
/// answers anyone not on the staff (with nothing); `Who::SignedOut` when there is no session, or a
/// staff member's session as a customer alone: they sign in again for the panel. Who is on the
/// staff is a permission question ([`on_staff`]).
pub(crate) async fn runner(state: &AppState, headers: &HeaderMap) -> crate::web::routes::Who {
    use crate::web::routes::Who;
    if !state.hub.config.hosting().keeps_staff_sessions() {
        return crate::web::routes::who(state, headers).await;
    }
    let Some(hub) = state.passkeys.as_ref() else {
        return Who::NotSetUp;
    };
    match hub.staff_who(headers).await {
        Ok(Some(subject)) => Who::Person(subject),
        Ok(None) => match hub.who(headers).await {
            Ok(Some(subject)) if !on_staff(state, &subject.id) => Who::Person(subject),
            Ok(_) => Who::SignedOut,
            Err(()) => Who::Unavailable,
        },
        Err(()) => Who::Unavailable,
    }
}

/// The staff member behind a change that needs `permission`: they go on; other staff are told
/// only an operator can change it; anyone else gets the empty 404 an unknown path gets.
pub(crate) async fn acting(
    state: &AppState,
    headers: &HeaderMap,
    permission: Permission,
) -> Result<Subject, Response> {
    let Some(subject) = staff(state, headers).await else {
        return Err(StatusCode::NOT_FOUND.into_response());
    };
    if can(state, &subject.id, permission) {
        Ok(subject)
    } else {
        let site = crate::web::pages::site();
        Err(crate::web::pages::message(
            StatusCode::FORBIDDEN,
            &site.messages.operator.title,
            &site.messages.roles.needs_operator,
            Some(("/operator", &site.messages.operator.title)),
        ))
    }
}

/// Whether `account` is on this hosted hub's staff: it holds a permission (the owner holds them
/// all). Cloud Admin shows itself to them alone; each page asks its own permission again.
pub(crate) fn on_staff(state: &AppState, account: &str) -> bool {
    let config = &state.hub.config;
    state.passkeys.as_ref().map_or(
        config.hosting().is_hosted() && config.is_owner(account),
        |hub| {
            hub.accounts().authz().on_staff(
                config.hosting().is_hosted(),
                config.is_owner(account),
                account,
            )
        },
    )
}

/// Whether a request came from this hub's own pages: a browser says so in `Sec-Fetch-Site`,
/// and a post carries the hub's own `Origin`.
pub(crate) fn from_here(state: &AppState, headers: &HeaderMap) -> bool {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        .is_none_or(|site| site == "same-origin");
    let origin = headers.get(header::ORIGIN).is_none()
        || crate::agenticff::web::approvals::same_origin(headers, &state.hub.config);
    site && origin
}

/// The staff member behind a Cloud Admin request who may do `permission`, or its refusal:
/// `not_from_this_hub` from another site, `not_found` for anyone not on the staff, and
/// `not_permitted`, naming the permission, for staff whose roles lack it.
pub(crate) async fn allowed(
    state: &AppState,
    headers: &HeaderMap,
    permission: Permission,
) -> Result<Subject, Response> {
    if !from_here(state, headers) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages change it.",
            "/cloud",
        ));
    }
    let Some(subject) = staff(state, headers).await else {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "Nothing here.",
            "/",
        ));
    };
    if can(state, &subject.id, permission) {
        Ok(subject)
    } else {
        Err(refuse(
            StatusCode::FORBIDDEN,
            "not_permitted",
            &format!(
                "Your role does not include {}. Nothing was changed.",
                permission.as_str()
            ),
            "/cloud",
        ))
    }
}

/// A step the service refused, or the store failing.
pub(super) fn refused(error: &BridgeError, next: &str) -> Response {
    let status = match error.code.as_str() {
        "unknown_role" | "unknown_account" | "unknown_permission" | "not_offered"
        | "invalid_role" | "invalid_grant" | "builtin_role" => StatusCode::BAD_REQUEST,
        "role_exists" | "role_held" => StatusCode::CONFLICT,
        "beyond_your_permissions" => StatusCode::FORBIDDEN,
        _ => {
            tracing::error!(target: "hub", code = %error.code, "authz: {}", error.message);
            return crate::web::routes::unavailable();
        }
    };
    refuse(status, &error.code, &error.message, next)
}

pub(super) fn invalid(rejection: JsonRejection, next: &str) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &rejection.body_text(),
        next,
    )
}

pub(super) fn names(permissions: &BTreeSet<Permission>) -> Vec<String> {
    Permission::ALL
        .into_iter()
        .filter(|permission| permissions.contains(permission))
        .map(|permission| permission.as_str().to_string())
        .collect()
}

/// The person behind a change that needs `permission`, their body and the roles they change,
/// or the refusal.
pub(super) async fn changing<'a, T>(
    state: &'a AppState,
    headers: &HeaderMap,
    permission: Permission,
    input: Result<Json<T>, JsonRejection>,
    next: &str,
) -> Result<(Subject, T, &'a Authz), Response> {
    let me = allowed(state, headers, permission).await?;
    let Json(input) = input.map_err(|rejection| invalid(rejection, next))?;
    let Some(hub) = &state.passkeys else {
        return Err(crate::web::routes::unavailable());
    };
    Ok((me, input, hub.accounts().authz()))
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .merge(super::roles::http::routes())
        .merge(super::staff::http::routes())
}
