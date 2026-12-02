//! The Excel tools: each names the machine and passes the request to its broker through
//! `Hub::call`. The inputs are the contracts' fields, flat, with `machine` first, and the
//! account hub's `idempotency_key`, as the file and PDF tools have it; the parity test
//! (`machines/tests/parity.rs`) holds them to the local tools' schemas and words.

use devagotchi_contracts::{
    DocumentRefusal, DocumentWritten, RequestBody, ResponseBody, XlsxCell, XlsxContent, XlsxDates,
    XlsxEditInput, XlsxReadInput, XlsxSheetRows, XlsxValues, XlsxWriteInput, describe,
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use super::super::mcp::refused;
use crate::mcp::{FileRetryKey, Hub, unexpected_response};

/// `read_xlsx`: one sheet's cells, a window of rows at a time, as a compact table.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadXlsxOnMachine {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The workbook (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// The sheet to read, by name (default the first). A sheet named in `range` wins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    /// The cells to read: `Sheet!A1:C10`, `'My sheet'!B2:D40`, `A1:C10` (in `sheet`), or a
    /// sheet's name alone for the whole sheet. Default: the whole sheet, from A1 to its last
    /// cell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    /// The first row of the range to read, counted from 0 (default 0).
    #[serde(default)]
    pub offset: u32,
    /// How many rows to read, 1..=1000 (default 100). `next_offset` says where to go on.
    #[serde(default = "devagotchi_contracts::default_xlsx_read_rows")]
    pub length: u32,
    /// What a formula cell shows: its `cached` value (the default: what the file last
    /// computed), its `formulas` text (`=SUM(A1:A3)`), or `both` (values in `rows`, formulas
    /// listed in `formulas`).
    #[serde(default)]
    pub values: XlsxValues,
    /// How a date shows: `iso` (`2026-12-02`, `2026-12-02T09:30:00`; the default) or `serial`
    /// (Excel's day number, `46358`).
    #[serde(default)]
    pub dates: XlsxDates,
    /// The longest the read may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "devagotchi_contracts::default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// `write_xlsx`: a new workbook, its sheets in the order given.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WriteXlsxOnMachine {
    /// Stable retry key required for account-backed mutations; reuse after a lost response.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The workbook to write (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// The sheets, in order. With `source_path`, at most one, with no rows: it names the
    /// sheet the CSV fills.
    #[serde(default)]
    pub sheets: Vec<XlsxSheetRows>,
    /// A CSV file (UTF-8, RFC 4180) whose rows fill the workbook's one sheet, for content
    /// larger than one call carries. Its cells are text, numbers where a cell is a plain
    /// number, and formulas where one starts with `=` (unless `literal_strings`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    /// Write text starting with `=` as text, never as a formula.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub literal_strings: bool,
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

/// `edit_xlsx`: rows written into a range of an existing workbook, in place or into
/// `output_path`. Only that sheet (and the shared strings) change; every other part of the
/// file (charts, comments, images, styles, other sheets) is kept byte for byte.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditXlsxOnMachine {
    /// Stable retry key required for account-backed mutations; reuse after a lost response.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The workbook to change (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// Where the rows go: `Sheet!B2` (from that cell), `Sheet!A1:C10` (from its first cell,
    /// and no row or column past it), or a sheet's name alone (from A1). Quote a name with
    /// spaces: `'My sheet'!A1`.
    pub range: String,
    /// The rows to write, from the range's first cell. A value replaces the cell's value and
    /// keeps its style; null empties a cell, keeping its style.
    pub rows: Vec<Vec<Option<XlsxCell>>>,
    /// Write text starting with `=` as text, never as a formula.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub literal_strings: bool,
    /// Write the result here instead of replacing `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_path: Option<String>,
    /// Replace a file already at `output_path`; without it an existing one is refused.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overwrite: bool,
    /// The SHA-256 `path` was read at (read_xlsx's `sha256`): a file changed since is not
    /// edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    /// The longest the edit may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "devagotchi_contracts::default_render_deadline_ms")]
    pub deadline_ms: u64,
}

#[tool_router(router = xlsx_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "read_xlsx",
        description = describe::READ_XLSX,
        title = "Read an Excel workbook on a machine",
        annotations(
            title = "Read an Excel workbook on a machine",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn read_xlsx(
        &self,
        Parameters(input): Parameters<ReadXlsxOnMachine>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<XlsxContent>, Json<DocumentRefusal>> {
        let body = RequestBody::XlsxRead(XlsxReadInput {
            path: input.path,
            sheet: input.sheet,
            range: input.range,
            offset: input.offset,
            length: input.length,
            values: input.values,
            dates: input.dates,
            deadline_ms: input.deadline_ms,
        });
        match self
            .call("read_xlsx", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::Xlsx(content) => Ok(Json(content)),
            other => Err(refused(unexpected_response("xlsx", &other))),
        }
    }

    #[tool(
        name = "write_xlsx",
        description = describe::WRITE_XLSX,
        title = "Write an Excel workbook on a machine",
        annotations(
            title = "Write an Excel workbook on a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn write_xlsx(
        &self,
        Parameters(input): Parameters<WriteXlsxOnMachine>,
        mut context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        context
            .extensions
            .insert(FileRetryKey(input.idempotency_key));
        let body = RequestBody::XlsxWrite(XlsxWriteInput {
            path: input.path,
            sheets: input.sheets,
            source_path: input.source_path,
            literal_strings: input.literal_strings,
            overwrite: input.overwrite,
            expected_sha256: input.expected_sha256,
            deadline_ms: input.deadline_ms,
        });
        match self
            .call("write_xlsx", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::DocumentWritten(written) => Ok(Json(written)),
            other => Err(refused(unexpected_response("document_written", &other))),
        }
    }

    #[tool(
        name = "edit_xlsx",
        description = describe::EDIT_XLSX,
        title = "Edit an Excel workbook's cells on a machine",
        annotations(
            title = "Edit an Excel workbook's cells on a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn edit_xlsx(
        &self,
        Parameters(input): Parameters<EditXlsxOnMachine>,
        mut context: RequestContext<RoleServer>,
    ) -> Result<Json<DocumentWritten>, Json<DocumentRefusal>> {
        context
            .extensions
            .insert(FileRetryKey(input.idempotency_key));
        let body = RequestBody::XlsxEdit(XlsxEditInput {
            path: input.path,
            range: input.range,
            rows: input.rows,
            literal_strings: input.literal_strings,
            output_path: input.output_path,
            overwrite: input.overwrite,
            expected_sha256: input.expected_sha256,
            deadline_ms: input.deadline_ms,
        });
        match self
            .call("edit_xlsx", &input.machine, body, context)
            .await
            .map_err(refused)?
        {
            ResponseBody::DocumentWritten(written) => Ok(Json(written)),
            other => Err(refused(unexpected_response("document_written", &other))),
        }
    }
}
