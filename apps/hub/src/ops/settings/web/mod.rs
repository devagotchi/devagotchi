//! `/admin`, the hub's settings page: the page and its sign-in cards (`admin`), ClickHouse
//! (`analytics`), who may open it (`owner`), the live settings' cards (`live`, the sender of
//! the hub's mail among them; which provider sends it is Cloud Admin › Settings › Email,
//! `crate::clients::notify::mail`), Vaultix (`vaultix`) and Signal sinks (`sinks`).

use axum::{
    Router,
    routing::{get, post},
};

use crate::AppState;

pub(crate) mod admin;
pub(crate) mod analytics;
pub(crate) mod live;
pub(crate) mod owner;
pub(crate) mod sinks;
pub(crate) mod vaultix;

#[cfg(test)]
mod tests;

/// `/admin`: the page, its sign-in and ClickHouse cards, the live settings' cards and Signal
/// sinks.
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin", get(admin::page))
        .route("/admin/sign-in/{name}", post(admin::save_sign_in))
        .route("/admin/analytics", post(analytics::save))
        .route("/admin/settings/{group}", post(live::save))
        .route("/admin/vaultix", post(vaultix::save))
        .route("/admin/sinks/{name}", post(sinks::save))
        .route("/admin/sinks/{name}/remove", post(sinks::remove))
}
