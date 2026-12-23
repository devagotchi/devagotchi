//! Documents (`.ai/machines/patterns/documents.md`): `read_pdf`, `write_pdf`, `edit_pdf`, `read_xlsx`,
//! `write_xlsx`, `edit_xlsx`, `read_docx`, `write_docx` and `edit_docx`, each one request to
//! this user's broker, which resolves every path, runs the job in its render child
//! and commits the result. A refusal carries `next` from the contracts' one table
//! (`DocumentRefusal::of`), as the hub's tools will (DOC5).

use devagotchi_contracts::{
    BridgeError, DocumentRefusal, DocumentWritten, DocxContent, DocxEditInput, DocxReadInput,
    DocxWriteInput, PdfContent, PdfEditInput, PdfReadInput, PdfWriteInput, RequestBody,
    ResponseBody, XlsxContent, XlsxEditInput, XlsxReadInput, XlsxWriteInput, describe,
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

    #[tool(
        name = "read_xlsx",
        description = describe::READ_XLSX,
        title = "Read an Excel workbook",
        annotations(
            title = "Read an Excel workbook",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn read_xlsx(
        &self,
        Parameters(input): Parameters<XlsxReadInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<XlsxContent>, Json<DocumentRefusal>> {
        match self.request(RequestBody::XlsxRead(input), context).await {
            Ok(ResponseBody::Xlsx(content)) => Ok(Json(content)),
            Ok(other) => Err(refused(Json(unexpected("xlsx", &other)))),
            Err(error) => Err(refused(error)),
        }
    }

    #[tool(
        name = "write_xlsx",
        description = describe::WRITE_XLSX,
        title = "Write an Excel workbook",
        annotations(
            title = "Write an Excel workbook",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn write_xlsx(
        &self,
        Parameters(input): Parameters<XlsxWriteInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        match self.request(RequestBody::XlsxWrite(input), context).await {
            Ok(ResponseBody::DocumentWritten(written)) => Ok(Json(written)),
            Ok(other) => Err(refused(Json(unexpected("document_written", &other)))),
            Err(error) => Err(refused(error)),
        }
    }

    #[tool(
        name = "edit_xlsx",
        description = describe::EDIT_XLSX,
        title = "Edit an Excel workbook's cells",
        annotations(
            title = "Edit an Excel workbook's cells",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn edit_xlsx(
        &self,
        Parameters(input): Parameters<XlsxEditInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        match self.request(RequestBody::XlsxEdit(input), context).await {
            Ok(ResponseBody::DocumentWritten(written)) => Ok(Json(written)),
            Ok(other) => Err(refused(Json(unexpected("document_written", &other)))),
            Err(error) => Err(refused(error)),
        }
    }

    #[tool(
        name = "read_docx",
        description = describe::READ_DOCX,
        title = "Read a Word document",
        annotations(
            title = "Read a Word document",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn read_docx(
        &self,
        Parameters(input): Parameters<DocxReadInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<DocxContent>, Json<DocumentRefusal>> {
        match self.request(RequestBody::DocxRead(input), context).await {
            Ok(ResponseBody::Docx(content)) => Ok(Json(content)),
            Ok(other) => Err(refused(Json(unexpected("docx", &other)))),
            Err(error) => Err(refused(error)),
        }
    }

    #[tool(
        name = "write_docx",
        description = describe::WRITE_DOCX,
        title = "Write a Word document",
        annotations(
            title = "Write a Word document",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn write_docx(
        &self,
        Parameters(input): Parameters<DocxWriteInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        match self.request(RequestBody::DocxWrite(input), context).await {
            Ok(ResponseBody::DocumentWritten(written)) => Ok(Json(written)),
            Ok(other) => Err(refused(Json(unexpected("document_written", &other)))),
            Err(error) => Err(refused(error)),
        }
    }

    #[tool(
        name = "edit_docx",
        description = describe::EDIT_DOCX,
        title = "Edit a Word document's XML",
        annotations(
            title = "Edit a Word document's XML",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn edit_docx(
        &self,
        Parameters(input): Parameters<DocxEditInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        match self.request(RequestBody::DocxEdit(input), context).await {
            Ok(ResponseBody::DocumentWritten(written)) => Ok(Json(written)),
            Ok(other) => Err(refused(Json(unexpected("document_written", &other)))),
            Err(error) => Err(refused(error)),
        }
    }
}
