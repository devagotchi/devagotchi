//! `read_file` on a document (`.ai/machines/patterns/documents.md` D1, the documents plan's DOC7): a
//! `.pdf`, `.xlsx` or `.docx` is read with its format's reader in the render child and shown in
//! the cheapest representation that keeps what the model needs. A PDF page is its text when
//! its text layer is usable, else a page image sized to [`MAX_VISUAL_TOKENS`]; a workbook is its
//! rows as CSV; a Word document its outline or text. Every part says what it is shown as and
//! what it costs ([`text_tokens`], [`visual_tokens`]; the token-economy plan, TOK5).
//! `get_file_info` on a document adds what it holds ([`DocumentFacts`]).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::XlsxSheet;
use crate::{FileInfoInput, FileReadInput};

/// The side of the square a model counts an image in: Claude charges one visual token per
/// started 28 by 28 pixel patch (platform.claude.com, vision).
pub const VISUAL_PATCH_PIXELS: u32 = 28;
/// Most visual tokens one page image costs: the standard tier's 1,568 (TOK5).
pub const MAX_VISUAL_TOKENS: u64 = 1568;
/// Longest side of a page image: 1,568 pixels, past which the model scales an image down.
pub const MAX_VISUAL_EDGE: u32 = 1568;
/// Most visual tokens and longest side of an image on the high-resolution tier (Claude 4.7 and
/// later): what `read_image` with `fidelity: high` allows (TOK5).
pub const HIGH_VISUAL_TOKENS: u64 = 4784;
pub const HIGH_VISUAL_EDGE: u32 = 2576;

/// What an image is sized for: the `standard` tier (1,568 visual tokens, the default) or the
/// `high`-resolution one (4,784). The variants carry no doc comment, so a schema writes them as
/// a plain `enum`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImageFidelity {
    #[default]
    Standard,
    High,
}
/// Most bytes of text and base64 image one `read_file` on a document answers: 192 KiB of the
/// answer frame's 256 KiB (`MAX_RESPONSE_BYTES`), leaving room for JSON escaping and the rest.
/// A page that does not fit is left for the next call (`next_offset`); a first page image too
/// large for it is drawn smaller.
pub const MAX_SHOWN_BYTES: usize = 192 * 1024;

/// Visual tokens of a `width` by `height` image: ⌈w/28⌉ × ⌈h/28⌉, exact.
pub fn visual_tokens(width: u32, height: u32) -> u64 {
    u64::from(width.div_ceil(VISUAL_PATCH_PIXELS)) * u64::from(height.div_ceil(VISUAL_PATCH_PIXELS))
}

/// Estimated tokens of `text`: one per four characters, rounded up (an estimate; no tokenizer
/// runs here, TOK1).
pub fn text_tokens(text: &str) -> u64 {
    (text.chars().count() as u64).div_ceil(4)
}

/// The documents `read_file` reads itself, by the path's extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DocumentFormat {
    Pdf,
    Xlsx,
    Docx,
}

impl DocumentFormat {
    /// The format `path` names by its extension (any case), when it is a document.
    pub fn of(path: &str) -> Option<Self> {
        let (_, extension) = path.rsplit_once('.')?;
        if extension.contains(['/', '\\']) {
            return None;
        }
        match extension.to_ascii_lowercase().as_str() {
            "pdf" => Some(Self::Pdf),
            "xlsx" => Some(Self::Xlsx),
            "docx" => Some(Self::Docx),
            _ => None,
        }
    }
}

/// How `read_file` shows a document; other files ignore it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
// Each option is told in the doc of the field that takes a ReadAs, so a tool's schema says it once.
pub enum ReadAs {
    // The cheapest that keeps what is there: a PDF page's text when it is usable, else its
    // image; a workbook's rows; a Word document's outline.
    #[default]
    Auto,
    // Text only: every PDF page's text, a Word document's text.
    Text,
    // Every PDF page as an image (a PDF only).
    Images,
}

impl ReadAs {
    pub fn is_auto(&self) -> bool {
        *self == Self::Auto
    }
}

impl FileReadInput {
    /// The document this read names, when it names one.
    pub fn document(&self) -> Option<DocumentFormat> {
        DocumentFormat::of(&self.path)
    }
    /// A document is read in the render child and holds for its deadline (D3), as the
    /// document tools do; any other file adds nothing.
    pub fn held_for(&self) -> std::time::Duration {
        held(self.document().is_some())
    }
}

impl FileInfoInput {
    /// The document this names, when it names one: its facts come from the render child.
    pub fn document(&self) -> Option<DocumentFormat> {
        DocumentFormat::of(&self.path)
    }
    pub fn held_for(&self) -> std::time::Duration {
        held(self.document().is_some())
    }
}

fn held(document: bool) -> std::time::Duration {
    if document {
        std::time::Duration::from_millis(super::DEFAULT_RENDER_DEADLINE_MS)
    } else {
        std::time::Duration::ZERO
    }
}

/// What `read_file` showed of a document.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentShown {
    /// The document's canonical path.
    pub path: String,
    pub format: DocumentFormat,
    /// Pages (PDF), rows the sheet uses (Excel), or blocks (outline) or lines (text) of the
    /// body (Word), in the whole document.
    pub total: u32,
    /// Pass as `offset` to read on; absent once the last was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<i64>,
    /// What was shown, in order: a part per PDF page, one for a workbook's rows or a Word
    /// document's outline or text.
    pub parts: Vec<ShownPart>,
    /// The estimated tokens of every part together.
    pub tokens: u64,
    /// What the answer left out or changed, and why (a header repeated on every page).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// A workbook: the sheet read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    /// A workbook: the cells shown (`A1:C10`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    /// A workbook: every sheet, with the rows and columns it uses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sheets: Vec<XlsxSheet>,
    /// SHA-256 of the whole file: the guard for edit_pdf, edit_xlsx or edit_docx.
    pub sha256: String,
}

/// What a part was shown as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ShownAs {
    Text,
    Image,
    /// A workbook's cells, a row per line, as CSV.
    Rows,
    /// A Word document's blocks, one a line: `index kind/style: text`.
    Outline,
}

/// One part of a document as shown.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShownPart {
    /// The PDF page, counted from 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(rename = "as")]
    pub shown_as: ShownAs,
    /// Why `auto` showed this page as an image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ShownImage>,
    /// Its estimated tokens: text ⌈chars/4⌉, an image ⌈w/28⌉ × ⌈h/28⌉.
    pub tokens: u64,
    /// The text was cut at the answer's size bound.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
}

/// A page image. The tool surfaces hand `data` to the model as image content, not as text.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShownImage {
    /// `image/png` or `image/jpeg`.
    pub mime_type: String,
    pub width: u32,
    pub height: u32,
    /// The image, base64; empty once a surface has moved it into its own content.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub data: String,
}

/// What a document holds, as `get_file_info` adds it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentFacts {
    /// A PDF's pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<u32>,
    /// A workbook's sheets, with the rows and columns each uses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sheets: Vec<XlsxSheet>,
    /// A Word document's paragraphs in its body (headings and list items count).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paragraphs: Option<u32>,
    /// A Word document's tables in its body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tables: Option<u32>,
    /// Why the document could not be read for these (`code: message`); the rest of the
    /// file's information stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<String>,
}
