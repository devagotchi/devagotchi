//! `ai_cli_install` (`super`): ask the person, then say when they approved and what to run.

use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};
use serde_json::{Map, Value, json};

use super::model::{AiCliInstall, installer};
use super::service::{self, AI_CLI_INSTALL, APPROVED};
use crate::agenticff::input::service::Inputs;
use crate::clients::mcp::Hub;
use crate::identity::Subject;
use devagotchi_contracts::{BridgeError, BridgeResult};

#[tool_router(router = clis_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "ai_cli_install",
        title = "Install Claude Code or Codex on a machine",
        description = "Install Claude Code (claude) or Codex (codex) on the person's machine with the vendor's installer, once they approve. First call: status waiting and a url for them to press Install. Call again with request; only on approved, run the returned command there, then tell them sign_in.",
        annotations(
            title = "Install Claude Code or Codex on a machine",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn ai_cli_install(
        &self,
        Parameters(input): Parameters<AiCliInstall>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<Map<String, Value>>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let target = format!("{}:{:?}", input.machine, input.cli).to_lowercase();
        let result = self.install_cli(&subject, &context, input).await;
        self.recorded(&subject, AI_CLI_INSTALL, "", &target, result)
            .await
    }
}

impl Hub {
    async fn install_cli(
        &self,
        subject: &Subject,
        context: &RequestContext<RoleServer>,
        input: AiCliInstall,
    ) -> BridgeResult<Map<String, Value>> {
        let accounts = context
            .extensions
            .get::<http::request::Parts>()
            .and_then(|parts| {
                parts
                    .extensions
                    .get::<crate::identity::bearer::BearerVerifier>()
            })
            .and_then(|verifier| verifier.accounts.clone())
            .ok_or_else(|| {
                BridgeError::new(
                    "not_offered",
                    "installing an AI's command line takes an account on this hub",
                )
            })?;
        let tenant = subject.tenant.clone().ok_or_else(|| {
            BridgeError::new(
                "not_offered",
                "installing an AI's command line takes an account on this hub",
            )
        })?;
        // Only a machine the caller may run on, by the same rule as `run`: anyone else's is
        // not found, so no install is ever asked about another account's machine.
        self.resolve(subject, &input.machine)
            .await
            .map_err(|Json(error)| error)?;
        let installer = installer(input.cli, input.system);
        let inputs = Inputs::new(&accounts);
        let public_url = &self.config.public_url;
        let shown = |status: &str, more: Value| -> Map<String, Value> {
            let mut out = Map::new();
            out.insert("status".into(), Value::String(status.to_string()));
            out.insert("machine".into(), Value::String(input.machine.clone()));
            out.insert("cli".into(), Value::String(installer.name.to_string()));
            out.insert(
                "command".into(),
                Value::String(installer.command.to_string()),
            );
            out.insert("source".into(), Value::String(installer.source.to_string()));
            out.insert(
                "sign_in".into(),
                Value::String(installer.sign_in.to_string()),
            );
            if let Value::Object(more) = more {
                out.extend(more);
            }
            out
        };
        if let Some(id) = input
            .request
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        {
            let request = inputs.of(subject, &tenant, id).await?;
            let same = request.action == AI_CLI_INSTALL
                && request.given.get("machine") == Some(&input.machine)
                && request.given.get("command").map(String::as_str) == Some(installer.command);
            if !same {
                return Err(BridgeError::new(
                    "invalid_request",
                    "that request asked about another install: ask again for this one",
                ));
            }
            return Ok(match &request.answer {
                Some(answer) if answer.recorded == APPROVED => shown(
                    "approved",
                    json!({ "next": format!("Run the command with run on {} now, as the person approved; then tell them the sign_in step.", input.machine) }),
                ),
                _ => shown(
                    "waiting",
                    json!({ "request": request.id, "url": crate::agenticff::input::service::page_url(public_url, &request.id), "next": "The person has not pressed Install yet: give them the url and call again with request." }),
                ),
            });
        }
        let asked = inputs
            .ask(
                subject,
                &tenant,
                service::ask(&installer, &input.machine),
                public_url,
            )
            .await?;
        if let Some(push) = &self.push {
            let person = subject.id.clone();
            push.announce(
                vec![person],
                json!({ "title": format!("Install {} on {}?", installer.name, input.machine), "body": asked.message, "url": asked.next, "tag": asked.request }),
            );
        }
        Ok(shown(
            "waiting",
            json!({ "request": asked.request, "url": asked.next, "message": asked.message, "next": "Give the person the url: they press Install there, or from their phone or email. Then call ai_cli_install again with request." }),
        ))
    }
}
