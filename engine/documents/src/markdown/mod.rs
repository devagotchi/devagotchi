//! Markdown to one block model, shared by the PDF and Word writers so both read markdown the
//! same way. Built in DOC2 (`.ai/dev/plans/documents.md`) on pulldown-cmark events, never with
//! wiki links (RUSTSEC-2026-0414, -0433).
//!
//! Owns: no state.
//! Serves: nothing yet. DOC2: markdown text to blocks (headings, paragraphs, lists, tables,
//! code, images named by path); every text run stays data, never spliced into markup.
//! Settings: none.
//! Depends on: nothing in this crate.
