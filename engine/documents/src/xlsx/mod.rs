//! Excel: `read_xlsx`, `write_xlsx`, `edit_xlsx` (pattern D1). Built in DOC3
//! (`.ai/dev/plans/documents.md`); this front door holds the place so every format has the
//! same folders. It will hold one file per verb (read, write, edit), each with its own
//! tests.
//!
//! Owns: no state; bytes in, bytes out.
//! Serves: nothing yet. DOC3: cells by range (calamine), a new workbook (rust_xlsxwriter),
//! and a range edit that patches only the sheet and shared-strings parts and copies every
//! other part byte for byte (`crate::package`).
//! Settings: none of its own; the render child's deadline and memory are the broker's
//! `documents` settings (broker.json, deploy-time).
//! Depends on: `crate::package` (DOC3), `devagotchi-contracts` for its bounds and refusal
//! codes.
