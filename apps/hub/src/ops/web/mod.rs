//! Ops' pages: counting visits to the public pages as the hub serves them (`counted`), the
//! hub's audit history (`hub_audit`) and the script that refreshes an audit history
//! (`audit_live`). The counts and the chain are in `crate::ops`; these pages show them. What
//! the operator reads of the counts is the hosted hub's, in `crate::commercial::tenancy::web::analytics`.

use axum::Router;

use crate::AppState;

pub(crate) mod audit_live;
pub(crate) mod counted;
pub(crate) mod hub_audit;

/// The audit history pages and the typed API's endpoints.
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .merge(audit_live::routes())
        .merge(hub_audit::routes())
        // The typed API's endpoints (`ops/http.rs`), mounted from their declarations.
        .merge(crate::ops::http::routes())
        // Cloud Admin › Service: health, errors, a request's trace, the levels (`ops/observe`).
        .merge(crate::ops::observe::http::routes())
        .merge(crate::ops::telemetry::web::routes())
}
