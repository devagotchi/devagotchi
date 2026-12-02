//! The Word tools: each names the machine and passes the request to its broker through
//! `Hub::call`. The inputs are the contracts' fields, flat, with `machine` first, and the
//! account hub's `idempotency_key`, as the file, PDF and Excel tools have it; the parity test
//! (`machines/tests/parity.rs`) holds them to the local tools' schemas and words.

use devagotchi_contracts::{
    DocumentRefusal, DocumentWritten, DocxContent, DocxEditInput, DocxMode, DocxReadInput,
    DocxWriteInput, RequestBody, ResponseBody, describe,
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use super::super::mcp::refused;
use crate::mcp::{FileRetryKey, Hub, unexpected_response};

/// `read_docx`: one part of a document, a window at a time.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadDocxOnMachine {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The document (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// What to show: `outline` (each block of the part with its index, kind, style and text;
    /// the default), `text` (the part as plain text, a line per paragraph, headings with `#`,
    /// list items with `-`, table rows as `| a | b |`), or `xml` (the part's XML, an element a
    /// line: what edit_docx's old_xml matches).
    #[serde(default)]
    pub mode: DocxMode,
    /// The part to read: `document` (the body, the default), or a header or footer by the
    /// name `parts` lists (`header1`, `footer2`).
    #[serde(default = "devagotchi_contracts::default_docx_part")]
    pub part: String,
    /// The first block the outline lists (not its index) or line (text, xml) to read, counted
    /// from 0; negative counts from the end (-1 is the last). Default 0.
    #[serde(default)]
    pub offset: i64,
    /// How many blocks or lines to read, 1..=1000 (default 200). `next_offset` says where to
    /// go on.
    #[serde(default = "devagotchi_contracts::default_docx_read_items")]
    pub length: u32,
    /// The longest the read may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "devagotchi_contracts::default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// `write_docx`: a new Word document from markdown, given inline or as a file.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WriteDocxOnMachine {
    /// Stable retry key required for account-backed mutations; reuse after a lost response.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The document to write (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// The content, as markdown: headings, paragraphs, emphasis, lists, tables, code, quotes,
    /// links, images (`![alt](path)`, PNG, JPEG or GIF read from the machine's files) and page
    /// breaks (`<div style="page-break-before: always"></div>`, `<!-- pagebreak -->` or a
    /// line `\pagebreak`). Give this or `source_path`, not both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markdown: Option<String>,
    /// A markdown file to make the document from, for content larger than one call carries;
    /// an image path in it is relative to that file's directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    /// The document's title, in its properties.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The document's author, in its properties.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Replace a file already at `path`; without it an existing file is refused.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overwrite: bool,
    /// The SHA-256 the existing file was read at: a file changed since is not replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    /// The longest the write may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "devagotchi_contracts::default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// `edit_docx`: exact XML replaced in one part of an existing document, in place or into
/// `output_path`. Only that part changes; every other part (styles, numbering, images,
/// the other headers and footers) is kept byte for byte, and so is every byte of the part
/// outside the text replaced.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditDocxOnMachine {
    /// Stable retry key required for account-backed mutations; reuse after a lost response.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The document to change (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// The part to change: `document` (the body, the default), or a header or footer by the
    /// name read_docx's `parts` lists.
    #[serde(default = "devagotchi_contracts::default_docx_part")]
    pub part: String,
    /// The XML to replace, exactly as read_docx shows it with `mode: xml` (one or more whole
    /// lines, or text within a line; the indentation the view adds may be left out of a
    /// line's start).
    pub old_xml: String,
    /// What replaces it, in the same form: a line break is dropped, and so is the indentation
    /// after it before a tag, so the view's lines may be copied and changed. The part must
    /// still be well-formed XML, or nothing is changed.
    pub new_xml: String,
    /// How many times `old_xml` must occur in the part (default 1); any other count changes
    /// nothing.
    #[serde(default = "devagotchi_contracts::default_replacements")]
    pub expected_replacements: u32,
    /// Write the result here instead of replacing `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_path: Option<String>,
    /// Replace a file already at `output_path`; without it an existing one is refused.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overwrite: bool,
    /// The SHA-256 `path` was read at (read_docx's `sha256`): a file changed since is not
    /// edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    /// The longest the edit may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "devagotchi_contracts::default_render_deadline_ms")]
    pub deadline_ms: u64,
}

#[tool_router(router = docx_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "read_docx",
        description = describe::READ_DOCX,
        title = "Read a Word document on a machine",
        annotations(
            title = "Read a Word document on a machine",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn read_docx(
        &self,
        Parameters(input): Parameters<ReadDocxOnMachine>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<DocxContent>, Json<DocumentRefusal>> {
        let body = RequestBody::DocxRead(DocxReadInput {
            path: input.path,
            mode: input.mode,
            part: input.part,
            offset: input.offset,
            length: input.length,
            deadline_ms: input.deadline_ms,
        });
        match self
            .call("read_docx", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::Docx(content) => Ok(Json(content)),
            other => Err(refused(unexpected_response("docx", &other))),
        }
    }

    #[tool(
        name = "write_docx",
        description = describe::WRITE_DOCX,
        title = "Write a Word document on a machine",
        annotations(
            title = "Write a Word document on a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn write_docx(
        &self,
        Parameters(input): Parameters<WriteDocxOnMachine>,
        mut context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        context
            .extensions
            .insert(FileRetryKey(input.idempotency_key));
        let body = RequestBody::DocxWrite(DocxWriteInput {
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
            .call("write_docx", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::DocumentWritten(written) => Ok(Json(written)),
            other => Err(refused(unexpected_response("document_written", &other))),
        }
    }

    #[tool(
        name = "edit_docx",
        description = describe::EDIT_DOCX,
        title = "Edit a Word document's XML on a machine",
        annotations(
            title = "Edit a Word document's XML on a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn edit_docx(
        &self,
        Parameters(input): Parameters<EditDocxOnMachine>,
        mut context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        context
            .extensions
            .insert(FileRetryKey(input.idempotency_key));
        let body = RequestBody::DocxEdit(DocxEditInput {
            path: input.path,
            part: input.part,
            old_xml: input.old_xml,
            new_xml: input.new_xml,
            expected_replacements: input.expected_replacements,
            output_path: input.output_path,
            overwrite: input.overwrite,
            expected_sha256: input.expected_sha256,
            deadline_ms: input.deadline_ms,
        });
        match self
            .call("edit_docx", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::DocumentWritten(written) => Ok(Json(written)),
            other => Err(refused(unexpected_response("document_written", &other))),
        }
    }
}
