//! PDF on a machine: `read_pdf`, `write_pdf`, `edit_pdf` (`.ai/patterns/documents.md`, D1).
//! A read pages through the text, a write makes a new PDF from markdown, and an edit changes
//! an existing PDF's pages (delete, insert, rotate, merge), each operation on the result of
//! the one before. Every job runs in the render child under `deadline_ms` (D3); every path
//! the input names is resolved through the machine's grant before the job starts (D2).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    default_include_metadata, default_page_image_width, default_pdf_read_pages,
    default_render_deadline_ms,
};

/// `read_pdf`: text by page, the document's title and author, and optionally one page drawn
/// as a PNG file.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PdfReadInput {
    /// The PDF (absolute, `~/...`, or relative to the workspace).
    pub path: String,
    /// The first page to read, counted from 0; negative counts from the end (-1 is the last
    /// page). Default 0.
    #[serde(default)]
    pub offset: i64,
    /// How many pages to read, 1..=50 (default 10). A page past the end is not an error:
    /// `to` says where the reading stopped and `next_offset` where to go on.
    #[serde(default = "default_pdf_read_pages")]
    pub length: u32,
    /// Also say the document's title and author (default true).
    #[serde(default = "default_include_metadata")]
    pub include_metadata: bool,
    /// Draw one page as a PNG file, to look at with read_image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_image: Option<PdfPageImage>,
    /// The longest the read may take, in milliseconds, 1000..=120000 (default 60000); the
    /// machine's own `documents.deadline_ms` may shorten it.
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// One page drawn as a PNG, written to a new file.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PdfPageImage {
    /// The page to draw, counted from 1.
    pub page: u32,
    /// The PNG file to write (absolute, `~/...`, or relative to the workspace); it must not
    /// exist yet.
    pub into: String,
    /// The image's width in pixels, 16..=4000 (default 1600); the height follows the page.
    #[serde(default = "default_page_image_width")]
    pub width: u32,
}

/// What `read_pdf` read.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PdfContent {
    /// The PDF's canonical path.
    pub path: String,
    /// Pages in the whole document.
    pub total_pages: u32,
    /// The first page read, counted from 1 (0 when nothing was read).
    pub from: u32,
    /// The last page read, counted from 1 (0 when nothing was read).
    pub to: u32,
    /// Each page read, in order, with its text.
    pub pages: Vec<PdfPage>,
    /// Pass as `offset` to read on; absent once the last page was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<i64>,
    /// The document's title, when it names one and `include_metadata` asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The document's author, when it names one and `include_metadata` asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Whether the file is encrypted (one that opens without a password is still read).
    pub encrypted: bool,
    /// SHA-256 of the whole file: pass it as `expected_sha256` to edit_pdf.
    pub sha256: String,
    /// The page drawn as a PNG, when `page_image` asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_image: Option<PageImageWritten>,
}

/// One page's text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PdfPage {
    /// The page, counted from 1.
    pub page: u32,
    /// Its text, as the PDF orders it.
    pub text: String,
    /// The text was cut at the answer's size bound; the rest is not in this answer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
    /// Why this page's text could not be read, when it could not; `text` is then empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<String>,
}

/// The PNG `page_image` wrote.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageImageWritten {
    /// The page drawn, counted from 1.
    pub page: u32,
    /// The PNG's canonical path: read it with read_image.
    pub path: String,
    pub width: u32,
    pub height: u32,
    /// Its size in bytes.
    pub size: u64,
}

/// `write_pdf`: a new PDF from markdown, given inline or as a file.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PdfWriteInput {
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
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// `edit_pdf`: an existing PDF's pages changed, in place or into `output_path`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PdfEditInput {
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
    #[serde(default = "default_render_deadline_ms")]
    pub deadline_ms: u64,
}

/// One change to a PDF's pages. Pages are counted from 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum PdfOperation {
    /// Remove these pages.
    Delete {
        /// The pages to remove, counted from 1.
        pages: Vec<u32>,
    },
    /// Put new pages before page `at` (one past the last page appends them): markdown made
    /// into pages, or every page of another PDF.
    Insert {
        /// The page the new pages go before, counted from 1.
        at: u32,
        /// Markdown to make the new pages from. Give this or `source_path`, not both.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        markdown: Option<String>,
        /// A PDF whose pages are inserted (absolute, `~/...`, or relative to the workspace).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_path: Option<String>,
    },
    /// Turn these pages clockwise.
    Rotate {
        /// The pages to turn, counted from 1.
        pages: Vec<u32>,
        /// Degrees clockwise: 90, 180 or 270 (-90 is 270).
        degrees: i32,
    },
    /// Add every page of another PDF at the end.
    Merge {
        /// The PDF whose pages are added (absolute, `~/...`, or relative to the workspace).
        source_path: String,
    },
}

/// What `write_pdf` and `edit_pdf` wrote (and every document write and edit, pattern D6).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentWritten {
    /// The file's canonical path.
    pub path: String,
    /// Its size in bytes.
    pub size: u64,
    /// SHA-256 of the whole file: pass it as `expected_sha256` next time.
    pub sha256: String,
    /// Whether the file was created.
    pub created: bool,
    /// Pages in the document written (PDF and Word).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<u32>,
    /// Sheets in the workbook written (Excel).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheets: Option<u32>,
    /// Cells the write or edit put (Excel).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cells: Option<u64>,
    /// The part the edit changed (Word: `document`, `header1`, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// How many times the edit replaced its text (Word).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replacements: Option<u32>,
}
