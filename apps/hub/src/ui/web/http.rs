//! The typed API's routes of the domains without pages (`.ai/engine/patterns/api.md`): each one's
//! `http::routes()`, which mounts the endpoints its `http::ENDPOINTS` declares, merged here
//! once, so the shell's router (`routes.rs`) takes them as one; a module's come from its
//! declaration (`crate::engine::modules`), with no line here. `bebop new endpoint` adds a
//! domain's line with its first endpoint. A domain with pages of its own merges its typed
//! routes with them, in its `web/` (identity, machines, ops, tenancy; knowledge with the
//! site's pages).

use axum::Router;

use crate::AppState;

/// The typed endpoints of every domain without pages of its own.
pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .merge(crate::clients::catalog::http::routes())
        .merge(crate::ops::providers::http::routes())
        .merge(crate::ops::settings::http::routes())
        .merge(crate::clients::notify::http::routes())
        .merge(crate::agenticff::input::http::routes())
        .merge(crate::ops::feedback::http::routes())
        .merge(crate::engine::events::http::routes())
        .merge(crate::deployment::updates::http::routes())
        .merge(crate::deployment::dns::http::routes())
        .merge(crate::deployment::hosts::http::routes())
        .merge(crate::identity::authz::http::routes())
        .merge(crate::ops::flags::http::routes())
        .merge(crate::engine::database::http::routes())
        .merge(crate::engine::modules::http::routes())
        .merge(crate::engine::modules::service::routes())
}
