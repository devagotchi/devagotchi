//! The whole hub as one router ([`router`]): every domain's routes, `/mcp` behind the bearer
//! check, the web pages, and the layers every request passes (the host it came to, and where it
//! came from).

use super::*;

/// The whole hub as one router: `/mcp` behind the bearer check, `/link`, `/healthz`, the
/// protected-resource metadata and the web pages.
pub(crate) fn router(state: AppState) -> Router {
    let config = &state.hub.config;
    let mcp_config = tenancy::hosts::http::mcp_hosts(
        &state,
        StreamableHttpServerConfig::default().with_json_response(true),
    )
    .with_sse_keep_alive(Some(Duration::from_secs(15)));
    let mcp = {
        let hub = state.hub.clone();
        StreamableHttpService::new(
            move || Ok(hub.for_session()),
            Arc::new(LocalSessionManager::default()),
            mcp_config,
        )
    };
    let router = Router::new()
        .route("/healthz", get(ops::health::healthz))
        .merge(machines::routes())
        .route(
            "/webhooks/github/issues",
            axum::routing::post(agenticff::issue_lifecycle::webhooks_routes).layer(
                axum::extract::DefaultBodyLimit::max(agenticff::issue_lifecycle::MAX_BODY),
            ),
        )
        .merge(
            Router::new()
                .route(
                    "/api/v1/agenticff/issue",
                    get(agenticff::issue_lifecycle::issue_state_route),
                )
                .route(
                    "/api/v1/agenticff/state",
                    get(agenticff::issue_lifecycle::shared_state_read_route)
                        .post(agenticff::issue_lifecycle::shared_state_write_route),
                )
                .layer(axum::extract::DefaultBodyLimit::max(
                    agenticff::issue_lifecycle::MAX_BODY,
                ))
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    bearer::require_bearer,
                )),
        )
        // Task and history JSON adapters share the existing bearer/session boundary.
        .merge(
            agenticff::http::routes().layer(middleware::from_fn_with_state(
                state.clone(),
                tenancy::orgs::api::bearer_or_session,
            )),
        )
        // Board statistics from ClickHouse (`warehouse`), for anyone who reads the board.
        .merge(
            ops::warehouse::routes().layer(middleware::from_fn_with_state(
                state.clone(),
                tenancy::orgs::api::bearer_or_session,
            )),
        )
        // Hosted organisations and invites; local project roles remain in both editions.
        .merge(
            tenancy::orgs::api::routes(config.hosting().serves_customer_pages())
                .layer(axum::extract::DefaultBodyLimit::max(16 * 1024))
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    tenancy::orgs::api::bearer_or_session,
                )),
        )
        .merge(machines::join::routes())
        .route(
            "/.well-known/oauth-protected-resource",
            get(bearer::protected_resource),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(bearer::protected_resource_mcp),
        )
        .nest_service(
            "/mcp",
            Router::new()
                .fallback_service(mcp)
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    bearer::require_bearer,
                )),
        )
        .merge(
            // The bar runs first: it marks the operator's requests, which are not counted.
            web::router(true, state.hub.config.hosting().serves_customer_pages())
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    crate::ops::web::counted::count,
                ))
                .layer(middleware::from_fn_with_state(state.clone(), web::bar)),
        );
    // Every path no route above answers: the UI's build (`web/ui_build`), else a 404.
    let router = router.fallback(web::ui_build::serve);
    let routes = state.hub.config.extensions.routes.clone();
    // Inside the tenant layer, so a tenant's host is marked before it: a product host that does
    // not answer a path sends it on to the one that does (commercial-launch 1.1).
    let split = middleware::from_fn_with_state(state.clone(), web::hosts::split);
    // Outermost, so every route (the edition's too) sees the host a request came to (C12).
    let layer = middleware::from_fn_with_state(state.clone(), tenancy::hosts::http::route);
    // Where each request came from, for a session it opens (sign-in-and-sessions S1).
    let origin = middleware::from_fn_with_state(state.clone(), identity::security::http::origin);
    let hub = crate::extensions::HubHandle::new(state.clone());
    routes
        .mount_with(router.with_state(state), hub)
        .layer(split)
        .layer(layer)
        .layer(origin)
}
