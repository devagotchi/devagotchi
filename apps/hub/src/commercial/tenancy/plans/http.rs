//! The Plans tab's typed endpoints (`.ai/engine/patterns/api.md`): [`TENANCY_PLANS_GET`] for the hub's
//! staff, [`TENANCY_PLANS_SET`] for its operators. A save is checked as the site's plans are,
//! kept in Postgres and in force at once.

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::model::{PlanRow, PlansAnswer, PlansSet};
use crate::AppState;
use crate::commercial::tenancy::console::http::{invalid, refused_by_store};
use crate::identity::authz::http::{allowed, can};
use crate::identity::authz::model::Permission;

const PLANS_ONLY: &str =
    "the service's plans and prices: its staff read them, its operators change them, signed in";

/// `tenancy_plans_get`: the plans in force.
pub const TENANCY_PLANS_GET: Endpoint = Endpoint {
    name: "tenancy_plans_get",
    method: HttpMethod::Get,
    path: "/api/v1/tenancy/plans",
    input: None,
    output: "PlansAnswer",
    refusals: &["not_found", "not_from_this_hub", "not_permitted"],
    ai: Ai::PersonOnly(PLANS_ONLY),
    gate: None,
};

/// `tenancy_plans_set`: the whole list, in order. `plans:manage` only.
pub const TENANCY_PLANS_SET: Endpoint = Endpoint {
    name: "tenancy_plans_set",
    method: HttpMethod::Post,
    path: "/api/v1/tenancy/plans",
    input: Some("PlansSet"),
    output: "PlansAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "invalid_grant",
    ],
    ai: Ai::PersonOnly(PLANS_ONLY),
    gate: None,
};

fn answer(state: &AppState, can_change: bool) -> Response {
    let cell = state.hub.config.site_cell();
    let site = cell.get();
    let body = PlansAnswer {
        plans: site.info.plans.iter().map(PlanRow::from).collect(),
        limit_keys: crate::site::LIMIT_KEYS
            .iter()
            .map(|key| key.to_string())
            .collect(),
        saved: cell.plans_saved(),
        can_change,
    };
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// [`TENANCY_PLANS_GET`].
pub async fn tenancy_plans_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match allowed(&state, &headers, Permission::BillingRead).await {
        Ok(me) => answer(&state, can(&state, &me.id, Permission::PlansManage)),
        Err(refusal) => refusal,
    }
}

/// [`TENANCY_PLANS_SET`].
pub async fn tenancy_plans_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<PlansSet>, JsonRejection>,
) -> Response {
    let me = match allowed(&state, &headers, Permission::PlansManage).await {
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
    let cell = state.hub.config.site_cell();
    let current = cell.get();
    let plans: Vec<_> = input
        .plans
        .iter()
        .map(|row| {
            let kept = current
                .info
                .plans
                .iter()
                .find(|plan| plan.id == row.id.trim());
            row.plan(kept)
        })
        .collect();
    if let Err(error) = hub.accounts().save_plans(&me.id, &plans).await {
        return refused_by_store(&error);
    }
    cell.set_plans(Some(plans));
    answer(&state, true)
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(
        TENANCY_PLANS_GET.path,
        get(tenancy_plans_get).post(tenancy_plans_set),
    )
}
