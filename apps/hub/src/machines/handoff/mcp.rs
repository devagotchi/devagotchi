//! `operation_hand_off`: send the sign-in page an interactive operation's output asks a person
//! to open, with its code, to that person's phone; one audit line with what it did.

use devagotchi_contracts::{BridgeError, BridgeResult, GetInput, RequestBody, ResponseBody};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};

use super::model::{HandOffInput, HandedOff};
use super::service::{KEPT_FOR, choose};
use crate::clients::mcp::Hub;
use crate::identity::Subject;

/// Where the page is, under this hub's address.
pub const PAGE: &str = "/machines/hand-off";

#[tool_router(router = hand_off_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "operation_hand_off",
        description = "An interactive command asks the user to sign in on a page (its view lists links): send it and its code to their phone; give them page too.",
        title = "Send a sign-in page",
        annotations(
            title = "Send a sign-in page",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn operation_hand_off(
        &self,
        Parameters(input): Parameters<HandOffInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<HandedOff>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let result = self.hand_off(&subject, &input, &context).await;
        self.recorded(
            &subject,
            "operation_hand_off",
            &input.machine,
            &input.operation_id,
            result,
        )
        .await
    }
}

impl Hub {
    async fn hand_off(
        &self,
        subject: &Subject,
        input: &HandOffInput,
        context: &RequestContext<RoleServer>,
    ) -> BridgeResult<HandedOff> {
        let body = RequestBody::OperationGet(GetInput {
            operation_id: input.operation_id.clone(),
            caller: None,
        });
        let answer = self
            .ask(subject, "operation_hand_off", &input.machine, body, context)
            .await
            .map_err(|Json(error)| error)?;
        let ResponseBody::Operation(view) = answer else {
            return Err(devagotchi_mcp::unexpected("operation", &answer));
        };
        let links = view.interactive.map(|i| i.links).unwrap_or_default();
        let link = choose(&links, input.link)?;
        let now = crate::engine::system::now_secs();
        let handoff =
            self.links
                .handoffs
                .keep(&subject.id, &input.machine, &input.operation_id, link, now);
        let path = format!("{PAGE}/{}", handoff.id);
        let phones = match &self.push {
            Some(push) => {
                let people = vec![subject.id.clone()];
                let phones = push.phones_for(&people).await;
                let payload = serde_json::json!({
                    "title": format!("Open {} for {}", handoff.host, input.machine),
                    "body": match &handoff.code {
                        Some(code) => format!("A sign-in on {} waits for you. Code {code}.", input.machine),
                        None => format!("A sign-in on {} waits for you.", input.machine),
                    },
                    "url": path,
                    "tag": format!("devagotchi-hand-off-{}", handoff.id),
                });
                let push = push.clone();
                tokio::spawn(async move { push.notify(&people, &payload).await });
                phones
            }
            None => 0,
        };
        Ok(HandedOff {
            page: format!("{}{path}", self.config.public_url.trim_end_matches('/')),
            host: handoff.host,
            code: handoff.code,
            phones,
            until: devagotchi_contracts::utc_rfc3339(
                std::time::UNIX_EPOCH + std::time::Duration::from_secs(now) + KEPT_FOR,
            ),
        })
    }
}
