//! Excel on a machine: `read_xlsx`, `write_xlsx`, `edit_xlsx` (`.ai/patterns/documents.md`,
//! D1). A read pages through one sheet's cells as a compact table; a write makes a new
//! workbook from rows (or a CSV file); an edit writes rows into a range of an existing
//! workbook and changes nothing else in it. Every job runs in the render child under
//! `deadline_ms` (D3); every path the input names is resolved through the machine's grant
//! before the job starts (D2).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{default_render_deadline_ms, default_xlsx_read_rows};

/// `read_xlsx`: one sheet's cells, a window of rows at a time, as a compact table.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct XlsxReadInput {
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
    #[serde(default = "default_xlsx_read_rows")]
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
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// What a formula cell shows in a read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum XlsxValues {
    /// The value the file last computed.
    #[default]
    Cached,
    /// The formula's text, with its `=`.
    Formulas,
    /// Values in `rows`, and each formula in `formulas`.
    Both,
}

/// How a date cell shows in a read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum XlsxDates {
    /// ISO 8601: a date alone when it has no time of day.
    #[default]
    Iso,
    /// Excel's serial day number.
    Serial,
}

/// What `read_xlsx` read.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct XlsxContent {
    /// The workbook's canonical path.
    pub path: String,
    /// The sheet read.
    pub sheet: String,
    /// Every sheet, in the workbook's order, with the rows and columns it uses (from A1 to
    /// its last cell holding a value).
    pub sheets: Vec<XlsxSheet>,
    /// The cells this answer holds (`A1:C10`); empty when it holds none.
    pub range: String,
    /// The first row in `rows`, counted from 1 as Excel numbers rows (0 when none).
    pub from_row: u32,
    /// The cells, a row per line, as CSV (RFC 4180): a cell holding a comma, a quote or a
    /// line break is quoted, a quote doubled; an empty cell is empty. Numbers are as stored
    /// (`3`, `0.25`), booleans `TRUE`/`FALSE`, errors as Excel shows them (`#DIV/0!`).
    pub rows: String,
    /// With `values: both`, each formula among these cells, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formulas: Vec<XlsxFormula>,
    /// Pass as `offset` to read on; absent once the range's last row was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<u32>,
    /// The answer stopped at its size bound inside a row: that row is cut, and `next_offset`
    /// goes past it (read fewer columns to see all of it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
    /// The merged ranges that touch these cells (`A1:B2`); a merged range's value is in its
    /// first cell.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merged: Vec<String>,
    /// SHA-256 of the whole file: pass it as `expected_sha256` to edit_xlsx.
    pub sha256: String,
}

/// One sheet of a workbook, and the rows and columns it uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct XlsxSheet {
    pub name: String,
    pub rows: u32,
    pub cols: u32,
}

/// A formula cell, as `values: both` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct XlsxFormula {
    /// The cell (`C4`).
    pub cell: String,
    /// The formula, with its `=`.
    pub formula: String,
}

/// One cell a write or an edit puts: a number, a boolean, text, or null for none. Text that
/// starts with `=` is a formula unless `literal_strings`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum XlsxCell {
    Bool(bool),
    Number(f64),
    Text(String),
}

/// A sheet a write makes: its name and its rows, from A1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct XlsxSheetRows {
    /// The sheet's name: 1 to 31 characters, none of `[ ] : * ? / \`, unique in the workbook
    /// ignoring case.
    pub name: String,
    /// The rows, from row 1; each row's cells from column A. null leaves a cell empty.
    #[serde(default)]
    pub rows: Vec<Vec<Option<XlsxCell>>>,
}

/// `write_xlsx`: a new workbook, its sheets in the order given.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct XlsxWriteInput {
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
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// `edit_xlsx`: rows written into a range of an existing workbook, in place or into
/// `output_path`. Only that sheet (and the shared strings) change; every other part of the
/// file (charts, comments, images, styles, other sheets) is kept byte for byte.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct XlsxEditInput {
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
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}
