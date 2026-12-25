//! `write_xlsx`: a new workbook (rust_xlsxwriter), its sheets in the order the request lists
//! them (the Go bridge took a map and wrote them in random order), from rows or from a CSV.
//! Every bound is checked before the writer holds a cell: the sheet count and names, the
//! grid, each cell's text, and the cells in all.

use std::collections::HashSet;

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_DOCUMENT_BYTES, MAX_XLSX_SHEETS, REFUSAL_DOCUMENT_LIMIT,
    REFUSAL_DOCUMENT_TOO_LARGE, REFUSAL_RENDER_FAILED, XlsxCell, XlsxSheetRows,
};
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Formula, Workbook};

use super::reference::Cell;
use super::table;
use crate::pdf::world::Day;

/// A workbook written, and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub bytes: Vec<u8>,
    pub sheets: u32,
    /// Cells holding a value.
    pub cells: u64,
}

/// What a write is asked: the sheets, whether `=` text stays text, and today (this crate
/// reads no clock, pattern D2), the workbook's creation date.
pub struct Write<'a> {
    pub sheets: &'a [XlsxSheetRows],
    pub literal_strings: bool,
    pub today: Day,
}

fn invalid(message: String) -> BridgeError {
    BridgeError::new("invalid_request", message)
}

/// The characters a sheet's name may not hold (Excel's rule).
const NOT_IN_NAMES: [char; 7] = ['[', ']', ':', '*', '?', '/', '\\'];

/// `sheets`' names: 1 to 31 characters, none of `NOT_IN_NAMES`, not starting or ending with a
/// quote, unique ignoring case; and their count, 1..=`MAX_XLSX_SHEETS`.
pub fn check_sheets(sheets: &[XlsxSheetRows]) -> BridgeResult<()> {
    if sheets.is_empty() {
        return Err(invalid(
            "a workbook needs at least one sheet: give sheets, or source_path".into(),
        ));
    }
    if sheets.len() > MAX_XLSX_SHEETS {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "{} sheets; a workbook written here has at most {MAX_XLSX_SHEETS} (MAX_XLSX_SHEETS)",
                sheets.len()
            ),
        ));
    }
    let mut seen = HashSet::new();
    for sheet in sheets {
        let name = &sheet.name;
        let chars = name.chars().count();
        if chars == 0 || chars > 31 {
            return Err(invalid(format!(
                "the sheet name {name:?} has {chars} characters; a sheet's name has 1 to 31"
            )));
        }
        if name.contains(NOT_IN_NAMES) || name.starts_with('\'') || name.ends_with('\'') {
            return Err(invalid(format!(
                "the sheet name {name:?} holds one of [ ] : * ? / \\ or starts or ends with a quote"
            )));
        }
        if !seen.insert(name.to_lowercase()) {
            return Err(invalid(format!(
                "two sheets are named {name:?} (sheet names are unique ignoring case)"
            )));
        }
    }
    Ok(())
}

/// `csv` as the workbook's one sheet, named `name` (default `Sheet1`).
pub fn sheet_from_csv(name: Option<&str>, csv: &str) -> BridgeResult<XlsxSheetRows> {
    let rows = table::parse(csv)?
        .into_iter()
        .map(|row| row.into_iter().map(table::cell).collect())
        .collect();
    Ok(XlsxSheetRows {
        name: name.unwrap_or("Sheet1").to_owned(),
        rows,
    })
}

/// The workbook `ask` describes.
pub fn write(ask: &Write<'_>) -> BridgeResult<Written> {
    check_sheets(ask.sheets)?;
    let mut counted = 0usize;
    for sheet in ask.sheets {
        super::check_rows(&sheet.rows, Cell { row: 0, col: 0 }, &mut counted)?;
    }
    let mut workbook = Workbook::new();
    let created = ExcelDateTime::from_ymd(
        u16::try_from(ask.today.year).unwrap_or(1970),
        ask.today.month,
        ask.today.day,
    )
    .map_err(|error| invalid(format!("today's date is not a date: {error}")))?;
    workbook.set_properties(&DocProperties::new().set_creation_datetime(&created));
    let mut cells = 0u64;
    for sheet in ask.sheets {
        let worksheet = workbook.add_worksheet();
        worksheet
            .set_name(sheet.name.as_str())
            .map_err(|error| invalid(format!("the sheet name {:?}: {error}", sheet.name)))?;
        for (row, values) in sheet.rows.iter().enumerate() {
            for (col, value) in values.iter().enumerate() {
                let Some(value) = value else {
                    continue;
                };
                // Both fit: check_rows held the rows and columns to the grid.
                let (row, col) = (row as u32, col as u16);
                let put = match value {
                    XlsxCell::Bool(flag) => worksheet.write_boolean(row, col, *flag),
                    XlsxCell::Number(number) => worksheet.write_number(row, col, *number),
                    XlsxCell::Text(text) if super::is_formula(text, ask.literal_strings) => {
                        worksheet.write_formula(row, col, Formula::new(text.as_str()))
                    }
                    XlsxCell::Text(text) => worksheet.write_string(row, col, text.as_str()),
                };
                put.map_err(|error| {
                    invalid(format!(
                        "the cell {} of {}: {error}",
                        super::reference::cell_name(Cell {
                            row,
                            col: col.into()
                        }),
                        sheet.name
                    ))
                })?;
                cells += 1;
            }
        }
    }
    let bytes = workbook.save_to_buffer().map_err(|error| {
        BridgeError::new(
            REFUSAL_RENDER_FAILED,
            format!("the workbook could not be written: {error}"),
        )
    })?;
    if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err(BridgeError::new(
            REFUSAL_DOCUMENT_TOO_LARGE,
            format!(
                "the workbook made is {} bytes; at most {MAX_DOCUMENT_BYTES} (MAX_DOCUMENT_BYTES)",
                bytes.len()
            ),
        ));
    }
    Ok(Written {
        bytes,
        sheets: ask.sheets.len() as u32,
        cells,
    })
}
