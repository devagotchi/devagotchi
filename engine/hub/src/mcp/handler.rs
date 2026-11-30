//! The MCP server itself: each call checked against its token's scopes, an API key's limits and early access, run, and given the caller's inbox banner; the tool list held to the token's scopes and without the offers' tools while they do not show; the server's name and instructions from the site.

use rmcp::{Json, RoleServer, ServerHandler, service::RequestContext, tool_handler};

use crate::mcp::hub::Hub;

#[tool_handler(
    router = Self::router()
)]
impl ServerHandler for Hub {
    /// Every tool call, unless the caller's tenant waits to be let in (early access): then
    /// every tool but `whoami` answers with the site's message instead of acting
    /// (`tenancy/gate.rs`), and the call is audited as `early_access`.
    async fn call_tool(
        &self,
        request: rmcp::model::CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<rmcp::model::CallToolResponse, rmcp::ErrorData> {
        // The offers' tools exist only while the site's offers show (`crate::offers`).
        if !self.offered() && crate::offers::TOOLS.contains(&request.name.as_ref()) {
            return Err(rmcp::ErrorData::invalid_params("tool not found", None));
        }
        let subject = self.subject(&context).ok();
        // A tool outside what the person let this app do is refused, never hidden: the app
        // hears what it is missing and where it is turned on (`identity::service`).
        if let Some(subject) = &subject
            && Self::router().get(&request.name).is_some()
            && let Some(missing) = self
                .scopes(&context)
                .refusal(&request.name, &self.config.public_url)
        {
            self.record(subject, &request.name, "", "", missing.code)
                .await
                .map_err(|Json(error)| rmcp::ErrorData::internal_error(error.message, None))?;
            return Ok(
                rmcp::model::CallToolResult::structured_error(serde_json::json!({
                    "code": missing.code, "message": missing.message, "next": missing.next,
                }))
                .into(),
            );
        }
        // An API key may do only what it was made to do.
        let limits = context
            .extensions
            .get::<http::request::Parts>()
            .and_then(|parts| {
                parts
                    .extensions
                    .get::<crate::identity::accounts::api_keys::KeyLimits>()
            })
            .cloned();
        if let (Some(limits), Some(subject)) = (&limits, &subject)
            && let Some(why) = limits.check(&request.name, request.arguments.as_ref())
        {
            self.record(subject, &request.name, "", "", "key_denied")
                .await
                .map_err(|Json(error)| rmcp::ErrorData::internal_error(error.message, None))?;
            return Ok(rmcp::model::CallToolResult::structured_error(
                serde_json::json!({"code": "key_denied", "message": why}),
            )
            .into());
        }
        let seat = self.request_seat(&context);
        let delivers = request.name != "board_inbox";
        if request.name != "whoami"
            && let Some(subject) = &subject
            && let Some(answer) = self.waiting_result(subject)
        {
            self.record(subject, &request.name, "", "", "early_access")
                .await
                .map_err(|Json(error)| rmcp::ErrorData::internal_error(error.message, None))?;
            return Ok(answer.into());
        }
        let tool = request.name.clone();
        let arguments = request.arguments.clone();
        let router = Self::router();
        let known = router.get(&tool).is_some();
        let call = rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        // The call's own audit line names it, so its arguments and output are kept by it.
        let (raw, line) = crate::ops::audit::details::watching(router.call(call)).await;
        if devagotchi_mcp::arguments::refused_arguments(known, &raw).is_some()
            && let Some(subject) = &subject
        {
            self.record_completion(subject, &tool, "", "", "invalid_arguments")
                .await;
        }
        let answer = devagotchi_mcp::arguments::coded(known, raw);
        if let Some(line) = line {
            self.audit.keep_detail(
                line,
                crate::ops::audit::details::Detail {
                    arguments: devagotchi_mcp::recent::arguments(arguments.as_ref()),
                    output: devagotchi_mcp::recent::output(&answer),
                },
            );
        }
        // Notes left for this caller ride the answer to whatever it just called.
        let mut answer = answer;
        if delivers
            && let Ok(rmcp::model::CallToolResponse::Complete(result)) = &mut answer
            && let Some(subject) = &subject
            && let Some(text) = self.inbox_banner(subject, seat.as_deref()).await
        {
            result.content.push(rmcp::model::ContentBlock::text(text));
        }
        // A successful call from an AI client of a known family: what a workflow's
        // `ai_client` step waits on (`workflows.rs`).
        if let Ok(rmcp::model::CallToolResponse::Complete(result)) = &answer
            && result.is_error != Some(true)
            && let Some(subject) = &subject
            && let (Some(tenant), Some(client)) = (&subject.tenant, &subject.client)
            && let Some(workflows) = &self.workflows
        {
            workflows.client_called(tenant, client).await;
        }
        answer
    }

    /// Every tool the token's scopes allow, but the offers' while the site's offers do not
    /// show. A list narrowed by its token's scopes is that token's alone to cache.
    async fn list_tools(
        &self,
        _request: Option<rmcp::model::PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<rmcp::model::ListToolsResult, rmcp::ErrorData> {
        let supports_cache_hints = context
            .protocol_version()
            .is_some_and(|version| version >= rmcp::model::ProtocolVersion::V_2026_07_28);
        let offered = self.offered();
        let scopes = self.scopes(&context);
        let mut listed = rmcp::model::ListToolsResult::with_all_items(
            Self::router()
                .list_all()
                .into_iter()
                .filter(|tool| offered || !crate::offers::TOOLS.contains(&tool.name.as_ref()))
                .filter(|tool| scopes.allows(&tool.name))
                .collect(),
        );
        listed.ttl_ms = supports_cache_hints.then_some(0);
        listed.cache_scope = supports_cache_hints.then_some(if scopes.is_all() {
            rmcp::model::CacheScope::Public
        } else {
            rmcp::model::CacheScope::Private
        });
        Ok(listed)
    }

    fn get_tool(&self, name: &str) -> Option<rmcp::model::Tool> {
        if !self.offered() && crate::offers::TOOLS.contains(&name) {
            return None;
        }
        Self::router().get(name).cloned()
    }

    /// The MCP server's name and instructions are the site's (`site.json` `mcp`), so every
    /// AI client meets the hub under the name the site gives it.
    fn get_info(&self) -> rmcp::model::ServerConfig {
        let site = self.config.site();
        rmcp::model::ServerConfig::new(
            rmcp::model::ServerCapabilities::builder()
                .enable_tools()
                .build(),
        )
        .with_server_info(site.mcp_info())
        .with_instructions(format!(
            "{} {}",
            match site.offers_instructions().filter(|_| self.offered()) {
                Some(offers) => format!(
                    "{} {offers}",
                    site.mcp_instructions(&self.config.public_url)
                ),
                None => site.mcp_instructions(&self.config.public_url),
            },
            super::tools::ACCESS_INSTRUCTIONS,
        ))
    }
}
