//! [`MODULES_LIST`]: the hub's modules for Cloud Admin › Service › Modules: what each holds,
//! whether it is on and how it is, its pages, endpoints, tools and tables. Staff with
//! `service:read`. Turning one off and on is `flags_set` on its switch, so it is checked,
//! recorded and in force at once as every flag is; there is no second way.

use axum::{Router, extract::State, http::HeaderMap, response::Response, routing::get};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};

use super::model::ModulesAnswer;
use crate::AppState;
use crate::identity::authz::model::Permission;

/// `modules_list`: every module on this hub.
pub const MODULES_LIST: Endpoint = Endpoint {
    name: "modules_list",
    method: HttpMethod::Get,
    path: "/api/v1/modules",
    input: None,
    output: "ModulesAnswer",
    refusals: &["not_found", "not_from_this_hub", "not_permitted"],
    ai: Ai::PersonOnly("what the service is made of is for the people who run it, in Cloud Admin"),
    gate: None,
};

pub const ENDPOINTS: &[Endpoint] = &[MODULES_LIST];

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(MODULES_LIST.path, get(modules_list))
}

/// [`MODULES_LIST`].
pub async fn modules_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let me = match crate::identity::authz::http::allowed(&state, &headers, Permission::ServiceRead)
        .await
    {
        Ok(me) => me,
        Err(refusal) => return refusal,
    };
    crate::ops::http::answer(ModulesAnswer {
        modules: super::service::views(&state).await,
        can_change: state.hub.config.is_owner(&me.id)
            || crate::identity::authz::http::can(&state, &me.id, Permission::SettingsManage),
    })
}
