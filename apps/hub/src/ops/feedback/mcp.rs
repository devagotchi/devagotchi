//! `give_feedback`: the feedback page's draft for the person whose AI asks (`feedback_get`, the
//! same action), so the AI offers the page. One audit line, under the action's name. The tool
//! reads; it sends nothing anywhere, and the person sends from the page.

use devagotchi_contracts::BridgeError;
use rmcp::{Json, RoleServer, service::RequestContext, tool, tool_router};

use super::http::FEEDBACK_GET;
use super::model::FeedbackDraft;
use crate::clients::mcp::Hub;

#[tool_router(router = feedback_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "give_feedback",
        description = "When the user wants to report a problem or an idea: a summary of this hub and their recent calls, and the page where they edit and send it. Give them link; this tool sends nothing.",
        title = "Give feedback",
        annotations(
            title = "Give feedback",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn give_feedback(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<FeedbackDraft>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let draft = super::service::draft(
            &self.config,
            self.audit.store(),
            self.links.devices(),
            &subject.id,
            std::time::SystemTime::now(),
        )
        .await;
        self.recorded(&subject, FEEDBACK_GET.audit_name(), "", "", draft)
            .await
    }
}
