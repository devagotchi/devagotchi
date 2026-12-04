//! The search session tools: each names the machine and passes the request to its broker
//! through `Hub::call`.

use devagotchi_contracts::{
    BridgeError, RequestBody, ResponseBody, SearchList, SearchListInput, SearchReadInput,
    SearchResults, SearchStartInput, SearchStopInput, SearchTarget, describe,
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::mcp::{Hub, unexpected_response};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchStartOnMachine {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// Directory to search (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// What to look for: plain text, or a regular expression with `regex`.
    pub pattern: String,
    /// `names` (default) or `contents`.
    #[serde(default)]
    pub target: SearchTarget,
    /// Read `pattern` as a regular expression (Rust syntax, like ripgrep's).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub regex: bool,
    /// Match case exactly; by default case is ignored.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub case_sensitive: bool,
    /// Only files whose name matches this glob, such as `*.rs` or `*.{ts,tsx}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glob: Option<String>,
    /// Also search hidden files and what .gitignore excludes (both are skipped by default,
    /// as git and ripgrep skip them).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub include_ignored: bool,
    /// Lines of context before and after each content match, 0..=5.
    #[serde(default)]
    pub context_lines: u32,
    /// Most matches the search keeps before it stops, 1..=10000 (default 1000).
    #[serde(default = "devagotchi_contracts::default_session_results")]
    pub max_results: u32,
    /// Most matches this answer carries, 1..=500 (default 100); read the rest with
    /// search_read.
    #[serde(default = "devagotchi_contracts::default_search_page")]
    pub page_size: u32,
    /// `concise` (default) names a file once for its run of content matches; `full` on each.
    #[serde(
        default,
        skip_serializing_if = "devagotchi_contracts::AnswerDetail::is_concise"
    )]
    pub detail: devagotchi_contracts::AnswerDetail,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchReadOnMachine {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The search ID returned by search_start.
    pub search_id: String,
    /// The first match to return, counted from 0: the last answer's `next_offset` (default 0).
    #[serde(default)]
    pub offset: u64,
    /// Most matches this answer carries, 1..=500 (default 100).
    #[serde(default = "devagotchi_contracts::default_search_page")]
    pub page_size: u32,
    /// `concise` (default) names a file once for its run of content matches; `full` on each.
    #[serde(
        default,
        skip_serializing_if = "devagotchi_contracts::AnswerDetail::is_concise"
    )]
    pub detail: devagotchi_contracts::AnswerDetail,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchStopOnMachine {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The search ID returned by search_start.
    pub search_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchListOnMachine {
    /// The machine, by its name from `machines`.
    pub machine: String,
}

#[tool_router(router = searches_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "search_start",
        description = describe::SEARCH_START,
        title = "Start a search on a machine",
        annotations(
            title = "Start a search on a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn search_start(
        &self,
        Parameters(input): Parameters<SearchStartOnMachine>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<SearchResults>, Json<BridgeError>> {
        let body = RequestBody::SearchStart(SearchStartInput {
            path: input.path,
            pattern: input.pattern,
            target: input.target,
            regex: input.regex,
            case_sensitive: input.case_sensitive,
            glob: input.glob,
            include_ignored: input.include_ignored,
            context_lines: input.context_lines,
            max_results: input.max_results,
            page_size: input.page_size,
            caller: None,
            detail: Default::default(),
        });
        match self
            .call("search_start", &input.machine, body, context)
            .await?
        {
            ResponseBody::SearchResults(results) => Ok(Json(devagotchi_mcp::concise::results(
                results,
                input.detail,
            ))),
            other => Err(unexpected_response("search_results", &other)),
        }
    }

    #[tool(
        name = "search_read",
        description = describe::SEARCH_READ,
        title = "Read a search's results on a machine",
        annotations(
            title = "Read a search's results on a machine",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn search_read(
        &self,
        Parameters(input): Parameters<SearchReadOnMachine>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<SearchResults>, Json<BridgeError>> {
        let body = RequestBody::SearchRead(SearchReadInput {
            search_id: input.search_id,
            offset: input.offset,
            page_size: input.page_size,
            caller: None,
            detail: Default::default(),
        });
        match self
            .call("search_read", &input.machine, body, context)
            .await?
        {
            ResponseBody::SearchResults(results) => Ok(Json(devagotchi_mcp::concise::results(
                results,
                input.detail,
            ))),
            other => Err(unexpected_response("search_results", &other)),
        }
    }

    #[tool(
        name = "search_stop",
        description = describe::SEARCH_STOP,
        title = "Stop a search on a machine",
        annotations(
            title = "Stop a search on a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn search_stop(
        &self,
        Parameters(input): Parameters<SearchStopOnMachine>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<SearchResults>, Json<BridgeError>> {
        let body = RequestBody::SearchStop(SearchStopInput {
            search_id: input.search_id,
            caller: None,
        });
        match self
            .call("search_stop", &input.machine, body, context)
            .await?
        {
            ResponseBody::SearchResults(results) => Ok(Json(results)),
            other => Err(unexpected_response("search_results", &other)),
        }
    }

    #[tool(
        name = "search_list",
        description = describe::SEARCH_LIST,
        title = "List searches on a machine",
        annotations(
            title = "List searches on a machine",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn search_list(
        &self,
        Parameters(input): Parameters<SearchListOnMachine>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<SearchList>, Json<BridgeError>> {
        let body = RequestBody::SearchList(SearchListInput { caller: None });
        match self
            .call("search_list", &input.machine, body, context)
            .await?
        {
            ResponseBody::Searches(list) => Ok(Json(list)),
            other => Err(unexpected_response("searches", &other)),
        }
    }
}
