//! `ops_installs_get`: Cloud Admin › Installation › Installs, for staff with `service:read`
//! through the one gate (`crate::identity::authz::http::allowed`), as the access matrix says
//! (`authz/matrix/model.rs`).

use axum::{
    extract::{Query, State, rejection::QueryRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::model::{InstallsAnswer, InstallsQuery, RANGES};
use crate::AppState;

const DEFAULT_DAYS: i64 = 30;
/// Where the UI shows it, for a refusal's `next`.
const PAGE: &str = "/cloud/installation/installs";

pub const OPS_INSTALLS_GET: Endpoint = Endpoint {
    name: "ops_installs_get",
    method: HttpMethod::Get,
    path: "/api/v1/ops/installs",
    input: Some("InstallsQuery"),
    output: "InstallsAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_permitted",
        "invalid_request",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly(
        "what the installs report is for the people who run the service, in Cloud Admin",
    ),
    gate: None,
};

pub async fn ops_installs_get(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<InstallsQuery>, QueryRejection>,
) -> Response {
    if let Err(refusal) = crate::identity::authz::http::allowed(
        &state,
        &headers,
        crate::identity::authz::model::Permission::ServiceRead,
    )
    .await
    {
        return refusal;
    }
    let days = match query {
        Ok(Query(query)) => query.days.unwrap_or(DEFAULT_DAYS),
        Err(_) => 0,
    };
    if !RANGES.contains(&days) {
        return crate::ops::http::refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "days is 7, 30 or 90.",
            PAGE,
        );
    }
    if !state.hub.config.telemetry.receive {
        return crate::ops::http::answer(InstallsAnswer {
            days: u32::try_from(days).unwrap_or(30),
            ..InstallsAnswer::default()
        });
    }
    let now = crate::engine::system::now_secs();
    let from = crate::ops::telemetry::day_of(
        now.saturating_sub(u64::try_from(days - 1).unwrap_or(0) * crate::ops::telemetry::DAY),
    );
    match crate::ops::telemetry::store::received(state.hub.audit.store(), &from).await {
        Ok(received) => crate::ops::http::answer(super::service::installs(&received, days, now)),
        Err(error) => {
            tracing::error!(target: "hub", code = %error.code, "installs: {}", error.message);
            crate::ui::web::routes::unavailable()
        }
    }
}
