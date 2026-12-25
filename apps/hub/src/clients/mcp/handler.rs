//! The MCP server itself: each call checked against its token's scopes, an API key's limits and early access, run, and given the caller's inbox banner; the tool list held to the token's scopes and without the offers' tools while they do not show; the server's name and instructions from the site.

use rmcp::{Json, RoleServer, ServerHandler, service::RequestContext, tool_handler};

use crate::clients::mcp::hub::Hub;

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
        // The offers' tools exist only while the site's offers show (`crate::site::offers`).
        if !self.offered() && crate::site::offers::TOOLS.contains(&request.name.as_ref()) {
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
            return Ok(devagotchi_mcp::outputs::refused(&serde_json::json!({
                "code": missing.code, "message": missing.message, "next": missing.next,
            }))
            .into());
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
            return Ok(devagotchi_mcp::outputs::refused(
                &serde_json::json!({"code": "key_denied", "message": why}),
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
        let started = std::time::Instant::now();
        // The session the call came in on, kept as a label (the token page groups by it).
        let session = context
            .extensions
            .get::<http::request::Parts>()
            .and_then(|parts| parts.headers.get("mcp-session-id"))
            .and_then(|value| value.to_str().ok())
            .filter(|id| !id.is_empty())
            .map(crate::ops::audit::details::session_label);
        // The plugin's version, when the call came through the Devagotchi plugin (telemetry).
        let plugin = context
            .extensions
            .get::<http::request::Parts>()
            .and_then(|parts| parts.headers.get(crate::ops::telemetry::PLUGIN_HEADER))
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        // The HTTP request's own id and span (`ops::observe::http`), so the call is one trace
        // from the request in; a call with no request (a test's) has an id of its own.
        let parts = context.extensions.get::<http::request::Parts>();
        let request_id = parts
            .and_then(|parts| {
                parts
                    .extensions
                    .get::<crate::ops::observe::http::RequestId>()
            })
            .map(|id| id.0.clone());
        let parent = parts
            .and_then(|parts| {
                parts
                    .extensions
                    .get::<crate::ops::observe::http::RequestSpan>()
            })
            .map(|span| span.0.clone());
        let tool = request.name.clone();
        let arguments = request.arguments.clone();
        let router = Self::router();
        let known = router.get(&tool).is_some();
        let call = rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        // One request id for the call, carried to the machine it reaches and back with the
        // hops it took (D2); at debug level everywhere while its account has dev stats on (D4).
        let debug = subject
            .as_ref()
            .is_some_and(|subject| self.audit.diagnostics.dev_stats_on(&subject.id));
        let traced = match request_id {
            Some(request_id) => {
                devagotchi_diagnostics::trace::Call::of(devagotchi_contracts::TraceContext {
                    request_id,
                    debug,
                })
            }
            None => devagotchi_diagnostics::trace::Call::new(debug),
        };
        let span = tracing::info_span!(
            target: "hub",
            parent: parent.as_ref().and_then(tracing::Span::id),
            "mcp.tool",
            otel.name = format!("tools/call {tool}"),
            tool = tool.as_ref(),
            outcome = tracing::field::Empty,
        );
        // The request is this account's: its trace says so, and at level 2 it is kept whole.
        if let Some(subject) = &subject {
            span.in_scope(|| {
                crate::ops::observe::traces::service::note(&subject.id, subject.tenant.as_deref())
            });
        }
        // Whatever the call causes on the account's stream is credited to this client and
        // session (`events::service::acting`, ADR 0008).
        let acting = crate::engine::events::model::Acting {
            session: session.clone(),
            client: subject.as_ref().and_then(|subject| subject.client.clone()),
        };
        // The call's own audit line names it, so its arguments and output are kept by it.
        let (raw, line) = tracing::Instrument::instrument(
            devagotchi_diagnostics::trace::scope(
                traced.clone(),
                crate::ops::audit::details::watching(crate::engine::events::service::acting(
                    acting,
                    router.call(call),
                )),
            ),
            span.clone(),
        )
        .await;
        if devagotchi_mcp::arguments::refused_arguments(known, &raw).is_some()
            && let Some(subject) = &subject
        {
            self.record_completion(subject, &tool, "", "", "invalid_arguments")
                .await;
        }
        // One JSON text block, the data once (`devagotchi_mcp::outputs`, TOK2).
        let mut answer =
            devagotchi_mcp::outputs::one_payload(devagotchi_mcp::arguments::coded(known, raw));
        let output = devagotchi_mcp::recent::output(&answer);
        // Notes left for this caller ride the answer to whatever it just called.
        if delivers
            && let Ok(rmcp::model::CallToolResponse::Complete(result)) = &mut answer
            && let Some(subject) = &subject
            && let Some(text) = self.inbox_banner(subject, seat.as_deref()).await
        {
            result.content.push(rmcp::model::ContentBlock::text(text));
        }
        let failed = match &answer {
            Ok(rmcp::model::CallToolResponse::Complete(result)) => result.is_error == Some(true),
            Ok(_) => false,
            Err(_) => true,
        };
        let mut hops = vec![devagotchi_contracts::Hop::since(
            devagotchi_contracts::HOP_HUB,
            started,
        )];
        hops.extend(traced.hops());
        // What the call weighed: kept with its detail, and added to its tenant's usage today
        // (`ops::analytics::model`, on a hub that counts).
        let cost = devagotchi_mcp::cost::call(arguments.as_ref(), &answer, started.elapsed());
        if let (Some(analytics), Some(tenant)) = (
            &self.analytics,
            subject
                .as_ref()
                .and_then(|subject| subject.tenant.as_deref()),
        ) {
            analytics.usage(tenant, &tool, failed, &cost);
        }
        let outcome = if failed { "error" } else { "ok" };
        span.record("outcome", outcome);
        let machine = hops
            .iter()
            .any(|hop| hop.name == devagotchi_contracts::HOP_LINK);
        crate::ops::observe::service::mcp_tool(
            started.elapsed().as_secs_f64(),
            &tool,
            outcome,
            known,
            machine,
        );
        if failed {
            let code = match &answer {
                Ok(rmcp::model::CallToolResponse::Complete(result)) => {
                    devagotchi_mcp::outputs::payload(result)
                        .and_then(|value| value["code"].as_str().map(str::to_string))
                }
                _ => None,
            };
            crate::ops::observe::errors::service::record(
                crate::ops::observe::errors::model::ErrorRecord {
                    at_ms: crate::engine::system::now_secs() * 1000,
                    request_id: traced.request_id().to_string(),
                    surface: "mcp",
                    place: tool.to_string(),
                    code: crate::ops::observe::errors::model::tool_code(code.as_deref()),
                    domain: crate::ops::observe::model::domain(&tool).to_string(),
                    status: 200,
                    account: subject.as_ref().map(|subject| subject.id.clone()),
                    tenant: subject.as_ref().and_then(|subject| subject.tenant.clone()),
                },
            );
        }
        // In the call's span, so its log line carries its trace, and the trace its hops.
        span.in_scope(|| {
            crate::ops::observe::traces::service::hops(started, &hops);
            if failed {
                crate::ops::observe::traces::service::failed();
            }
            tracing::info!(
                target: "hub",
                request_id = traced.request_id(),
                tool = tool.as_ref(),
                ms = started.elapsed().as_secs_f64() * 1000.0,
                outcome,
                hops = serde_json::to_string(&hops).unwrap_or_default(),
                "call"
            )
        });
        // What the call said, answered and cost (as sent, the notes included), kept beside
        // its own audit line, never in it.
        if let (Some(line), Some(subject)) = (line, &subject) {
            self.audit.keep_detail(
                line,
                crate::ops::audit::details::Detail {
                    subject: subject.id.clone(),
                    tool: tool.to_string(),
                    at: devagotchi_contracts::utc_rfc3339(std::time::SystemTime::now()),
                    session,
                    client: subject.client.clone(),
                    failed,
                    arguments: devagotchi_mcp::recent::arguments(arguments.as_ref()),
                    output,
                    cost: Some(cost),
                    request_id: Some(traced.request_id().to_string()),
                    hops,
                },
            );
        }
        if let Some(subject) = &subject {
            self.audit.telemetry.called(
                crate::engine::system::now_secs(),
                subject.client.as_deref(),
                plugin.as_deref(),
            );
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
        let scopes = self.scopes(&context);
        let mut listed = rmcp::model::ListToolsResult::with_all_items(self.listed(&context));
        listed.ttl_ms = supports_cache_hints.then_some(0);
        listed.cache_scope = supports_cache_hints.then_some(if scopes.is_all() {
            rmcp::model::CacheScope::Public
        } else {
            rmcp::model::CacheScope::Private
        });
        Ok(listed)
    }

    /// The cards a chat may show beside a tool's answer (MCP Apps, `super::apps`).
    async fn list_resources(
        &self,
        _request: Option<rmcp::model::PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<rmcp::model::ListResourcesResult, rmcp::ErrorData> {
        Ok(rmcp::model::ListResourcesResult::with_all_items(
            super::apps::resources(),
        ))
    }

    async fn read_resource(
        &self,
        request: rmcp::model::ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<rmcp::model::ReadResourceResponse, rmcp::ErrorData> {
        super::apps::read(&request.uri, &self.config.public_url)
            .map(Into::into)
            .ok_or_else(|| rmcp::ErrorData::resource_not_found("no such card", None))
    }

    fn get_tool(&self, name: &str) -> Option<rmcp::model::Tool> {
        if !self.offered() && crate::site::offers::TOOLS.contains(&name) {
            return None;
        }
        Self::router().get(name).cloned()
    }

    /// The MCP server's name and instructions are the site's (`site.json` `mcp`), so every
    /// AI client meets the hub under the name the site gives it.
    /// A session its client initialized: kept by account, so a change to its tool list reaches
    /// it (`super::service`).
    async fn on_initialized(&self, context: rmcp::service::NotificationContext<RoleServer>) {
        if let Some(subject) = context
            .extensions
            .get::<http::request::Parts>()
            .and_then(|parts| parts.extensions.get::<crate::identity::Subject>())
        {
            self.sessions.opened(&subject.id, context.peer.clone());
        }
    }

    fn get_info(&self) -> rmcp::model::ServerConfig {
        let site = self.config.site();
        rmcp::model::ServerConfig::new(
            rmcp::model::ServerCapabilities::builder()
                .enable_tools()
                .enable_tool_list_changed()
                .enable_resources()
                .build(),
        )
        .with_server_info(site.mcp_info())
        .with_instructions(instructions(&site, &self.config.public_url, self.offered()))
    }
}

/// What every AI client is told when it connects: the site's words, the offers' while they
/// show, and how machine access is asked for.
pub(crate) fn instructions(site: &crate::site::Site, public_url: &str, offered: bool) -> String {
    let mut said = site.mcp_instructions(public_url);
    if let Some(offers) = site.offers_instructions().filter(|_| offered) {
        said = format!("{said} {offers}");
    }
    format!("{said} {}", super::tools::ACCESS_INSTRUCTIONS)
}

impl Hub {
    /// The tools this caller's list holds: every tool its token's scopes allow, but the
    /// offers' while the site's offers do not show.
    pub(crate) fn listed(&self, context: &RequestContext<RoleServer>) -> Vec<rmcp::model::Tool> {
        let offered = self.offered();
        let scopes = self.scopes(context);
        Self::router()
            .list_all()
            .into_iter()
            .filter(|tool| offered || !crate::site::offers::TOOLS.contains(&tool.name.as_ref()))
            .filter(|tool| scopes.allows(&tool.name))
            .map(super::apps::with_card)
            .collect()
    }

    /// What this caller's tool list and the instructions cost, read once per session.
    pub(crate) fn list_cost(
        &self,
        context: &RequestContext<RoleServer>,
    ) -> devagotchi_contracts::ListCost {
        let site = self.config.site();
        devagotchi_mcp::cost::tool_list(
            &self.listed(context),
            &instructions(&site, &self.config.public_url, self.offered()),
        )
    }

    /// What the tool list and the instructions cost an AI app let do everything: the list
    /// the token page shows (`ops::http`), with no MCP request to narrow it.
    pub(crate) fn full_list_cost(&self) -> devagotchi_contracts::ListCost {
        let offered = self.offered();
        let site = self.config.site();
        let tools: Vec<rmcp::model::Tool> = Self::router()
            .list_all()
            .into_iter()
            .filter(|tool| offered || !crate::site::offers::TOOLS.contains(&tool.name.as_ref()))
            .collect();
        devagotchi_mcp::cost::tool_list(
            &tools,
            &instructions(&site, &self.config.public_url, offered),
        )
    }
}
