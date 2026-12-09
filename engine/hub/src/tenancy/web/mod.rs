//! Tenancy's pages: the way into a hosted hub (`hosted`), the hosted hub's operator page
//! (`/operator`, `operator`, its plan form `grant`), a person's hub address and username
//! (`/account/address`, `address`), organizations and their invites (`orgs`, on a hosted hub) and a
//! single environment's local people (`people`). The tenants and their rules are in
//! `crate::tenancy` and `crate::identity::accounts`; these pages show them and act through them.

use axum::{
    Router,
    routing::{get, post},
};

use crate::AppState;

pub(crate) mod address;
mod grant;
pub(crate) mod hosted;
pub(crate) mod operator;
pub(crate) mod orgs;
pub(crate) mod people;

#[cfg(test)]
pub(crate) mod tests;

/// The operator page, the address page, and their forms.
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/account/address", get(address::page))
        .route("/account/username", post(address::take))
        .route("/operator", get(operator::page))
        .route("/operator/admit", post(operator::admit))
        .route("/operator/plan", post(operator::plan))
}
