//! The operator's usage as a typed endpoint (`.ai/patterns/api.md`, increment 362):
//! [`TENANCY_USAGE_GET`], what every tenant used, for a hosted hub's staff and operators (staff
//! see everything and change nothing; reading usage changes nothing); anyone else gets
//! `not_found`, as the operator's pages answer. [`usage_of`] gathers the answer for it, for
//! `/operator/usage` (`tenancy/web/usage.rs`) and for an edition (`HubHandle::usage`). The
//! operator console's endpoints (`tenancy/console/http.rs`) and the address page's
//! (`tenancy/address/http.rs`) join [`ENDPOINTS`].

use axum::{
    Json, Router,
    extract::{Query, State, rejection::QueryRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;

use super::model::{USAGE_PATH, UsageAnswer, UsageQuery};
use super::service;
use crate::AppState;
use crate::commercial::tenancy::address::http as address;
use crate::commercial::tenancy::console::http as console;

/// What the endpoint answers with, each with its `next`.
const REFUSALS: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "not_permitted",
    "invalid_request",
];

/// `tenancy_usage_get`: what every tenant used over a range of days, by plan, basis and
/// cohort, by tenant and by tool. `insights:read` only.
pub const TENANCY_USAGE_GET: Endpoint = Endpoint {
    name: "tenancy_usage_get",
    method: HttpMethod::Get,
    path: "/api/v1/tenancy/usage",
    input: Some("UsageQuery"),
    output: "UsageAnswer",
    refusals: REFUSALS,
    ai: Ai::Later("poam.md 91: the operator's AI may read usage; no tool does yet"),
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
/// The operator console's (`tenancy/console/http.rs`) are listed here, so one `tenancy` client
/// carries them.
pub const ENDPOINTS: &[Endpoint] = &[
    TENANCY_USAGE_GET,
    console::TENANCY_CONSOLE_GET,
    console::TENANCY_ADMIT,
    console::TENANCY_PLAN_SET,
    console::TENANCY_SIGN_UP_SET,
    crate::commercial::tenancy::plans::http::TENANCY_PLANS_GET,
    crate::commercial::tenancy::plans::http::TENANCY_PLANS_SET,
    crate::commercial::tenancy::service::http::TENANCY_SERVICE_GET,
    console::TENANCY_ROLE_LINK_MAKE,
    address::TENANCY_ADDRESS_GET,
    address::TENANCY_USERNAME_TAKE,
    address::TENANCY_DOMAIN_ADD,
    address::TENANCY_DOMAIN_CHECK,
    address::TENANCY_DOMAIN_SET,
    address::TENANCY_DOMAIN_REMOVE,
    crate::commercial::tenancy::invites::http::TENANCY_INVITES_LIST,
    crate::commercial::tenancy::invites::http::TENANCY_INVITE_MAKE,
    crate::commercial::tenancy::invites::http::TENANCY_INVITE_REVOKE,
    crate::commercial::tenancy::invites::http::TENANCY_INVITE_PREVIEW,
    crate::commercial::tenancy::invites::address::http::TENANCY_INVITE_ADDRESS,
    crate::commercial::tenancy::console::provision::http::TENANCY_CUSTOMER_FORM,
    crate::commercial::tenancy::console::provision::http::TENANCY_CUSTOMER_MAKE,
    crate::commercial::tenancy::console::provision::http::TENANCY_WELCOME_SEND,
    crate::commercial::tenancy::console::customer::http::TENANCY_CUSTOMER_GET,
    crate::commercial::tenancy::console::customer::http::TENANCY_SUSPEND,
    crate::commercial::tenancy::console::customer::http::TENANCY_RESUME,
    crate::commercial::tenancy::console::customer::notes::http::TENANCY_NOTE_ADD,
    crate::commercial::tenancy::console::customer::notes::http::TENANCY_NOTE_DELETE,
];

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

/// The most tenants the usage answer lists.
const USAGE_TENANTS: u32 = 1000;

/// What every tenant used in the `days` that end today: the operator page's and
/// [`TENANCY_USAGE_GET`]'s answer. A hub with no accounts store has no tenants to show.
pub(crate) async fn usage_of(
    state: &AppState,
    days: u32,
) -> devagotchi_contracts::BridgeResult<UsageAnswer> {
    Ok(usage_with_rows(state, days).await?.0)
}

/// [`usage_of`]'s answer, and the usage rows of the range it was made from (Cloud Admin ›
/// Activity sums them a day, a plan and a tool at a time, `ops::analytics::display`).
pub(crate) async fn usage_with_rows(
    state: &AppState,
    days: u32,
) -> devagotchi_contracts::BridgeResult<(UsageAnswer, Vec<crate::ops::analytics::model::Usage>)> {
    use crate::commercial::tenancy::access::{self, ADMITTED, model::ended};
    let Some(hub) = &state.passkeys else {
        return Err(devagotchi_contracts::BridgeError::new(
            "not_found",
            "This hub has no accounts, so no tenants.",
        ));
    };
    let accounts = hub.accounts();
    let views = accounts.tenant_views(ADMITTED, USAGE_TENANTS).await?;
    let site = accounts.site();
    let now = crate::engine::system::now_secs();
    let held: Vec<service::Held> = views
        .iter()
        .map(|view| {
            let over = ended(view.access.basis, view.access.ends_at, now);
            service::Held {
                tenant: view.tenant.clone(),
                plan: access::plan_for(&site, &view.tenant, &view.access)
                    .map(|plan| plan.id)
                    .unwrap_or_default(),
                basis: if over {
                    access::Basis::Standard.as_str()
                } else {
                    view.access.basis.as_str()
                },
                cohort: view.access.cohort.clone(),
                ends_at: view.access.ends_at,
                ended: over,
            }
        })
        .collect();
    let today = crate::ops::analytics::day_of(now);
    let from = today - i64::from(days.max(1) - 1) * crate::ops::analytics::DAY;
    let store = accounts.store();
    let rows = crate::engine::store::transaction!(store, |connection| {
        Ok::<_, crate::engine::store::Failed>(
            crate::ops::analytics::store::since_in(connection, from).await?,
        )
    })?;
    let answer = service::usage(&held, &rows, days, today, state.hub.analytics.is_some());
    Ok((answer, rows))
}

/// [`TENANCY_USAGE_GET`].
pub async fn tenancy_usage_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<UsageQuery>, QueryRejection>,
) -> Response {
    let from_here = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        .is_none_or(|site| site == "same-origin");
    if !from_here {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read its usage.",
            USAGE_PATH,
        );
    }
    if let Err(refusal) = crate::identity::authz::http::allowed(
        &state,
        &headers,
        crate::identity::authz::model::Permission::InsightsRead,
    )
    .await
    {
        return refusal;
    }
    let days = query
        .map_err(|rejection| {
            devagotchi_contracts::BridgeError::new("invalid_request", rejection.body_text())
        })
        .and_then(|Query(query)| service::usage_days(query.days));
    let days = match days {
        Ok(days) => days,
        Err(error) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &error.message,
                USAGE_PATH,
            );
        }
    };
    match usage_of(&state, days).await {
        Ok(usage) => answer(usage),
        Err(error) => {
            tracing::error!(target: "hub", "usage: {}", error.message);
            crate::ui::web::routes::unavailable()
        }
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(TENANCY_USAGE_GET.path, get(tenancy_usage_get))
        .merge(console::routes())
        .merge(crate::commercial::tenancy::plans::http::routes())
        .merge(crate::commercial::tenancy::service::http::routes())
        .merge(crate::commercial::tenancy::invites::http::routes())
        .merge(crate::commercial::tenancy::console::provision::http::routes())
        .merge(crate::commercial::tenancy::console::customer::http::routes())
}
