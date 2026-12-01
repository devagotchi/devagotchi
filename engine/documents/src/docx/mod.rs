//! Word: `read_docx`, `write_docx`, `edit_docx` (pattern D1). Built in DOC4
//! (`.ai/dev/plans/documents.md`); this front door holds the place so every format has the
//! same folders. It will hold one file per verb (read, write, edit), each with its own
//! tests.
//!
//! Owns: no state; bytes in, bytes out.
//! Serves: nothing yet. DOC4: the outline, text and the byte-lossless XML view of a part, a
//! new document from markdown (`crate::markdown`), and an exact XML replace that patches one
//! part and copies every other part byte for byte (`crate::package`).
//! Settings: none of its own; the render child's deadline and memory are the broker's
//! `documents` settings (broker.json, deploy-time).
//! Depends on: `crate::package` and `crate::markdown` (DOC4), `devagotchi-contracts` for its
//! bounds and refusal codes.
