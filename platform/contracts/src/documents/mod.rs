//! Documents on a machine (PDF, Excel, Word; `.ai/machines/patterns/documents.md`): the bounds every
//! reader checks before it trusts a file (D4), the render child's deadline and memory (D3),
//! the refusal codes the family shares with what to do next (D7), and one answer for every
//! write and edit ([`DocumentWritten`], D6). The format's own requests and answers are in its
//! module: `pdf.rs` (DOC2), `xlsx.rs` (DOC3), `docx.rs` (DOC4); `read_file` on a document and
//! `get_file_info`'s facts in `shown.rs` (DOC7) (`.ai/machines/archive/documents-plan.md`).

mod docx;
mod pdf;
mod shown;
mod xlsx;
pub use docx::*;
pub use pdf::*;
pub use shown::*;
pub use xlsx::*;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::BridgeError;

/// Largest document file the broker reads for a job and the child takes in: 64 MiB. The
/// whole file travels to the render child on stdin and is held in memory there, next to
/// what the parser builds from it, so the bound is a sixteenth of the default memory cap
/// ([`DEFAULT_RENDER_MEMORY_MIB`]) and leaves the parser room for several times the input.
/// Office files and PDFs people mail each other sit far below it; one above it is refused
/// `document_too_large`, not read in part.
pub const MAX_DOCUMENT_BYTES: u64 = 64 * 1024 * 1024;

/// Most entries one zip package (`.xlsx`, `.docx`) may list: 10,000. A Word document holds a
/// few dozen parts and a workbook one part per sheet, chart and image, so an honest file
/// stays orders of magnitude under it, while a central directory of millions of tiny
/// entries (each costing the reader memory before any is read) is refused first.
pub const MAX_PACKAGE_ENTRIES: u64 = 10_000;

/// Most bytes one package part may hold once decompressed: 128 MiB, twice
/// [`MAX_DOCUMENT_BYTES`]. Checked against the declared size before anything is allocated,
/// and against the bytes actually inflated (`Read::take`), so a part that declares little
/// and inflates to more is stopped at its declared size. Deflate shrinks XML several times
/// over, so the bound admits an honest sheet larger than the zip it came in; deflate's
/// ceiling (about 1,000 to 1) is what a bomb uses, and it stops here.
pub const MAX_PACKAGE_PART_BYTES: u64 = 2 * MAX_DOCUMENT_BYTES;

/// Most bytes one package may hold once decompressed, all parts together: 512 MiB, eight
/// times [`MAX_DOCUMENT_BYTES`]. The declared total is checked when the package opens and the
/// inflated total on every part read, so many parts each under
/// [`MAX_PACKAGE_PART_BYTES`] cannot add up to a bomb. Half the default memory cap: a job
/// that keeps every part it reads still fits in its child.
pub const MAX_PACKAGE_TOTAL_BYTES: u64 = 8 * MAX_DOCUMENT_BYTES;

/// Deepest element nesting an XML part may have: 256. Office XML nests a few dozen deep at
/// most (a table in a cell in a table is still well under 64), and a reader that walks the
/// tree keeps state per level, so the bound refuses a hostile part long before that state or
/// the stack matter. quick-xml has no depth limit of its own; the readers count.
pub const MAX_XML_DEPTH: u32 = 256;

/// Most pages a PDF may have to be read or edited: 10,000. A report or a book stays far under
/// it; a page tree of millions of tiny pages (each costing the reader memory) is refused
/// `document_limit` first.
pub const MAX_PDF_PAGES: u32 = 10_000;
/// Most bytes one PDF stream may inflate to when it is read: 128 MiB, twice
/// [`MAX_DOCUMENT_BYTES`] (lopdf's `max_decompressed_size`, per stream). A content stream
/// that inflates past it is refused `document_limit`, not allocated.
pub const MAX_PDF_STREAM_BYTES: u64 = 2 * MAX_DOCUMENT_BYTES;
/// Most pages one `read_pdf` answer reads: 50.
pub const MAX_PDF_READ_PAGES: u32 = 50;
/// Pages a `read_pdf` answer reads when the caller names no number: 10.
pub const DEFAULT_PDF_READ_PAGES: u32 = 10;
/// Most bytes of text one `read_pdf` answer carries: 128 KiB, half the answer frame (256 KiB,
/// `MAX_RESPONSE_BYTES`), leaving room for JSON escaping and the rest of the answer. The
/// reading stops at the page that passes it; a single page past it is cut (`truncated`).
pub const MAX_PDF_TEXT_BYTES: usize = 128 * 1024;
/// Most operations one `edit_pdf` applies: 16. Each may bring a file of its own, and a job
/// carries at most 32 files to the render child (the document, its sources, their images).
pub const MAX_PDF_OPERATIONS: usize = 16;
/// Narrowest page image: 16 pixels.
pub const MIN_PAGE_IMAGE_WIDTH: u32 = 16;
/// Widest page image: 4000 pixels, half of what `read_image` admits on a side (8000).
pub const MAX_PAGE_IMAGE_WIDTH: u32 = 4000;
/// A page image's width when the caller names none: 1600 pixels, a page's text readable.
pub const DEFAULT_PAGE_IMAGE_WIDTH: u32 = 1600;
/// Tallest page image: 8000 pixels, what `read_image` admits on a side; a page taller than
/// that at the asked width is drawn narrower.
pub const MAX_PAGE_IMAGE_HEIGHT: u32 = 8000;
/// Largest markdown a writer takes, from a `source_path` file: 4 MiB, a thousand pages of
/// text. Inline markdown is bounded first by the request (64 KiB, `MAX_FRAME_BYTES`).
pub const MAX_MARKDOWN_BYTES: u64 = 4 * 1024 * 1024;
/// Most images one markdown text may show (`![alt](path)`), each read from the machine.
pub const MAX_MARKDOWN_IMAGES: usize = 16;
/// Deepest nesting of lists and quotes in markdown: 32. The writers walk the blocks as a
/// tree, so the bound keeps a hostile nesting from exhausting the stack.
pub const MAX_MARKDOWN_DEPTH: usize = 32;

/// Rows in a sheet, Excel's grid: 1,048,576. A cell past it does not exist; a write, an edit
/// or a range that names one is refused `document_limit`.
pub const MAX_XLSX_ROWS: u32 = 1_048_576;
/// Columns in a sheet, Excel's grid: 16,384, A to XFD. A cell past XFD does not exist; a
/// write, an edit or a range that names one is refused `document_limit`.
pub const MAX_XLSX_COLUMNS: u32 = 16_384;
/// Most sheets a workbook may have to be read or written: 256. A workbook people keep stays far
/// under it; one of thousands of sheets (each costing the reader a part) is refused first.
pub const MAX_XLSX_SHEETS: usize = 256;
/// Most rows one `read_xlsx` answer reads: 1000.
pub const MAX_XLSX_READ_ROWS: u32 = 1000;
/// Rows a `read_xlsx` answer reads when the caller names no number: 100.
pub const DEFAULT_XLSX_READ_ROWS: u32 = 100;
/// Most bytes of table one `read_xlsx` answer carries: 128 KiB, half the answer frame, as
/// for a PDF's text ([`MAX_PDF_TEXT_BYTES`]). The reading stops at the row that passes it; a
/// single row past it is cut (`truncated`).
pub const MAX_XLSX_TEXT_BYTES: usize = 128 * 1024;
/// Most cells one write or edit puts: 1,000,000. A CSV at [`MAX_XLSX_SOURCE_BYTES`] of short
/// cells stays under it; the writer holds every cell in memory until it saves, so the bound
/// keeps a job inside its child.
pub const MAX_XLSX_WRITE_CELLS: usize = 1_000_000;
/// Most characters one cell's text may hold: 32,767, Excel's own limit.
pub const MAX_XLSX_CELL_CHARS: usize = 32_767;
/// Largest CSV a `write_xlsx` takes from `source_path`: 16 MiB. Inline rows are bounded first
/// by the request (64 KiB, `MAX_FRAME_BYTES`).
pub const MAX_XLSX_SOURCE_BYTES: u64 = 16 * 1024 * 1024;

/// Most blocks (outline) or lines (text, XML) one `read_docx` answer reads: 1000.
pub const MAX_DOCX_READ_ITEMS: u32 = 1000;
/// Blocks or lines a `read_docx` answer reads when the caller names no number: 200.
pub const DEFAULT_DOCX_READ_ITEMS: u32 = 200;
/// Most bytes of text one `read_docx` answer carries: 128 KiB, half the answer frame, as for
/// a PDF's text ([`MAX_PDF_TEXT_BYTES`]). The reading stops at the block or line that passes
/// it; a single one past it is cut (`truncated`).
pub const MAX_DOCX_TEXT_BYTES: usize = 128 * 1024;
/// Most bytes one image a `write_docx` embeds may hold: 16 MiB. The images travel to the
/// render child with the markdown, all of them under the frame's bound.
pub const MAX_DOCX_IMAGE_BYTES: u64 = 16 * 1024 * 1024;

/// The blocks or lines a `read_docx` reads when the caller names no number (serde's
/// default).
pub fn default_docx_read_items() -> u32 {
    DEFAULT_DOCX_READ_ITEMS
}
/// The part a `read_docx` or `edit_docx` names when the caller names none: the body.
pub fn default_docx_part() -> String {
    "document".to_owned()
}
/// The rows a `read_xlsx` reads when the caller names no number (serde's default).
pub fn default_xlsx_read_rows() -> u32 {
    DEFAULT_XLSX_READ_ROWS
}
/// The pages a `read_pdf` reads when the caller names no number (serde's default).
pub fn default_pdf_read_pages() -> u32 {
    DEFAULT_PDF_READ_PAGES
}
/// `read_pdf` says the title and author unless asked not to (serde's default).
pub fn default_include_metadata() -> bool {
    true
}
/// A page image's width when the caller names none (serde's default).
pub fn default_page_image_width() -> u32 {
    DEFAULT_PAGE_IMAGE_WIDTH
}

/// How long a render job may run when the request names no deadline: 60 s, half of
/// [`MAX_RENDER_DEADLINE_MS`]. A stuck job frees its caller within a minute. A 20-page
/// document compiles far inside it (measured at DOC2, `.ai/machines/archive/documents-plan.md`).
pub const DEFAULT_RENDER_DEADLINE_MS: u64 = 60_000;
/// Shortest deadline a request or the broker's `documents.deadline_ms` may set: 1 s, the
/// time a child takes to start and answer at all on a loaded machine.
pub const MIN_RENDER_DEADLINE_MS: u64 = 1_000;
/// Longest a render job may run: 120 s, then it is killed and refused `render_timeout`. A
/// document request holds its caller (and the hub's call) for its deadline, as
/// `operation_wait` holds for its timeout (pattern D3), so this is also the longest such a
/// request is held. It is the write-pdf plan's deadline (its section 9), kept until DOC2
/// measures a real compile.
pub const MAX_RENDER_DEADLINE_MS: u64 = 120_000;

/// Memory the render child may use when the broker's settings name none: 1 GiB (Linux
/// `RLIMIT_AS`, a Windows Job Object's process memory limit). Sixteen times
/// [`MAX_DOCUMENT_BYTES`], the room a parser or the PDF engine needs for a large input;
/// a child past it fails (`render_failed`), the broker does not.
pub const DEFAULT_RENDER_MEMORY_MIB: u64 = 1024;
/// Least memory `documents.memory_mib` may give the child: 256 MiB. Under it the child's own
/// runtime (thread stacks, allocator arenas) leaves a job too little to be worth starting.
pub const MIN_RENDER_MEMORY_MIB: u64 = 256;
/// Most memory `documents.memory_mib` may give the child: 16 GiB. The cap exists so a
/// hostile file cannot take the machine's memory; past this it would not protect anything.
pub const MAX_RENDER_MEMORY_MIB: u64 = 16 * 1024;

/// The render deadline a request without one gets (serde's default).
pub fn default_render_deadline_ms() -> u64 {
    DEFAULT_RENDER_DEADLINE_MS
}
/// A request's `deadline_ms` within the contract's bounds: what `held_for` holds a document
/// request for, and the most the broker gives its render (its own `documents.deadline_ms`
/// may cap it lower).
pub fn render_deadline_ms(asked: u64) -> u64 {
    asked.clamp(MIN_RENDER_DEADLINE_MS, MAX_RENDER_DEADLINE_MS)
}
/// The child's memory when broker.json names none (serde's default).
pub fn default_render_memory_mib() -> u64 {
    DEFAULT_RENDER_MEMORY_MIB
}

/// The document is larger than [`MAX_DOCUMENT_BYTES`] (or a written result would be).
pub const REFUSAL_DOCUMENT_TOO_LARGE: &str = "document_too_large";
/// The bytes are not a well-formed document of the format: truncated, corrupt, or
/// inconsistent with themselves (a zip whose headers disagree, a part that inflates past its
/// declared size).
pub const REFUSAL_DOCUMENT_DAMAGED: &str = "document_damaged";
/// The document is encrypted or password protected.
pub const REFUSAL_DOCUMENT_ENCRYPTED: &str = "document_encrypted";
/// The document passes one of the `MAX_*` bounds above; the message names the bound.
pub const REFUSAL_DOCUMENT_LIMIT: &str = "document_limit";
/// The document uses something this build does not read (a compression method, a format);
/// the message names it.
pub const REFUSAL_FORMAT_UNSUPPORTED: &str = "format_unsupported";
/// The render child failed: it crashed, passed its memory cap, or answered nothing usable.
pub const REFUSAL_RENDER_FAILED: &str = "render_failed";
/// The render child passed its deadline and was killed.
pub const REFUSAL_RENDER_TIMEOUT: &str = "render_timeout";
/// The font pack is not where the machine looks, a file it lists is missing, or a role has
/// no face.
pub const REFUSAL_FONTS_MISSING: &str = "fonts_missing";
/// The font pack's `fonts.json` cannot be read: too large, not its schema, or naming a path
/// outside the pack.
pub const REFUSAL_FONTS_DAMAGED: &str = "fonts_damaged";

/// A document tool's refusal: the broker's code and message, and what to do next. The broker
/// answers `{code, message}`; both tool surfaces take `next` from here ([`Self::of`]), as
/// they take a settings refusal's from `ConfigRefusal::of` (pattern D7).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentRefusal {
    pub code: String,
    pub message: String,
    /// What to do instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

impl DocumentRefusal {
    /// `error`, with its next step.
    pub fn of(error: BridgeError) -> Self {
        let next = match error.code.as_str() {
            REFUSAL_DOCUMENT_TOO_LARGE => Some(format!(
                "Documents up to {MAX_DOCUMENT_BYTES} bytes are read here; split the file on the machine with run."
            )),
            REFUSAL_DOCUMENT_DAMAGED => Some(
                "The bytes are not a readable document of this format; check the file with get_file_info, or make it again."
                    .to_owned(),
            ),
            REFUSAL_DOCUMENT_ENCRYPTED => Some(
                "The file needs a password; remove it on the machine with run, then read the copy."
                    .to_owned(),
            ),
            REFUSAL_DOCUMENT_LIMIT => Some(
                "The message names the bound; ask for less at once (fewer pages, fewer operations), or split the file."
                    .to_owned(),
            ),
            REFUSAL_FORMAT_UNSUPPORTED => Some(
                "This build does not read what the message names; convert the file on the machine with run.".to_owned(),
            ),
            REFUSAL_RENDER_FAILED => Some(
                "The job's child process failed, often past its memory cap; try a smaller document, or ask the machine's operator to raise documents.memory_mib in broker.json."
                    .to_owned(),
            ),
            REFUSAL_RENDER_TIMEOUT => Some(format!(
                "Pass a longer deadline_ms (at most {MAX_RENDER_DEADLINE_MS}; the machine's documents.deadline_ms may cap it lower), or split the work."
            )),
            // Documents commit through the file domain's write, so its busy refusal reaches here.
            crate::REFUSAL_FILE_BUSY => Some(crate::FILE_BUSY_NEXT.to_owned()),
            REFUSAL_FONTS_MISSING | REFUSAL_FONTS_DAMAGED => Some(
                "A font directory the machine's operator added in broker.json's documents.fonts_dirs is missing or broken: ask them to fix or remove it (the built-in fonts need nothing)."
                    .to_owned(),
            ),
            _ => None,
        };
        Self {
            code: error.code,
            message: error.message,
            next,
        }
    }
}

// The bounds hold each other up; a change that breaks one of these breaks the reasoning in
// the doc comments above.
const _: () = assert!(MAX_DOCUMENT_BYTES <= MAX_PACKAGE_PART_BYTES);
const _: () = assert!(MAX_PACKAGE_PART_BYTES <= MAX_PACKAGE_TOTAL_BYTES);
const _: () = assert!(MAX_PACKAGE_TOTAL_BYTES <= DEFAULT_RENDER_MEMORY_MIB * 1024 * 1024);
const _: () = assert!(MIN_RENDER_DEADLINE_MS <= DEFAULT_RENDER_DEADLINE_MS);
const _: () = assert!(DEFAULT_RENDER_DEADLINE_MS <= MAX_RENDER_DEADLINE_MS);
const _: () = assert!(MIN_RENDER_MEMORY_MIB <= DEFAULT_RENDER_MEMORY_MIB);
const _: () = assert!(DEFAULT_RENDER_MEMORY_MIB <= MAX_RENDER_MEMORY_MIB);
const _: () = assert!(DEFAULT_PDF_READ_PAGES <= MAX_PDF_READ_PAGES);
const _: () = assert!(MIN_PAGE_IMAGE_WIDTH <= DEFAULT_PAGE_IMAGE_WIDTH);
const _: () = assert!(DEFAULT_PAGE_IMAGE_WIDTH <= MAX_PAGE_IMAGE_WIDTH);
const _: () = assert!(MAX_PAGE_IMAGE_WIDTH <= MAX_PAGE_IMAGE_HEIGHT);
const _: () = assert!(MAX_MARKDOWN_BYTES <= MAX_DOCUMENT_BYTES);
const _: () = assert!(DEFAULT_XLSX_READ_ROWS <= MAX_XLSX_READ_ROWS);
const _: () = assert!(MAX_XLSX_SOURCE_BYTES <= MAX_DOCUMENT_BYTES);
const _: () = assert!(DEFAULT_DOCX_READ_ITEMS <= MAX_DOCX_READ_ITEMS);
const _: () = assert!(MAX_DOCX_IMAGE_BYTES <= MAX_DOCUMENT_BYTES);

#[cfg(test)]
mod tests;
