//! PDF: `read_pdf`, `write_pdf`, `edit_pdf` (pattern D1). Built in DOC2
//! (`.ai/dev/plans/documents.md`); this front door holds the place so every format has the
//! same folders. It will hold one file per verb (read, write, edit), each with its own
//! tests.
//!
//! Owns: no state; bytes in, bytes out.
//! Serves: nothing yet. DOC2: pages and text (lopdf), a page image (hayro), a PDF from
//! markdown (typst, through `crate::markdown`), and page edits (delete, insert, rotate,
//! merge).
//! Settings: none of its own; the render child's deadline and memory are the broker's
//! `documents` settings (broker.json, deploy-time).
//! Depends on: `crate::markdown` and `crate::fonts` (DOC2), `devagotchi-contracts` for its
//! bounds and refusal codes.
