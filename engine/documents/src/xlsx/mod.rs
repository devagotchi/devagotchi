//! Excel: `read_xlsx`, `write_xlsx`, `edit_xlsx` (pattern D1), one file per verb, each with its
//! tests in `tests/`. Bytes in, bytes out: the broker resolves every path and passes the
//! bytes; nothing here reads a file, the environment or a clock (D2).
//!
//! Owns: no state.
//! Serves: [`read::read`] (one sheet's cells as a CSV table, every sheet's extent, merged
//! ranges; calamine, streamed cell by cell); [`write::write`] (a new workbook from rows or a
//! CSV; rust_xlsxwriter); [`edit::edit`] (rows written into a range: only the sheet's part and
//! the shared strings are rewritten, the calculation chain dropped, every other part copied
//! byte for byte through `crate::package`).
//! Settings: none of its own; the render child's deadline and memory are the broker's
//! `documents` settings (broker.json, deploy-time).
//! Depends on: `crate::package` (the bounded zip), [`book`] (which part is which sheet),
//! [`reference`] (A1 cells and ranges), [`table`] (CSV in and out), [`xml`] (bounded XML
//! walking); `devagotchi-contracts` for its bounds and refusal codes; calamine,
//! rust_xlsxwriter and quick-xml (pinned in this crate's Cargo.toml).

pub mod book;
pub mod edit;
pub mod read;
pub mod reference;
mod sheet;
pub mod table;
pub mod write;
mod xml;

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_DOCUMENT_BYTES, MAX_XLSX_CELL_CHARS, MAX_XLSX_WRITE_CELLS,
    REFUSAL_DOCUMENT_ENCRYPTED, REFUSAL_DOCUMENT_LIMIT, REFUSAL_DOCUMENT_TOO_LARGE,
    REFUSAL_FORMAT_UNSUPPORTED, XlsxCell,
};

/// The first bytes of a Compound File (OLE): a legacy `.xls`, or an encrypted workbook (Office
/// wraps an encrypted `.xlsx` in one).
const COMPOUND_FILE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// `bytes` checked for what this build reads before any parser sees them: no larger than
/// `MAX_DOCUMENT_BYTES`, and not a Compound File (`document_encrypted` when it holds an
/// encrypted package, `format_unsupported` for a legacy `.xls`).
pub(crate) fn admit(bytes: &[u8]) -> BridgeResult<()> {
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_TOO_LARGE,
            format!(
                "the workbook is {} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)",
                bytes.len()
            ),
        ));
    }
    if bytes.starts_with(&COMPOUND_FILE) {
        // "EncryptedPackage", the stream an encrypted workbook keeps, in UTF-16LE.
        let marker: Vec<u8> = "EncryptedPackage"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        if bytes.windows(marker.len()).any(|window| window == marker) {
            return Err(BridgeError::new(
                REFUSAL_DOCUMENT_ENCRYPTED,
                "the workbook is encrypted and does not open without a password",
            ));
        }
        return Err(BridgeError::new(
            REFUSAL_FORMAT_UNSUPPORTED,
            "the file is a legacy Excel workbook (.xls); only .xlsx is read here",
        ));
    }
    Ok(())
}

/// Whether a cell's `text` is a formula: it starts with `=` and has more after it, and the
/// request did not ask for literal strings.
pub(crate) fn is_formula(text: &str, literal_strings: bool) -> bool {
    !literal_strings && text.len() > 1 && text.starts_with('=')
}

/// `rows`, written from `origin`, checked before any is written: every cell inside the grid
/// (`MAX_XLSX_ROWS`, `MAX_XLSX_COLUMNS`: XFD), no text past `MAX_XLSX_CELL_CHARS` or holding
/// a character XML cannot carry, and no more than `MAX_XLSX_WRITE_CELLS` cells, counted in
/// `counted` across calls.
pub(crate) fn check_rows(
    rows: &[Vec<Option<XlsxCell>>],
    origin: reference::Cell,
    counted: &mut usize,
) -> BridgeResult<()> {
    if let Some(widest) = rows.iter().map(Vec::len).max()
        && widest > 0
        && let Some(refused) = reference::past_grid(
            u64::from(origin.row) + rows.len() as u64 - 1,
            u64::from(origin.col) + widest as u64 - 1,
        )
    {
        return Err(refused);
    }
    for (row, values) in rows.iter().enumerate() {
        *counted += values.len();
        if *counted > MAX_XLSX_WRITE_CELLS {
            return Err(BridgeError::new(
                REFUSAL_DOCUMENT_LIMIT,
                format!(
                    "more than {MAX_XLSX_WRITE_CELLS} cells in one write (MAX_XLSX_WRITE_CELLS)"
                ),
            ));
        }
        for (col, value) in values.iter().enumerate() {
            let Some(XlsxCell::Text(text)) = value else {
                continue;
            };
            let at = || {
                reference::cell_name(reference::Cell {
                    row: origin.row + row as u32,
                    col: origin.col + col as u32,
                })
            };
            if text.chars().count() > MAX_XLSX_CELL_CHARS {
                return Err(BridgeError::new(
                    REFUSAL_DOCUMENT_LIMIT,
                    format!(
                        "the text for {} is longer than {MAX_XLSX_CELL_CHARS} characters (MAX_XLSX_CELL_CHARS)",
                        at()
                    ),
                ));
            }
            if text
                .chars()
                .any(|ch| ch < ' ' && !matches!(ch, '\t' | '\n' | '\r'))
            {
                return Err(BridgeError::new(
                    "invalid_request",
                    format!(
                        "the text for {} holds a control character a workbook cannot carry",
                        at()
                    ),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
