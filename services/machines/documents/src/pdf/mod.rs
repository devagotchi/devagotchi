//! PDF: `read_pdf`, `write_pdf`, `edit_pdf` (pattern D1), one file per verb, each with its
//! tests in `tests/`. Bytes in, bytes out: the broker resolves every path and passes the
//! bytes; nothing here reads a file, the environment or a clock (D2).
//!
//! Owns: no state.
//! Serves: [`read::read`] (text by page, title, author, encryption; lopdf) and
//! [`read::page_image`] (a page as a PNG; hayro); [`write::write`] (markdown to a PDF through
//! Typst, in [`world`]'s `World`, which serves no file); [`edit::edit`] (delete, insert,
//! rotate, merge, in order).
//! Settings: none of its own; the render child's deadline and memory are the broker's
//! `documents` settings (broker.json, deploy-time).
//! Depends on: `crate::markdown` (the block model) and `crate::fonts` (faces by role, read by
//! the render child); `devagotchi-contracts` for its bounds and refusal codes; lopdf, hayro,
//! typst and typst-pdf (pinned in this crate's Cargo.toml).
//!
//! `read_file` on a PDF (DOC7) is [`shown::show`]: each page as its text or as an image
//! ([`draw`]), as [`glance`] judges the page; `get_file_info`'s page count is [`read::pages`].

pub mod draw;
pub mod edit;
pub mod glance;
pub mod read;
pub mod shown;
pub mod world;
pub mod write;

use std::collections::BTreeMap;

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_DOCUMENT_BYTES, MAX_PDF_PAGES, MAX_PDF_STREAM_BYTES,
    REFUSAL_DOCUMENT_DAMAGED, REFUSAL_DOCUMENT_ENCRYPTED, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_DOCUMENT_TOO_LARGE,
};

/// `bytes` as a PDF, once it is no larger than `MAX_DOCUMENT_BYTES` and no stream inflates
/// past `MAX_PDF_STREAM_BYTES` while it loads. Refused `document_damaged` for what is not a
/// PDF, `document_encrypted` for one whose password is not empty.
pub(crate) fn load(bytes: &[u8]) -> BridgeResult<lopdf::Document> {
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_TOO_LARGE,
            format!(
                "the PDF is {} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)",
                bytes.len()
            ),
        ));
    }
    let options = lopdf::LoadOptions {
        max_decompressed_size: Some(MAX_PDF_STREAM_BYTES as usize),
        ..Default::default()
    };
    lopdf::Document::load_mem_with_options(bytes, options).map_err(|error| match error {
        lopdf::Error::Decryption(_) | lopdf::Error::InvalidPassword => BridgeError::new(
            REFUSAL_DOCUMENT_ENCRYPTED,
            format!("the PDF is encrypted and does not open without a password: {error}"),
        ),
        lopdf::Error::Decompress(_) => BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "a stream in the PDF inflates past {MAX_PDF_STREAM_BYTES} bytes (MAX_PDF_STREAM_BYTES): {error}"
            ),
        ),
        other => BridgeError::new(
            REFUSAL_DOCUMENT_DAMAGED,
            format!("the bytes are not a readable PDF: {other}"),
        ),
    })
}

/// How many pages `pages` lists, refused `document_limit` past `MAX_PDF_PAGES`.
pub(crate) fn page_count(pages: &BTreeMap<u32, lopdf::ObjectId>) -> BridgeResult<u32> {
    match u32::try_from(pages.len()) {
        Ok(count) if count <= MAX_PDF_PAGES => Ok(count),
        _ => Err(BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "the PDF has {} pages; at most {MAX_PDF_PAGES} (MAX_PDF_PAGES)",
                pages.len()
            ),
        )),
    }
}

#[cfg(test)]
mod tests;
