//! Word: `read_docx`, `write_docx`, `edit_docx` (pattern D1), one file per verb, each with its
//! tests in `tests/`. Bytes in, bytes out: the broker resolves every path and passes the
//! bytes; nothing here reads a file, the environment or a clock (D2).
//!
//! Owns: no state.
//! Serves: [`read::read`] (one part, the body or a header or footer, as an outline with each
//! block's true index, as text, or as the XML view an edit matches); [`write::write`] (a new
//! document from markdown through `crate::markdown`, with Word's heading styles, real
//! numbering, tables, code, page breaks and embedded images); [`edit::edit`] (exact XML
//! replaced in one part, checked well-formed, every other part and every other byte of the
//! part copied as it was, through `crate::package`).
//! Settings: none of its own; the render child's deadline and memory are the broker's
//! `documents` settings (broker.json, deploy-time).
//! Depends on: `crate::package` (the bounded zip), `crate::markdown` (the block model),
//! [`parts`] (which parts are shown), [`view`] (the XML view and where its bytes came from),
//! [`blocks`] (the outline), `xml.rs` (bounded, checked XML); `devagotchi-contracts` for its
//! bounds and refusal codes; quick-xml and zip (pinned in this crate's Cargo.toml).

pub mod blocks;
pub mod edit;
pub mod parts;
pub mod read;
pub mod view;
pub mod write;
mod xml;

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_DOCUMENT_BYTES, REFUSAL_DOCUMENT_ENCRYPTED,
    REFUSAL_DOCUMENT_TOO_LARGE, REFUSAL_FORMAT_UNSUPPORTED,
};

/// The first bytes of a Compound File (OLE): a legacy `.doc`, or an encrypted document (Office
/// wraps an encrypted `.docx` in one).
const COMPOUND_FILE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// `bytes` checked for what this build reads before any parser sees them: no larger than
/// `MAX_DOCUMENT_BYTES`, and not a Compound File (`document_encrypted` when it holds an
/// encrypted package, `format_unsupported` for a legacy `.doc`).
pub(crate) fn admit(bytes: &[u8]) -> BridgeResult<()> {
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_TOO_LARGE,
            format!(
                "the document is {} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)",
                bytes.len()
            ),
        ));
    }
    if bytes.starts_with(&COMPOUND_FILE) {
        // "EncryptedPackage", the stream an encrypted document keeps, in UTF-16LE.
        let marker: Vec<u8> = "EncryptedPackage"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        if bytes.windows(marker.len()).any(|window| window == marker) {
            return Err(BridgeError::new(
                REFUSAL_DOCUMENT_ENCRYPTED,
                "the document is encrypted and does not open without a password",
            ));
        }
        return Err(BridgeError::new(
            REFUSAL_FORMAT_UNSUPPORTED,
            "the file is a legacy Word document (.doc); only .docx is read here",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
