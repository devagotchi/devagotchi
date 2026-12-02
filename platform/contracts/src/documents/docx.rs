//! Word on a machine: `read_docx`, `write_docx`, `edit_docx` (`.ai/patterns/documents.md`,
//! D1). A read shows one part of a document (the body, a header or a footer) as an outline,
//! as plain text, or as the XML an edit matches; a write makes a new document from markdown;
//! an edit replaces exact XML in one part and changes nothing else in the file. Every job
//! runs in the render child under `deadline_ms` (D3); every path the input names is resolved
//! through the machine's grant before the job starts (D2).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{default_docx_part, default_docx_read_items, default_render_deadline_ms};

/// `read_docx`: one part of a document, a window at a time.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocxReadInput {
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
    #[serde(default = "default_docx_part")]
    pub part: String,
    /// The first block the outline lists (not its index) or line (text, xml) to read, counted
    /// from 0; negative counts from the end (-1 is the last). Default 0.
    #[serde(default)]
    pub offset: i64,
    /// How many blocks or lines to read, 1..=1000 (default 200). `next_offset` says where to
    /// go on.
    #[serde(default = "default_docx_read_items")]
    pub length: u32,
    /// The longest the read may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// What a `read_docx` shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DocxMode {
    /// Each block with its index in the part, its kind, style and text.
    #[default]
    Outline,
    /// The text, a line per paragraph.
    Text,
    /// The XML, an element a line, as edit_docx matches it.
    Xml,
}

/// What `read_docx` read.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocxContent {
    /// The document's canonical path.
    pub path: String,
    /// The part read (`document`, `header1`, ...).
    pub part: String,
    /// Every part read_docx shows and edit_docx changes: `document`, then each header and
    /// footer.
    pub parts: Vec<String>,
    /// What this answer shows.
    pub mode: DocxMode,
    /// With `outline`, the blocks read, in order. An empty paragraph is left out, and the
    /// index still counts it: index is the block's place among the part's blocks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<DocxBlock>,
    /// With `text` or `xml`, the lines read, each ending in a line break.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<String>,
    /// The first block (of those the outline lists) or line read, counted from 0.
    pub from: u32,
    /// Blocks the outline lists (empty paragraphs left out), or lines (text, xml), in the
    /// whole part.
    pub total: u32,
    /// Pass as `offset` to read on; absent once the last was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<i64>,
    /// The answer stopped at its size bound inside a block or line: it is cut, and
    /// `next_offset` goes past it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
    /// SHA-256 of the whole file: pass it as `expected_sha256` to edit_docx.
    pub sha256: String,
}

/// One block of a part, as the outline shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocxBlock {
    /// Its place among the part's blocks, counted from 0 (empty paragraphs count).
    pub index: u32,
    pub kind: DocxBlockKind,
    /// The paragraph or table style it names (`Heading1`, `ListParagraph`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Its text: what the document shows, without field codes or tracked deletions. A table
    /// is a row a line, `| a | b |`.
    pub text: String,
    /// Images it shows.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub images: u32,
}

fn is_zero(count: &u32) -> bool {
    *count == 0
}

/// What a block is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DocxBlockKind {
    Paragraph,
    /// A paragraph with a heading or title style, or an outline level.
    Heading,
    /// A paragraph in a numbered or bulleted list.
    ListItem,
    Table,
    /// A content control or another block that holds paragraphs.
    Other,
}

/// `write_docx`: a new Word document from markdown, given inline or as a file.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocxWriteInput {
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
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// `edit_docx`: exact XML replaced in one part of an existing document, in place or into
/// `output_path`. Only that part changes; every other part (styles, numbering, images,
/// the other headers and footers) is kept byte for byte, and so is every byte of the part
/// outside the text replaced.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocxEditInput {
    /// The document to change (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// The part to change: `document` (the body, the default), or a header or footer by the
    /// name read_docx's `parts` lists.
    #[serde(default = "default_docx_part")]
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
    #[serde(default = "crate::default_replacements")]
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
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}
