//! The operator console's typed endpoints (`.ai/patterns/api.md`, increment 377): what it shows
//! ([`TENANCY_CONSOLE_GET`]) and its changes: letting customers in, their plans, who may sign up
//! and one-time staff links. Each checks its permission through the authz gate
//! (`crate::identity::authz::http::allowed`): staff whose roles do not include it are refused
//! `not_permitted`; anyone else gets `not_found`, as the operator's pages answer. Who holds which
//! role, and taking one away, are the staff screen's (`crate::identity::authz::staff`). They are listed with the operator's
//! (`tenancy::operator::http::ENDPOINTS`), one `tenancy` client.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{
    AdmitIn, ConsoleAnswer, CustomerRow, PlanChoice, PlanSet, RoleLinkIn, RoleLinkMade,
};
use super::service;
use crate::identity::authz::http::{allowed, can};
use crate::identity::authz::model::Permission;
use crate::{AppState, identity::Subject, identity::accounts::roles::Role};

/// What the console's endpoints answer with, each with its `next`.
const CONSOLE_REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "invalid_request",
    "not_permitted",
    "unknown_plan",
    "unknown_tenant",
    "invalid_grant",
];

/// Why only a person calls the console's endpoints.
const STAFF_ONLY: &str =
    "the hub's staff: running the hosted service is a person's, on the operator console";

/// `tenancy_console_get`: everything the operator console shows. The hub's staff only.
pub const TENANCY_CONSOLE_GET: Endpoint = Endpoint {
    name: "tenancy_console_get",
    method: HttpMethod::Get,
    path: "/api/v1/tenancy/console",
    input: None,
    output: "ConsoleAnswer",
    refusals: CONSOLE_REFUSALS,
    ai: Ai::PersonOnly(STAFF_ONLY),
    gate: None,
};

/// `tenancy_admit`: let waiting customers in, on a plan. An operator only.
pub const TENANCY_ADMIT: Endpoint = Endpoint {
    name: "tenancy_admit",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/admit",
    input: Some("AdmitIn"),
    output: "ConsoleAnswer",
    refusals: CONSOLE_REFUSALS,
    ai: Ai::PersonOnly(STAFF_ONLY),
    gate: None,
};

/// `tenancy_plan_set`: put a customer on a plan, standard, comped or paid. An operator only.
pub const TENANCY_PLAN_SET: Endpoint = Endpoint {
    name: "tenancy_plan_set",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/plan",
    input: Some("PlanSet"),
    output: "ConsoleAnswer",
    refusals: CONSOLE_REFUSALS,
    ai: Ai::PersonOnly(STAFF_ONLY),
    gate: None,
};

/// `tenancy_sign_up_set`: who gets in, open, early access, invite only or nobody: the flag
/// `tenancy.sign_up`, through settings' save path. `service:manage`.
pub const TENANCY_SIGN_UP_SET: Endpoint = Endpoint {
    name: "tenancy_sign_up_set",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/sign-up",
    input: Some("SignUpSet"),
    output: "ConsoleAnswer",
    refusals: CONSOLE_REFUSALS,
    ai: Ai::PersonOnly(STAFF_ONLY),
    gate: None,
};

/// `tenancy_role_link_make`: a one-time link that gives a staff role. An operator only.
pub const TENANCY_ROLE_LINK_MAKE: Endpoint = Endpoint {
    name: "tenancy_role_link_make",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/role-link",
    input: Some("RoleLinkIn"),
    output: "RoleLinkMade",
    refusals: CONSOLE_REFUSALS,
    ai: Ai::PersonOnly(STAFF_ONLY),
    gate: None,
};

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

/// The console's address in the UI.
const CONSOLE_PATH: &str = "/cloud/customers/accounts";

/// A step the store refused, or the store failing.
pub(crate) fn refused_by_store(error: &devagotchi_contracts::BridgeError) -> Response {
    match error.code.as_str() {
        "unknown_plan" | "unknown_tenant" | "invalid_grant" | "invalid_link" => refuse(
            StatusCode::BAD_REQUEST,
            &error.code,
            &error.message,
            CONSOLE_PATH,
        ),
        _ => {
            tracing::error!(target: "hub", "console: {}", error.message);
            crate::ui::web::routes::unavailable()
        }
    }
}

pub(crate) fn invalid(rejection: JsonRejection) -> Response {
    refuse(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        &rejection.body_text(),
        CONSOLE_PATH,
    )
}

/// Everything the console shows, as `me` sees it.
pub(crate) async fn console_of(
    state: &AppState,
    me: &Subject,
) -> Result<ConsoleAnswer, devagotchi_contracts::BridgeError> {
    let hub = state.passkeys.as_ref().ok_or_else(|| {
        devagotchi_contracts::BridgeError::new("unavailable", "this hub has no accounts")
    })?;
    let accounts = hub.accounts();
    const MOST: u32 = 1000;
    let waiting = accounts
        .tenant_views(crate::commercial::tenancy::access::WAITING, MOST)
        .await?;
    let admitted = accounts
        .tenant_views(crate::commercial::tenancy::access::ADMITTED, MOST)
        .await?;
    let can_change = can(state, &me.id, Permission::CustomersManage);
    // Who each person is goes only to staff who may read customers: the console also answers a
    // change of the sign-up rule, which `service:manage` alone may make.
    let can_read = can(state, &me.id, Permission::CustomersRead);
    let customers: Vec<CustomerRow> = waiting
        .iter()
        .chain(admitted.iter())
        .map(|view| service::customer_row(view, can_change, can_read))
        .collect();
    let site = crate::ui::web::pages::site();
    let plans = site
        .info
        .plans
        .iter()
        .map(|plan| PlanChoice {
            id: plan.id.clone(),
            name: crate::site::Ctx::new(&site).plain(&plan.name),
            default: plan.default,
        })
        .collect();
    Ok(ConsoleAnswer {
        can_change,
        sign_up: crate::commercial::tenancy::access::Admission::of(&state.hub.config)
            .as_str()
            .into(),
        customers,
        plans,
    })
}

/// Answer with the console as `me` now sees it.
async fn console(state: &AppState, me: &Subject) -> Response {
    match console_of(state, me).await {
        Ok(view) => answer(view),
        Err(error) => refused_by_store(&error),
    }
}

/// [`TENANCY_CONSOLE_GET`].
pub async fn tenancy_console_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match allowed(&state, &headers, Permission::CustomersRead).await {
        Ok(me) => console(&state, &me).await,
        Err(refusal) => refusal,
    }
}

/// [`TENANCY_ADMIT`].
pub async fn tenancy_admit(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<AdmitIn>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::CustomersManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection),
    };
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    if !input.tenants.is_empty()
        && let Err(error) = hub
            .accounts()
            .admit(&input.tenants, input.plan.as_deref(), &me.id)
            .await
    {
        return refused_by_store(&error);
    }
    console(&state, &me).await
}

/// [`TENANCY_SIGN_UP_SET`].
pub async fn tenancy_sign_up_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<super::model::SignUpSet>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::ServiceManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection),
    };
    if state.passkeys.is_none() {
        return crate::ui::web::routes::unavailable();
    }
    use crate::commercial::tenancy::access::{Admission, model::SIGN_UP};
    let Some(rule) = Admission::from_word(&input.mode) else {
        return refused_by_store(&devagotchi_contracts::BridgeError::new(
            "invalid_grant",
            "who gets in is none, closed, early_access or open",
        ));
    };
    // The flag `tenancy.sign_up` for everyone, through settings' one save path (on the chain).
    let rules = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Text(rule.value().into()),
    }];
    if let Err(refused) =
        crate::ops::settings::service::save_flag(&state, &me.id, SIGN_UP.key, &rules).await
    {
        let error = match refused {
            crate::ops::flags::service::Refused::Store(error) => error,
            crate::ops::flags::service::Refused::Unknown(why)
            | crate::ops::flags::service::Refused::Invalid(why) => {
                devagotchi_contracts::BridgeError::new("invalid_grant", why)
            }
        };
        return refused_by_store(&error);
    }
    console(&state, &me).await
}

/// [`TENANCY_PLAN_SET`].
pub async fn tenancy_plan_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<PlanSet>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::CustomersManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection),
    };
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    let tenant = input.tenant.clone();
    let grant = match crate::commercial::tenancy::web::grant::grant_from(input) {
        Ok(grant) => grant,
        Err(error) => return refused_by_store(&error),
    };
    match hub.accounts().set_grant(&tenant, &grant, &me.id).await {
        Ok(()) => console(&state, &me).await,
        Err(error) => refused_by_store(&error),
    }
}

/// [`TENANCY_ROLE_LINK_MAKE`].
pub async fn tenancy_role_link_make(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<RoleLinkIn>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::StaffManage).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => return invalid(rejection),
    };
    let Some(role) = Role::parse(&input.role) else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "A role is operator or staff.",
            CONSOLE_PATH,
        );
    };
    let Some(hub) = &state.passkeys else {
        return crate::ui::web::routes::unavailable();
    };
    match hub.accounts().issue_role_link(role, &me.id).await {
        Ok(token) => answer(RoleLinkMade {
            link: format!(
                "{}/account/role#{token}",
                state.hub.config.public_url.trim_end_matches('/')
            ),
            role: role.as_str().to_string(),
            minutes: crate::identity::accounts::LINK_TTL_SECS / 60,
        }),
        Err(error) => refused_by_store(&error),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(TENANCY_CONSOLE_GET.path, get(tenancy_console_get))
        .route(TENANCY_ADMIT.path, post(tenancy_admit))
        .route(TENANCY_PLAN_SET.path, post(tenancy_plan_set))
        .route(TENANCY_SIGN_UP_SET.path, post(tenancy_sign_up_set))
        .route(TENANCY_ROLE_LINK_MAKE.path, post(tenancy_role_link_make))
}
