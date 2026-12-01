//! Documents (`.ai/patterns/documents.md`): `read_pdf`, `write_pdf` and `edit_pdf`, each one
//! request to this user's broker, which resolves every path, runs the job in its render child
//! and commits the result. A refusal carries `next` from the contracts' one table
//! (`DocumentRefusal::of`), as the hub's tools will (DOC5).

use devagotchi_contracts::{
    BridgeError, DocumentRefusal, DocumentWritten, PdfContent, PdfEditInput, PdfReadInput,
    PdfWriteInput, RequestBody, ResponseBody, describe,
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};

use super::BridgeAdapter;
use crate::unexpected;

/// `error`, with its next step.
fn refused(Json(error): Json<BridgeError>) -> Json<DocumentRefusal> {
    Json(DocumentRefusal::of(error))
}

#[tool_router(router = documents_router, vis = "pub(super)")]
impl BridgeAdapter {
    // Not read-only: `page_image` writes a new PNG file (never over an existing one).
    #[tool(
        name = "read_pdf",
        description = describe::READ_PDF,
        title = "Read a PDF",
        annotations(
            title = "Read a PDF",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn read_pdf(
        &self,
        Parameters(input): Parameters<PdfReadInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<PdfContent>, Json<DocumentRefusal>> {
        match self.request(RequestBody::PdfRead(input), context).await {
            Ok(ResponseBody::Pdf(content)) => Ok(Json(content)),
            Ok(other) => Err(refused(Json(unexpected("pdf", &other)))),
            Err(error) => Err(refused(error)),
        }
    }

    #[tool(
        name = "write_pdf",
        description = describe::WRITE_PDF,
        title = "Write a PDF",
        annotations(
            title = "Write a PDF",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn write_pdf(
        &self,
        Parameters(input): Parameters<PdfWriteInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        match self.request(RequestBody::PdfWrite(input), context).await {
            Ok(ResponseBody::DocumentWritten(written)) => Ok(Json(written)),
            Ok(other) => Err(refused(Json(unexpected("document_written", &other)))),
            Err(error) => Err(refused(error)),
        }
    }

    #[tool(
        name = "edit_pdf",
        description = describe::EDIT_PDF,
        title = "Edit a PDF's pages",
        annotations(
            title = "Edit a PDF's pages",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn edit_pdf(
        &self,
        Parameters(input): Parameters<PdfEditInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        match self.request(RequestBody::PdfEdit(input), context).await {
            Ok(ResponseBody::DocumentWritten(written)) => Ok(Json(written)),
            Ok(other) => Err(refused(Json(unexpected("document_written", &other)))),
            Err(error) => Err(refused(error)),
        }
    }
}
