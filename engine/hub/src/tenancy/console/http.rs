//! The operator console's typed endpoints (`.ai/patterns/api.md`, increment 377): what it shows
//! ([`TENANCY_CONSOLE_GET`]) and its changes: letting customers in, their plans, who may sign up
//! and staff roles. Each checks its permission (`crate::authz`, [`allowed`]): staff whose roles
//! do not include it are refused `not_permitted`; anyone else gets `not_found`, as the
//! operator's pages answer. They are listed with the operator's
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
    RoleRemoveIn, StaffRow,
};
use super::service;
use crate::authz::model::Permission;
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
};

/// `tenancy_sign_up_set`: who gets in, open or early access, saved in Postgres. An operator
/// only.
pub const TENANCY_SIGN_UP_SET: Endpoint = Endpoint {
    name: "tenancy_sign_up_set",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/sign-up",
    input: Some("SignUpSet"),
    output: "ConsoleAnswer",
    refusals: CONSOLE_REFUSALS,
    ai: Ai::PersonOnly(STAFF_ONLY),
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
};

/// `tenancy_role_remove`: take a staff role from an account. An operator only.
pub const TENANCY_ROLE_REMOVE: Endpoint = Endpoint {
    name: "tenancy_role_remove",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/role-remove",
    input: Some("RoleRemoveIn"),
    output: "ConsoleAnswer",
    refusals: CONSOLE_REFUSALS,
    ai: Ai::PersonOnly(STAFF_ONLY),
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

/// The staff member behind a console request, or its refusal.
pub(crate) async fn staff_of(state: &AppState, headers: &HeaderMap) -> Result<Subject, Response> {
    if !from_here(state, headers) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages change it.",
            CONSOLE_PATH,
        ));
    }
    crate::tenancy::web::roles::staff(state, headers)
        .await
        .ok_or_else(|| refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.", "/"))
}

/// Whether `who` may do `permission`: an operator (the owner, or an account holding Admin)
/// always; other staff through the roles they hold (`crate::authz`).
pub(crate) fn can(state: &AppState, who: &Subject, permission: Permission) -> bool {
    state.hub.config.is_operator(&who.id)
        || state
            .passkeys
            .as_ref()
            .is_some_and(|hub| hub.accounts().authz().can(false, &who.id, permission))
}

/// The staff member behind a Cloud Admin request who may do `permission`, or its refusal: staff
/// whose roles do not include it are told so and nothing changes; anyone else gets the empty
/// `not_found` ([`staff_of`]).
pub(crate) async fn allowed(
    state: &AppState,
    headers: &HeaderMap,
    permission: Permission,
) -> Result<Subject, Response> {
    let subject = staff_of(state, headers).await?;
    if can(state, &subject, permission) {
        Ok(subject)
    } else {
        Err(refuse(
            StatusCode::FORBIDDEN,
            "not_permitted",
            &format!(
                "Your role does not include {}. Nothing was changed.",
                permission.as_str()
            ),
            CONSOLE_PATH,
        ))
    }
}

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
            eprintln!("devagotchi hub: console: {}", error.message);
            crate::web::routes::unavailable()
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
        .tenant_views(crate::tenancy::access::WAITING, MOST)
        .await?;
    let admitted = accounts
        .tenant_views(crate::tenancy::access::ADMITTED, MOST)
        .await?;
    let can_change = can(state, me, Permission::CustomersManage);
    let customers: Vec<CustomerRow> = waiting
        .iter()
        .chain(admitted.iter())
        .map(|view| service::customer_row(view, can_change))
        .collect();
    let mut staff = Vec::new();
    // Who runs the service, for those whose roles may see it.
    let holders = if can(state, me, Permission::StaffRead) {
        accounts.role_holders().await?
    } else {
        Vec::new()
    };
    for holder in holders {
        let name_of = |id: &str| {
            let id = id.to_string();
            async move {
                match accounts.get(&id).await {
                    Ok(Some(account)) if !account.name.is_empty() => account.name,
                    _ => id,
                }
            }
        };
        let name = name_of(&holder.account).await;
        let granted_by = if holder.granted_by == "server" {
            holder.granted_by.clone()
        } else {
            name_of(&holder.granted_by).await
        };
        staff.push(StaffRow {
            you: holder.account == me.id,
            account: holder.account,
            name,
            role: holder.role.as_str().to_string(),
            granted_by,
            granted_at: holder.granted_at,
        });
    }
    let site = crate::web::pages::site();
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
        sign_up: match state.hub.config.sign_up() {
            crate::site::SignUp::Open => "open".into(),
            crate::site::SignUp::EarlyAccess => "early_access".into(),
        },
        customers,
        staff,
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
        return crate::web::routes::unavailable();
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
    let Some(hub) = &state.passkeys else {
        return crate::web::routes::unavailable();
    };
    if input.mode != "open" && input.mode != "early_access" {
        return refused_by_store(&devagotchi_contracts::BridgeError::new(
            "invalid_grant",
            "who gets in is open or early_access",
        ));
    }
    let accounts = hub.accounts();
    let change = [("tenancy.sign_up".to_string(), input.mode)];
    if let Err(error) = accounts.save_hub_settings(&me.id, &change).await {
        return refused_by_store(&error);
    }
    if let Err(error) = crate::settings::store::apply_saved(&state.hub.config, accounts).await {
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
        return crate::web::routes::unavailable();
    };
    let tenant = input.tenant.clone();
    let grant = match crate::tenancy::web::grant::grant_from(input) {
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
        return crate::web::routes::unavailable();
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

/// [`TENANCY_ROLE_REMOVE`].
pub async fn tenancy_role_remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<RoleRemoveIn>, JsonRejection>,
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
        return crate::web::routes::unavailable();
    };
    match hub
        .accounts()
        .remove_role(&input.account, role, &me.id)
        .await
    {
        Ok(_) => {
            state.hub.config.know_role(&input.account, role, false);
            console(&state, &me).await
        }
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
        .route(TENANCY_ROLE_REMOVE.path, post(tenancy_role_remove))
}
