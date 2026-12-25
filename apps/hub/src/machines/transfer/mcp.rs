//! `file_copy`: a whole file from one machine to another, in one call and one audit line.

use devagotchi_contracts::BridgeError;
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};

use super::model::{FileCopied, FileCopyInput};
use crate::clients::mcp::Hub;

#[tool_router(router = transfer_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "file_copy",
        description = "Copy any file, up to 1 GiB (a build, an archive, a dump), between machines or within one. Checked by SHA-256: the destination gets all of it or nothing.",
        title = "Copy a file between machines",
        annotations(
            title = "Copy a file between machines",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn file_copy(
        &self,
        Parameters(input): Parameters<FileCopyInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<FileCopied>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let result = self.copy_file(&subject, &input, &context).await;
        self.recorded(
            &subject,
            "file_copy",
            &format!("{} -> {}", input.from_machine, input.to_machine),
            &input.to_path,
            result,
        )
        .await
    }
}
