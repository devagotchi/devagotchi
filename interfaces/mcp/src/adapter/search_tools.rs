//! Search sessions: a search the broker runs in the background, started, read on, stopped and
//! listed, each one request to this user's broker. `search_files` (in `file_tools`) stays the
//! one-call, nothing-held way.

use devagotchi_contracts::{
    BridgeError, RequestBody, ResponseBody, SearchList, SearchListInput, SearchReadInput,
    SearchResults, SearchStartInput, SearchStopInput, describe,
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};

use super::BridgeAdapter;
use crate::unexpected;

#[tool_router(router = searches_router, vis = "pub(super)")]
impl BridgeAdapter {
    #[tool(
        name = "search_start",
        description = describe::SEARCH_START,
        title = "Start a search",
        annotations(
            title = "Start a search",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn search_start(
        &self,
        Parameters(mut input): Parameters<SearchStartInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<SearchResults>, Json<BridgeError>> {
        let detail = std::mem::take(&mut input.detail);
        match self
            .request(RequestBody::SearchStart(input), context)
            .await?
        {
            ResponseBody::SearchResults(results) => {
                Ok(Json(crate::concise::results(results, detail)))
            }
            other => Err(Json(unexpected("search_results", &other))),
        }
    }

    #[tool(
        name = "search_read",
        description = describe::SEARCH_READ,
        title = "Read a search's results",
        annotations(
            title = "Read a search's results",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn search_read(
        &self,
        Parameters(mut input): Parameters<SearchReadInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<SearchResults>, Json<BridgeError>> {
        let detail = std::mem::take(&mut input.detail);
        match self
            .request(RequestBody::SearchRead(input), context)
            .await?
        {
            ResponseBody::SearchResults(results) => {
                Ok(Json(crate::concise::results(results, detail)))
            }
            other => Err(Json(unexpected("search_results", &other))),
        }
    }

    #[tool(
        name = "search_stop",
        description = describe::SEARCH_STOP,
        title = "Stop a search",
        annotations(
            title = "Stop a search",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn search_stop(
        &self,
        Parameters(input): Parameters<SearchStopInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<SearchResults>, Json<BridgeError>> {
        match self
            .request(RequestBody::SearchStop(input), context)
            .await?
        {
            ResponseBody::SearchResults(results) => Ok(Json(results)),
            other => Err(Json(unexpected("search_results", &other))),
        }
    }

    #[tool(
        name = "search_list",
        description = describe::SEARCH_LIST,
        title = "List searches",
        annotations(title = "List searches", read_only_hint = true, open_world_hint = false)
    )]
    async fn search_list(
        &self,
        Parameters(input): Parameters<SearchListInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<SearchList>, Json<BridgeError>> {
        match self
            .request(RequestBody::SearchList(input), context)
            .await?
        {
            ResponseBody::Searches(list) => Ok(Json(list)),
            other => Err(Json(unexpected("searches", &other))),
        }
    }
}
