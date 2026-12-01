//! Documents on a machine (PDF, Excel, Word; `.ai/patterns/documents.md`): the bounds every
//! reader checks before it trusts a file (D4), the render child's deadline and memory (D3),
//! and the refusal codes the family shares (D7).
//!
//! The request and answer types (`PdfReadInput`, `DocumentWritten`, ...) and the refusal
//! table with its `next` arrive with the tools (DOC2 to DOC4 of
//! `.ai/dev/plans/documents.md`). Until then nothing here is on the wire: these are the
//! numbers and words the format crate (`engine/documents`) and the broker both compare.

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

/// How long a render job may run when the request names no deadline: 60 s, half of
/// [`MAX_RENDER_DEADLINE_MS`]. A stuck job frees its caller within a minute. No compile time
/// has been measured yet; DOC2 measures a 20-page document and revisits this number.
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

// The bounds hold each other up; a change that breaks one of these breaks the reasoning in
// the doc comments above.
const _: () = assert!(MAX_DOCUMENT_BYTES <= MAX_PACKAGE_PART_BYTES);
const _: () = assert!(MAX_PACKAGE_PART_BYTES <= MAX_PACKAGE_TOTAL_BYTES);
const _: () = assert!(MAX_PACKAGE_TOTAL_BYTES <= DEFAULT_RENDER_MEMORY_MIB * 1024 * 1024);
const _: () = assert!(MIN_RENDER_DEADLINE_MS <= DEFAULT_RENDER_DEADLINE_MS);
const _: () = assert!(DEFAULT_RENDER_DEADLINE_MS <= MAX_RENDER_DEADLINE_MS);
const _: () = assert!(MIN_RENDER_MEMORY_MIB <= DEFAULT_RENDER_MEMORY_MIB);
const _: () = assert!(DEFAULT_RENDER_MEMORY_MIB <= MAX_RENDER_MEMORY_MIB);

#[cfg(test)]
mod tests;
