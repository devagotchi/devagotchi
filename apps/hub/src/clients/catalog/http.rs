//! The client catalog's endpoints: each one declared in [`ENDPOINTS`], served by its handler
//! here, and mounted from its declaration, so its path is written once.

use axum::{
    Json, Router,
    extract::State,
    http::header,
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use crate::AppState;

/// `connectors_list`: how to connect every AI client to this hub.
pub const CONNECTORS_LIST: Endpoint = Endpoint {
    name: "connectors_list",
    method: HttpMethod::Get,
    path: "/api/v1/connectors",
    input: None,
    output: "ConnectorsAnswer",
    refusals: &[],
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may read how each client connects to this hub; no tool lists the catalog yet",
    ),
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[CONNECTORS_LIST];

/// [`CONNECTORS_LIST`]. The answer depends only on the catalog and the hub's address, so a
/// browser and a shared cache may keep it for five minutes.
pub async fn connectors_list(State(state): State<AppState>) -> Response {
    let answer = devagotchi_connectors::answer(&state.hub.config.mcp_endpoint());
    (
        [(header::CACHE_CONTROL, "public, max-age=300")],
        Json(answer),
    )
        .into_response()
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(CONNECTORS_LIST.path, get(connectors_list))
}
