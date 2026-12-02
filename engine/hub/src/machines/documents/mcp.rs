//! The PDF tools: each names the machine and passes the request to its broker through
//! `Hub::call`. The inputs are the contracts' fields, flat, with `machine` first, and the
//! account hub's `idempotency_key`, as the file tools have it; the parity test
//! (`machines/tests/parity.rs`) holds them to the local tools' schemas and words.

use devagotchi_contracts::{
    BridgeError, DocumentRefusal, DocumentWritten, PdfContent, PdfEditInput, PdfOperation,
    PdfPageImage, PdfReadInput, PdfWriteInput, RequestBody, ResponseBody, describe,
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::mcp::{FileRetryKey, Hub, unexpected_response};

/// `error`, with its next step.
pub(super) fn refused(Json(error): Json<BridgeError>) -> Json<DocumentRefusal> {
    Json(DocumentRefusal::of(error))
}

/// `read_pdf`: text by page, the document's title and author, and optionally one page drawn
/// as a PNG file.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadPdfOnMachine {
    /// Stable retry key required for account-backed mutations (a `page_image`); reuse after a
    /// lost response.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The PDF (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// The first page to read, counted from 0; negative counts from the end (-1 is the last
    /// page). Default 0.
    #[serde(default)]
    pub offset: i64,
    /// How many pages to read, 1..=50 (default 10). A page past the end is not an error:
    /// `to` says where the reading stopped and `next_offset` where to go on.
    #[serde(default = "devagotchi_contracts::default_pdf_read_pages")]
    pub length: u32,
    /// Also say the document's title and author (default true).
    #[serde(default = "devagotchi_contracts::default_include_metadata")]
    pub include_metadata: bool,
    /// Draw one page as a PNG file, to look at with read_image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_image: Option<PdfPageImage>,
    /// The longest the read may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "devagotchi_contracts::default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// `write_pdf`: a new PDF from markdown, given inline or as a file.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WritePdfOnMachine {
    /// Stable retry key required for account-backed mutations; reuse after a lost response.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The PDF to write (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// The content, as markdown: headings, paragraphs, emphasis, lists, tables, code,
    /// quotes, links and images (`![alt](path)`, read from the machine's files). Give this
    /// or `source_path`, not both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markdown: Option<String>,
    /// A markdown file to make the PDF from, for content larger than one call carries; an
    /// image path in it is relative to that file's directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    /// The document's title, in its metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The document's author, in its metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Replace a file already at `path`; without it an existing file is refused.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overwrite: bool,
    /// The SHA-256 the existing file was read at: a file changed since is not replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    /// The longest the render may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "devagotchi_contracts::default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// `edit_pdf`: an existing PDF's pages changed, in place or into `output_path`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditPdfOnMachine {
    /// Stable retry key required for account-backed mutations; reuse after a lost response.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The PDF to change (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// Write the result here instead of replacing `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_path: Option<String>,
    /// What to do, in order: each operation applies to the result of the one before, so page
    /// numbers in a later operation count the pages as the earlier ones left them. 1..=16.
    pub operations: Vec<PdfOperation>,
    /// Replace a file already at `output_path`; without it an existing one is refused.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overwrite: bool,
    /// The SHA-256 `path` was read at (read_pdf's `sha256`): a file changed since is not
    /// edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    /// The longest the edit may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "devagotchi_contracts::default_render_deadline_ms")]
    pub deadline_ms: u64,
}

#[tool_router(router = documents_router, vis = "pub(crate)")]
impl Hub {
    // Not read-only: `page_image` writes a new PNG file (never over an existing one).
    #[tool(
        name = "read_pdf",
        description = describe::READ_PDF,
        title = "Read a PDF on a machine",
        annotations(
            title = "Read a PDF on a machine",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn read_pdf(
        &self,
        Parameters(input): Parameters<ReadPdfOnMachine>,
        mut context: RequestContext<RoleServer>,
    ) -> Result<Json<PdfContent>, Json<DocumentRefusal>> {
        context
            .extensions
            .insert(FileRetryKey(input.idempotency_key));
        let body = RequestBody::PdfRead(PdfReadInput {
            path: input.path,
            offset: input.offset,
            length: input.length,
            include_metadata: input.include_metadata,
            page_image: input.page_image,
            deadline_ms: input.deadline_ms,
        });
        match self
            .call("read_pdf", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::Pdf(content) => Ok(Json(content)),
            other => Err(refused(unexpected_response("pdf", &other))),
        }
    }

    #[tool(
        name = "write_pdf",
        description = describe::WRITE_PDF,
        title = "Write a PDF on a machine",
        annotations(
            title = "Write a PDF on a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn write_pdf(
        &self,
        Parameters(input): Parameters<WritePdfOnMachine>,
        mut context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        context
            .extensions
            .insert(FileRetryKey(input.idempotency_key));
        let body = RequestBody::PdfWrite(PdfWriteInput {
            path: input.path,
            markdown: input.markdown,
            source_path: input.source_path,
            title: input.title,
            author: input.author,
            overwrite: input.overwrite,
            expected_sha256: input.expected_sha256,
            deadline_ms: input.deadline_ms,
        });
        match self
            .call("write_pdf", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::DocumentWritten(written) => Ok(Json(written)),
            other => Err(refused(unexpected_response("document_written", &other))),
        }
    }

    #[tool(
        name = "edit_pdf",
        description = describe::EDIT_PDF,
        title = "Edit a PDF's pages on a machine",
        annotations(
            title = "Edit a PDF's pages on a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn edit_pdf(
        &self,
        Parameters(input): Parameters<EditPdfOnMachine>,
        mut context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        context
            .extensions
            .insert(FileRetryKey(input.idempotency_key));
        let body = RequestBody::PdfEdit(PdfEditInput {
            path: input.path,
            output_path: input.output_path,
            operations: input.operations,
            overwrite: input.overwrite,
            expected_sha256: input.expected_sha256,
            deadline_ms: input.deadline_ms,
        });
        match self
            .call("edit_pdf", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::DocumentWritten(written) => Ok(Json(written)),
            other => Err(refused(unexpected_response("document_written", &other))),
        }
    }
}
