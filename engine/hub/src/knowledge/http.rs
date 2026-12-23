//! Knowledge's endpoint: declared in [`ENDPOINTS`], served by its handler here, and mounted
//! from its declaration, so its path is written once.

use axum::{
    Json, Router,
    extract::State,
    http::header,
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use crate::AppState;

/// `knowledge_list`: every entry of the site's knowledge.
pub const KNOWLEDGE_LIST: Endpoint = Endpoint {
    name: "knowledge_list",
    method: HttpMethod::Get,
    path: "/api/v1/knowledge",
    input: None,
    output: "KnowledgeAnswer",
    refusals: &[],
    ai: Ai::Later(
        "agenticff-factory-flow.md F3b: an AI may read the site's knowledge; no tool lists it yet",
    ),
    gate: None,
};

/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).
pub const ENDPOINTS: &[Endpoint] = &[KNOWLEDGE_LIST];

/// [`KNOWLEDGE_LIST`]. Public content that changes only with the site, so a browser and a
/// shared cache may keep it for five minutes.
pub async fn knowledge_list(State(state): State<AppState>) -> Response {
    let site = state.hub.config.site();
    (
        [(header::CACHE_CONTROL, "public, max-age=300")],
        Json(super::service::answer(&site.knowledge)),
    )
        .into_response()
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(KNOWLEDGE_LIST.path, get(knowledge_list))
}
