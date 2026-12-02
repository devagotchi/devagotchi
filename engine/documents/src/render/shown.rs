//! `read_file` and `get_file_info` on a document as the render child runs them (DOC7): a PDF's
//! pages as text or images ([`crate::pdf::shown`]), and what a document holds. A workbook or
//! Word document read through `read_file` is the format's own read job (`xlsx.rs`,
//! `docx.rs`); the broker shapes its answer.

use devagotchi_contracts::{
    BridgeError, BridgeResult, DocumentFacts, DocumentFormat, REFUSAL_RENDER_FAILED, XlsxDates,
    XlsxValues,
};

use super::pdf::get;
use super::{Answer, Answered, DOCUMENT};
use crate::pdf::shown::{self, Ask};

/// The frame file holding what a PDF showed (JSON, [`shown::Shown`]): it may hold more text
/// than a frame's header takes.
pub const SHOWN: &str = "shown";

/// The frame file holding the image pages' bytes, one after another in page order; each
/// page's `image` says how many are its.
pub const PICTURES: &str = "pictures";

pub(super) fn show(ask: Ask, files: Vec<(String, Vec<u8>)>) -> BridgeResult<Answered> {
    let shown = shown::show(get(&files, DOCUMENT)?, ask)?;
    let json = serde_json::to_vec(&shown).map_err(|error| {
        BridgeError::new(
            REFUSAL_RENDER_FAILED,
            format!("what the PDF showed could not be written: {error}"),
        )
    })?;
    Ok((
        Answer::PdfShown {},
        vec![(SHOWN, json), (PICTURES, shown.pictures)],
    ))
}

pub(super) fn facts(
    format: DocumentFormat,
    files: Vec<(String, Vec<u8>)>,
) -> BridgeResult<Answered> {
    let bytes = get(&files, DOCUMENT)?;
    let facts = match format {
        DocumentFormat::Pdf => DocumentFacts {
            pages: Some(crate::pdf::read::pages(bytes)?),
            ..DocumentFacts::default()
        },
        DocumentFormat::Xlsx => DocumentFacts {
            sheets: crate::xlsx::read::read(
                bytes,
                &crate::xlsx::read::Ask {
                    sheet: None,
                    range: None,
                    offset: 0,
                    length: 1,
                    values: XlsxValues::Cached,
                    dates: XlsxDates::Iso,
                },
            )?
            .sheets,
            ..DocumentFacts::default()
        },
        DocumentFormat::Docx => {
            let (paragraphs, tables) = crate::docx::read::counts(bytes)?;
            DocumentFacts {
                paragraphs: Some(paragraphs),
                tables: Some(tables),
                ..DocumentFacts::default()
            }
        }
    };
    Ok((Answer::Facts { facts }, Vec::new()))
}
