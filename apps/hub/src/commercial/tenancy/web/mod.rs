//! Tenancy's pages, all of them a hosted hub's: the way in (`hosted`), the operator's page
//! (`/operator`, `operator`, its plan form `grant`), what every tenant used (`/operator/usage`, `usage`), how
//! people find and use the hub (`/operator/analytics`, `analytics`), and organizations with
//! their invites (`orgs`). The tenants
//! and their rules are in `crate::commercial::tenancy` and `crate::identity::accounts`; these pages show them
//! and act through them. A single environment's local users are core, in `identity::web::people`.

use axum::{
    Router,
    routing::{get, post},
};

use crate::AppState;

pub(crate) mod analytics;
pub(crate) mod grant;
pub(crate) mod hosted;
pub(crate) mod operator;
pub(crate) mod orgs;
pub(crate) mod roles;
pub(crate) mod usage;

#[cfg(test)]
pub(crate) mod tests;

/// How people are managed: organisations and their invites on a hosted hub
/// (`customer_pages`, the hosting seam's answer), the owner's local users
/// (`identity::web::people`) in a single environment.
pub(crate) fn people_routes(customer_pages: bool) -> Router<AppState> {
    if customer_pages {
        orgs::routes()
    } else {
        crate::identity::web::people::routes()
    }
}

/// The operator page, the address page, and their forms.
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/operator", get(operator::page))
        .route("/operator/admit", post(operator::admit))
        .route("/operator/plan", post(operator::plan))
        .route("/operator/analytics", get(analytics::page))
        .route("/operator/analytics.csv", get(analytics::csv))
        .route(
            crate::commercial::tenancy::operator::model::USAGE_PATH,
            get(usage::page),
        )
        // The typed API's endpoints (`tenancy/operator/http.rs`), mounted from their declarations.
        .merge(crate::commercial::tenancy::operator::http::routes())
        // Staff roles: the role link's page and the operator page's Staff section's forms.
        .merge(roles::routes())
        // The address page's endpoints, the edge's certificate check and the hand-off (C15).
        .merge(crate::commercial::tenancy::address::http::routes())
        .merge(crate::commercial::tenancy::address::web::routes())
}
