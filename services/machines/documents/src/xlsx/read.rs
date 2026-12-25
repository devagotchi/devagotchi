//! `read_xlsx`: one sheet's cells, a window of rows, as a CSV table (calamine, streamed cell by
//! cell so no sheet is held whole), with every sheet's extent and the merged ranges that touch
//! the window. Every bound is checked before the work it bounds: the file's size and package
//! (`crate::package`: entries, each part's declared and inflated size), the sheet count, the
//! rows asked for, the range's grid, and the answer's bytes.

use std::collections::BTreeMap;
use std::io::Cursor;

use calamine::{DataRef, Reader, Xlsx};
use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_XLSX_READ_ROWS, MAX_XLSX_TEXT_BYTES, REFUSAL_DOCUMENT_DAMAGED,
    REFUSAL_DOCUMENT_LIMIT, XlsxDates, XlsxFormula, XlsxSheet, XlsxValues,
};
use serde::{Deserialize, Serialize};

use super::book::{self, Kind};
use super::reference::{Area, Cell, cell_name, find_sheet, parse_range};
use super::table::{field, line};
use crate::package::Package;

/// What a read asks for: the request's sheet, range, window and how cells show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    pub sheet: Option<String>,
    pub range: Option<String>,
    /// The first row of the range, counted from 0.
    pub offset: u32,
    /// Rows to read.
    pub length: u32,
    pub values: XlsxValues,
    pub dates: XlsxDates,
}

/// What a read found (the broker adds the path and the checksum).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    pub sheet: String,
    pub sheets: Vec<XlsxSheet>,
    pub range: String,
    pub from_row: u32,
    pub rows: String,
    pub formulas: Vec<XlsxFormula>,
    pub next_offset: Option<u32>,
    pub truncated: bool,
    pub merged: Vec<String>,
}

fn limit(message: String) -> BridgeError {
    BridgeError::new(REFUSAL_DOCUMENT_LIMIT, message)
}

fn damaged(why: impl std::fmt::Display) -> BridgeError {
    BridgeError::new(
        REFUSAL_DOCUMENT_DAMAGED,
        format!("the bytes are not a readable workbook: {why}"),
    )
}

/// The request's own bound, checked before any file is read: `length`.
pub fn check(length: u32) -> BridgeResult<()> {
    if !(1..=MAX_XLSX_READ_ROWS).contains(&length) {
        return Err(limit(format!(
            "length must be 1..={MAX_XLSX_READ_ROWS} (MAX_XLSX_READ_ROWS); it is {length}"
        )));
    }
    Ok(())
}

/// One cell's text as a read shows it.
fn text(value: &DataRef<'_>, dates: XlsxDates) -> String {
    match value {
        DataRef::Int(number) => number.to_string(),
        DataRef::Float(number) => number_text(*number),
        DataRef::String(text) => text.clone(),
        DataRef::SharedString(text) => (*text).to_owned(),
        DataRef::Bool(true) => "TRUE".into(),
        DataRef::Bool(false) => "FALSE".into(),
        DataRef::DateTime(when) => match dates {
            XlsxDates::Serial => number_text(when.as_f64()),
            XlsxDates::Iso if when.is_duration() => {
                let seconds = (when.as_f64() * 86_400.0).round() as i64;
                format!(
                    "{}:{:02}:{:02}",
                    seconds / 3600,
                    (seconds % 3600) / 60,
                    seconds % 60
                )
            }
            // chrono shows `2026-12-02 09:30:00`: ISO 8601 with a T, and a date alone at midnight.
            XlsxDates::Iso => match when.as_datetime() {
                Some(moment) => {
                    let shown = moment.to_string();
                    match shown.strip_suffix(" 00:00:00") {
                        Some(day) => day.to_owned(),
                        None => shown.replacen(' ', "T", 1),
                    }
                }
                None => number_text(when.as_f64()),
            },
        },
        DataRef::DateTimeIso(text) | DataRef::DurationIso(text) => text.clone(),
        DataRef::Error(error) => error.to_string(),
        DataRef::Empty => String::new(),
    }
}

/// The JSON a listed formula costs besides its cell and text: `{"cell":"","formula":""},`.
const FORMULA_OVERHEAD: usize = 26;

/// A number as a person writes it: `3`, not `3.0`; `0.25`.
pub(crate) fn number_text(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{}", number as i64)
    } else {
        format!("{number}")
    }
}

/// Every cell of one sheet the window wants, and the sheet's extent.
struct Scanned {
    /// The rows and columns used, from A1 (0 when none).
    rows: u32,
    cols: u32,
    /// Cells in the window's rows, by row then column: their text and formula.
    cells: BTreeMap<Cell, (String, Option<String>)>,
}

/// The cells of `sheet` whose row is in `rows` (all of them when `None`), and its extent. A
/// cell with no value (a styled blank) does not count toward the extent.
fn scan(
    workbook: &mut Xlsx<Cursor<&[u8]>>,
    sheet: &str,
    window: Option<(std::ops::Range<u32>, Option<std::ops::RangeInclusive<u32>>)>,
    dates: XlsxDates,
    formulas_wanted: bool,
) -> BridgeResult<Scanned> {
    let mut reader = workbook
        .worksheet_cells_reader(sheet)
        .map_err(|error| damaged(format!("the sheet {sheet}: {error}")))?;
    let mut scanned = Scanned {
        rows: 0,
        cols: 0,
        cells: BTreeMap::new(),
    };
    let mut kept = 0usize;
    while let Some(cell) = reader
        .next_cell_with_formula()
        .map_err(|error| damaged(format!("the sheet {sheet}: {error}")))?
    {
        let (row, col) = cell.pos;
        let formula = cell.formula.filter(|formula| !formula.is_empty());
        if matches!(cell.value, DataRef::Empty) && formula.is_none() {
            continue;
        }
        scanned.rows = scanned.rows.max(row.saturating_add(1));
        scanned.cols = scanned.cols.max(col.saturating_add(1));
        let Some((rows, cols)) = &window else {
            continue;
        };
        if !rows.contains(&row) || cols.as_ref().is_some_and(|cols| !cols.contains(&col)) {
            continue;
        }
        // The answer holds at most MAX_XLSX_TEXT_BYTES; cells past twice that are never shown.
        if kept > 2 * MAX_XLSX_TEXT_BYTES {
            continue;
        }
        let shown = text(&cell.value, dates);
        let formula = if formulas_wanted { formula } else { None };
        kept += shown.len() + formula.as_ref().map_or(0, String::len);
        scanned
            .cells
            .insert(Cell { row, col }, (shown, formula.map(|f| format!("={f}"))));
    }
    Ok(scanned)
}

/// The cells `ask` names in `bytes`, as a CSV table, with every sheet's extent.
pub fn read(bytes: &[u8], ask: &Ask) -> BridgeResult<Reading> {
    check(ask.length)?;
    super::admit(bytes)?;
    let mut package = Package::open(bytes)?;
    let book = book::read(&mut package)?;
    // Every part calamine reads whole is read here first, through `take`: one that inflates
    // past what it declares is refused before a parser trusts it.
    let mut parts = vec![book.workbook.clone(), book.relationships.clone()];
    parts.extend(book.shared_strings.clone());
    parts.extend(book.styles.clone());
    parts.extend(book.sheets.iter().map(|sheet| sheet.part.clone()));
    for part in parts {
        package.read_part(&part)?;
    }
    let names = book.names();
    let target = match &ask.range {
        Some(range) => parse_range(range, &names)?,
        None => super::reference::Target {
            sheet: None,
            area: None,
        },
    };
    let wanted = target.sheet.as_deref().or(ask.sheet.as_deref());
    let sheet = match wanted {
        Some(name) => find_sheet(name, &names)
            .ok_or_else(|| {
                BridgeError::new(
                    "invalid_request",
                    format!(
                        "the workbook has no sheet named {name}; its sheets: {}",
                        names.join(", ")
                    ),
                )
            })?
            .to_owned(),
        None => names[0].clone(),
    };
    let chosen = book
        .sheets
        .iter()
        .find(|known| known.name == sheet)
        .ok_or_else(|| damaged(format!("the sheet {sheet} is not in the workbook")))?;
    if chosen.kind != Kind::Worksheet {
        return Err(BridgeError::new(
            "invalid_request",
            format!("{sheet} is a chart or dialog sheet, which has no cells to read"),
        ));
    }
    let mut workbook: Xlsx<Cursor<&[u8]>> =
        Xlsx::new(Cursor::new(bytes)).map_err(|error| damaged(error))?;
    let mut sheets = Vec::with_capacity(book.sheets.len());
    let mut chosen_scan = None;
    for known in &book.sheets {
        if known.kind != Kind::Worksheet {
            sheets.push(XlsxSheet {
                name: known.name.clone(),
                rows: 0,
                cols: 0,
            });
            continue;
        }
        let window = (known.name == sheet).then(|| {
            let first_row = target.area.map_or(0, |area| area.first.row);
            let from = first_row.saturating_add(ask.offset);
            let rows = from..from.saturating_add(ask.length);
            let cols = target.area.map(|area| area.first.col..=area.last.col);
            (rows, cols)
        });
        let scanned = scan(
            &mut workbook,
            &known.name,
            window,
            ask.dates,
            ask.values != XlsxValues::Cached,
        )?;
        sheets.push(XlsxSheet {
            name: known.name.clone(),
            rows: scanned.rows,
            cols: scanned.cols,
        });
        if known.name == sheet {
            chosen_scan = Some(scanned);
        }
    }
    let scanned = chosen_scan.ok_or_else(|| damaged(format!("the sheet {sheet} has no cells")))?;
    // The range read: what was asked, or the sheet's used cells from A1.
    let area = match target.area {
        Some(area) => Some(area),
        None if scanned.rows == 0 => None,
        None => Some(Area {
            first: Cell { row: 0, col: 0 },
            last: Cell {
                row: scanned.rows - 1,
                col: scanned.cols - 1,
            },
        }),
    };
    let merged_all = workbook
        .merge_cells_by_sheet_name(&sheet)
        .map_err(|error| damaged(format!("the sheet {sheet}'s merged cells: {error}")))?;
    let mut reading = Reading {
        sheet: sheet.clone(),
        sheets,
        range: String::new(),
        from_row: 0,
        rows: String::new(),
        formulas: Vec::new(),
        next_offset: None,
        truncated: false,
        merged: Vec::new(),
    };
    let Some(area) = area else {
        return Ok(reading);
    };
    let height = area.last.row - area.first.row + 1;
    if ask.offset >= height {
        return Ok(reading);
    }
    let first = area.first.row + ask.offset;
    let last = (first.saturating_add(ask.length - 1)).min(area.last.row);
    let mut lines: Vec<String> = Vec::new();
    let mut bytes_used = 0usize;
    let mut last_read = first;
    for row in first..=last {
        let cells: Vec<String> = (area.first.col..=area.last.col)
            .map(|col| {
                let cell = Cell { row, col };
                match scanned.cells.get(&cell) {
                    Some((_, Some(formula))) if ask.values == XlsxValues::Formulas => {
                        formula.clone()
                    }
                    Some((value, _)) => value.clone(),
                    None => String::new(),
                }
            })
            .collect();
        let mut text = line(&cells);
        if bytes_used + text.len() + 1 > MAX_XLSX_TEXT_BYTES {
            if !lines.is_empty() {
                break;
            }
            // One row past the bound alone: cut it at a field, then inside that field.
            text = cut(&cells, MAX_XLSX_TEXT_BYTES);
            reading.truncated = true;
        }
        // With `both`, the row's formulas go in the answer too, and count toward its bound.
        let mut listed = Vec::new();
        if ask.values == XlsxValues::Both {
            for col in area.first.col..=area.last.col {
                let cell = Cell { row, col };
                if let Some((_, Some(formula))) = scanned.cells.get(&cell) {
                    listed.push(XlsxFormula {
                        cell: cell_name(cell),
                        formula: formula.clone(),
                    });
                }
            }
        }
        let cost =
            |formula: &XlsxFormula| formula.cell.len() + formula.formula.len() + FORMULA_OVERHEAD;
        let listed_bytes: usize = listed.iter().map(cost).sum();
        if bytes_used + text.len() + 1 + listed_bytes > MAX_XLSX_TEXT_BYTES {
            if !lines.is_empty() {
                break;
            }
            // The first row's formulas past the bound: as many as fit.
            let mut room = MAX_XLSX_TEXT_BYTES.saturating_sub(text.len() + 1);
            listed.retain(|formula| {
                let fits = cost(formula) <= room;
                if fits {
                    room -= cost(formula);
                }
                fits
            });
            reading.truncated = true;
        }
        bytes_used += text.len() + 1 + listed.iter().map(cost).sum::<usize>();
        lines.push(text);
        reading.formulas.extend(listed);
        last_read = row;
        if reading.truncated {
            break;
        }
    }
    let answered = Area {
        first: Cell {
            row: first,
            col: area.first.col,
        },
        last: Cell {
            row: last_read,
            col: area.last.col,
        },
    };
    reading.range = answered.name();
    reading.from_row = first + 1;
    reading.rows = lines.join("\n");
    if last_read < area.last.row {
        reading.next_offset = Some(last_read - area.first.row + 1);
    }
    reading.merged = merged_all
        .iter()
        .map(|dimensions| Area {
            first: Cell {
                row: dimensions.start.0,
                col: dimensions.start.1,
            },
            last: Cell {
                row: dimensions.end.0,
                col: dimensions.end.1,
            },
        })
        .filter(|merged| merged.touches(&answered))
        .map(|merged| merged.name())
        .collect();
    Ok(reading)
}

/// A row's fields as CSV, cut to at most `bound` bytes: whole fields while they fit, then as
/// much of the next as fits (at a character boundary).
fn cut(cells: &[String], bound: usize) -> String {
    let mut out = String::new();
    for (index, cell) in cells.iter().enumerate() {
        let separator = usize::from(index > 0);
        let shown = field(cell);
        if out.len() + separator + shown.len() <= bound {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&shown);
            continue;
        }
        let room = bound.saturating_sub(out.len() + separator + 2);
        let mut end = room.min(cell.len());
        while !cell.is_char_boundary(end) {
            end -= 1;
        }
        if index > 0 {
            out.push(',');
        }
        out.push_str(&field(&cell[..end]));
        break;
    }
    let mut end = bound.min(out.len());
    while !out.is_char_boundary(end) {
        end -= 1;
    }
    out.truncate(end);
    out
}
