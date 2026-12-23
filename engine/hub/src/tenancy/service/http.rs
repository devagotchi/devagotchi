//! [`TENANCY_SERVICE_GET`]: the service's setup and health, for its staff.

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::model::{ServiceAnswer, SignInOffered};
use crate::AppState;
use crate::authz::http::{allowed, can};
use crate::authz::model::Permission;
use crate::identity::accounts::roles::Role;

/// `tenancy_service_get`: what is set up and how the service runs.
pub const TENANCY_SERVICE_GET: Endpoint = Endpoint {
    name: "tenancy_service_get",
    method: HttpMethod::Get,
    path: "/api/v1/tenancy/service",
    input: None,
    output: "ServiceAnswer",
    refusals: &["not_found", "not_from_this_hub", "not_permitted"],
    ai: Ai::PersonOnly("the service's setup and health: its staff, signed in"),
    gate: None,
};

/// [`TENANCY_SERVICE_GET`].
pub async fn tenancy_service_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match allowed(&state, &headers, Permission::ServiceRead).await {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    let Some(hub) = &state.passkeys else {
        return crate::web::routes::unavailable();
    };
    let config = &state.hub.config;
    let public_url = config.public_url.trim_end_matches('/').to_string();
    let holders = match hub.accounts().role_holders().await {
        Ok(holders) => holders,
        Err(error) => {
            tracing::error!(target: "hub", "service: {}", error.message);
            return crate::web::routes::unavailable();
        }
    };
    let held = |role: Role| holders.iter().filter(|holder| holder.role == role).count() as u32;
    let cell = config.site_cell();
    let body = ServiceAnswer {
        build: crate::ops::diagnostics::BUILD.to_string(),
        channel: crate::ops::diagnostics::channel().to_string(),
        google_callback: config.provider_callback("google"),
        github_callback: config.provider_callback("github"),
        site_url: config.site_url(),
        sitemap: format!("{}/sitemap.xml", config.site_url()),
        hosts: config.hosts.is_some(),
        public_url,
        sign_in: hub
            .provider_names()
            .into_iter()
            .map(|(name, label)| SignInOffered { name, label })
            .collect(),
        mail: hub
            .mail_status()
            .get("configured")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        sign_up: crate::tenancy::access::Admission::of(config)
            .as_str()
            .into(),
        // Chosen once staff set the flag's rule (Sign-ups), not left as it ships.
        sign_up_chosen: config
            .flags()
            .stored(crate::tenancy::access::model::SIGN_UP.key)
            .is_some(),
        plans: cell.get().info.plans.len() as u32,
        plans_saved: cell.plans_saved(),
        operators: config.operators.len() as u32 + held(Role::Operator),
        staff: held(Role::Staff),
        tenant_isolation: hub.tenant_rls(),
        can_change: can(&state, &me.id, Permission::ServiceManage),
    };
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(TENANCY_SERVICE_GET.path, get(tenancy_service_get))
}
