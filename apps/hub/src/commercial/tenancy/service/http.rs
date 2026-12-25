//! [`TENANCY_SERVICE_GET`]: the service's setup and health, for its staff: the setup guide's
//! steps read here, each where its fact lives (the DNS provider for the domain's), and counted.

use std::time::Duration;

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::model::{ServiceAnswer, SetupAnswer, SetupFacts, SignInOffered};
use crate::AppState;
use crate::identity::accounts::roles::Role;
use crate::identity::authz::http::{allowed, can};
use crate::identity::authz::model::Permission;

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
        return crate::ui::web::routes::unavailable();
    };
    let config = &state.hub.config;
    let public_url = config.public_url.trim_end_matches('/').to_string();
    let holders = match hub.accounts().role_holders().await {
        Ok(holders) => holders,
        Err(error) => {
            tracing::error!(target: "hub", "service: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    let held = |role: Role| holders.iter().filter(|holder| holder.role == role).count() as u32;
    let cell = config.site_cell();
    let sign_in: Vec<SignInOffered> = hub
        .provider_names()
        .into_iter()
        .map(|(name, label)| SignInOffered { name, label })
        .collect();
    let offered = |name: &str| sign_in.iter().any(|provider| provider.name == name);
    let mail = hub
        .mail_status()
        .get("configured")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    // Chosen once staff set the flag's rule (Sign-ups), not left as it ships.
    let sign_up_chosen = config
        .flags()
        .stored(crate::commercial::tenancy::access::model::SIGN_UP.key)
        .is_some();
    let plans_saved = cell.plans_saved();
    let billing = config.extensions.billing;
    let setup = SetupAnswer::read(SetupFacts {
        hosts: config.hosts.is_some(),
        records_right: config.hosts.is_some() && records_right(&state, &me).await,
        mail,
        google: offered("google"),
        github: offered("github"),
        sign_up_chosen,
        plans_saved,
        billing,
        staff: held(Role::Staff),
    });
    let body = ServiceAnswer {
        build: crate::ops::diagnostics::BUILD.to_string(),
        channel: crate::ops::diagnostics::channel().to_string(),
        google_callback: config.provider_callback("google"),
        github_callback: config.provider_callback("github"),
        site_url: config.site_url(),
        sitemap: format!("{}/sitemap.xml", config.site_url()),
        hosts: config.hosts.is_some(),
        public_url,
        sign_in,
        mail,
        sign_up: crate::commercial::tenancy::access::Admission::of(config)
            .as_str()
            .into(),
        sign_up_chosen,
        plans: cell.get().info.plans.len() as u32,
        plans_saved,
        operators: config.operators.len() as u32 + held(Role::Operator),
        staff: held(Role::Staff),
        tenant_isolation: hub.tenant_rls(),
        can_change: can(&state, &me.id, Permission::ServiceManage),
        billing,
        setup,
    };
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// How long the setup guide waits for the DNS provider before it leaves the domain's step to do.
const DNS_WAIT: Duration = Duration::from_secs(5);

/// Whether every one of the service's hosts holds the records it should at the DNS provider in
/// use, as Settings › DNS reads them for `me`: false when the provider cannot be read, is not
/// set, or does not answer within [`DNS_WAIT`].
async fn records_right(state: &AppState, me: &crate::identity::Subject) -> bool {
    let Some(providers) = state.hub.providers.clone() else {
        return false;
    };
    let reach = crate::deployment::dns::service::Reach {
        providers: &providers,
        untried: crate::ops::flags::http::on(
            state,
            crate::deployment::dns::model::UNTRIED_ADAPTERS.key,
            Some(me),
        ),
    };
    let reading =
        crate::deployment::dns::service::answer(&state.hub.dns, &state.hub.config, reach, false);
    match tokio::time::timeout(DNS_WAIT, reading).await {
        Ok(Ok(answer)) => {
            answer.reading == crate::deployment::dns::model::DnsReading::Read
                && !answer.hosts.is_empty()
                && answer
                    .hosts
                    .iter()
                    .all(|host| host.state == Some(crate::deployment::dns::model::DnsState::Right))
        }
        Ok(Err(_)) | Err(_) => false,
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(TENANCY_SERVICE_GET.path, get(tenancy_service_get))
}
