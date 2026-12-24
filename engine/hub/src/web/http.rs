//! The typed API's routes of the domains without pages (`.ai/engine/patterns/api.md`): each one's
//! `http::routes()`, which mounts the endpoints its `http::ENDPOINTS` declares, merged here
//! once, so the shell's router (`routes.rs`) takes them as one. `bebop new endpoint` adds a
//! domain's line with its first endpoint. A domain with pages of its own merges its typed
//! routes with them, in its `web/` (identity, machines, ops, tenancy; knowledge with the
//! site's pages).

use axum::Router;

use crate::AppState;

/// The typed endpoints of every domain without pages of its own.
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .merge(crate::client_catalog::http::routes())
        .merge(crate::connections::http::routes())
        .merge(crate::providers::http::routes())
        .merge(crate::settings::http::routes())
        .merge(crate::notify::http::routes())
        .merge(crate::input::http::routes())
        .merge(crate::feedback::http::routes())
        .merge(crate::events::http::routes())
        .merge(crate::updates::http::routes())
        .merge(crate::dns::http::routes())
        .merge(crate::hosts::http::routes())
        .merge(crate::authz::http::routes())
        .merge(crate::flags::http::routes())
        .merge(crate::database::http::routes())
}
