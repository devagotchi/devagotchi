//! Cells and ranges as people write them (`A1`, `B2:D40`, `Sheet!A1:C10`, `'My sheet'!B2`, a
//! sheet's name alone), within Excel's grid. Three of the Go bridge's Excel bugs lived here
//! and are fixed: the sheet named inside a range was ignored (here it wins over the request's
//! `sheet`); a sheet's name alone (`Sheet1`) was parsed as a cell (here a name the workbook
//! has is that whole sheet); and nothing bounded the columns (here a cell past XFD, or past
//! row 1,048,576, is refused `document_limit` naming the bound).

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_XLSX_COLUMNS, MAX_XLSX_ROWS, REFUSAL_DOCUMENT_LIMIT,
};

/// A cell, counted from 0: row 0 is Excel's row 1, column 0 is A.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cell {
    pub row: u32,
    pub col: u32,
}

/// The cells from `first` to `last`, both included (`first` is top left).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub first: Cell,
    pub last: Cell,
}

impl Area {
    /// Whether `cell` is in this area.
    pub fn holds(&self, cell: Cell) -> bool {
        (self.first.row..=self.last.row).contains(&cell.row)
            && (self.first.col..=self.last.col).contains(&cell.col)
    }

    /// Whether this area and `other` share a cell.
    pub fn touches(&self, other: &Area) -> bool {
        self.first.row <= other.last.row
            && other.first.row <= self.last.row
            && self.first.col <= other.last.col
            && other.first.col <= self.last.col
    }

    /// As Excel writes it: `A1:C10`, or `A1` for one cell.
    pub fn name(&self) -> String {
        if self.first == self.last {
            cell_name(self.first)
        } else {
            format!("{}:{}", cell_name(self.first), cell_name(self.last))
        }
    }
}

/// A column's letters: 0 is `A`, 25 `Z`, 26 `AA`, 16,383 `XFD`.
pub fn column_name(col: u32) -> String {
    let mut letters = Vec::new();
    let mut n = u64::from(col) + 1;
    while n > 0 {
        let rest = (n - 1) % 26;
        letters.push(b'A' + rest as u8);
        n = (n - 1) / 26;
    }
    letters.reverse();
    String::from_utf8(letters).unwrap_or_default()
}

/// A cell as Excel writes it: `A1`.
pub fn cell_name(cell: Cell) -> String {
    format!("{}{}", column_name(cell.col), u64::from(cell.row) + 1)
}

fn invalid(message: String) -> BridgeError {
    BridgeError::new("invalid_request", message)
}

/// A cell past the grid: refused `document_limit`, naming the bound it passes.
pub fn past_grid(row: u64, col: u64) -> Option<BridgeError> {
    if col >= u64::from(MAX_XLSX_COLUMNS) {
        return Some(BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "column {} is past XFD; a sheet has at most {MAX_XLSX_COLUMNS} columns (MAX_XLSX_COLUMNS)",
                col + 1
            ),
        ));
    }
    if row >= u64::from(MAX_XLSX_ROWS) {
        return Some(BridgeError::new(
            REFUSAL_DOCUMENT_LIMIT,
            format!(
                "row {} is past the sheet's last; a sheet has at most {MAX_XLSX_ROWS} rows (MAX_XLSX_ROWS)",
                row + 1
            ),
        ));
    }
    None
}

/// `text` as one cell (`B7`, `$B$7`): `None` when it is not shaped like one (one to three
/// letters, then digits: `Sheet1` is a name, not a cell), refused `document_limit` when it
/// is but lies past the grid (`XFE1`).
pub fn parse_cell(text: &str) -> BridgeResult<Option<Cell>> {
    let text = text.trim();
    let bytes = text.as_bytes();
    let mut at = 0;
    if bytes.get(at) == Some(&b'$') {
        at += 1;
    }
    let letters_from = at;
    while bytes.get(at).is_some_and(u8::is_ascii_alphabetic) {
        at += 1;
    }
    let letters = &text[letters_from..at];
    if bytes.get(at) == Some(&b'$') {
        at += 1;
    }
    let digits = &text[at..];
    if letters.is_empty()
        || letters.len() > 3
        || digits.is_empty()
        || digits.len() > 10
        || !digits.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Ok(None);
    }
    let mut col = 0u64;
    for letter in letters.bytes() {
        col = col * 26 + u64::from(letter.to_ascii_uppercase() - b'A') + 1;
    }
    let row: u64 = digits.parse().unwrap_or(u64::MAX);
    if row == 0 {
        return Ok(None);
    }
    if let Some(refused) = past_grid(row - 1, col - 1) {
        return Err(refused);
    }
    Ok(Some(Cell {
        row: (row - 1) as u32,
        col: (col - 1) as u32,
    }))
}

/// `text` as cells (`A1:C10`, `C10:A1`, `B7`): `None` when it is not shaped like them.
pub fn parse_area(text: &str) -> BridgeResult<Option<Area>> {
    let (one, two) = match text.split_once(':') {
        Some((one, two)) => (one, two),
        None => (text, text),
    };
    let (Some(one), Some(two)) = (parse_cell(one)?, parse_cell(two)?) else {
        return Ok(None);
    };
    Ok(Some(Area {
        first: Cell {
            row: one.row.min(two.row),
            col: one.col.min(two.col),
        },
        last: Cell {
            row: one.row.max(two.row),
            col: one.col.max(two.col),
        },
    }))
}

/// What a range names: a sheet (when it names one) and its cells (none for the whole sheet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub sheet: Option<String>,
    pub area: Option<Area>,
}

/// `range` in a workbook whose sheets are `sheets`. `Sheet!A1:C10` and `'My sheet'!A1:C10`
/// name a sheet and cells; `Sheet!` and a sheet's name alone (quoted or not) the whole sheet;
/// anything else is cells of the request's sheet. A name alone is the workbook's sheet before
/// it is a cell, so `Sheet1` or `AB1` names a sheet the workbook has.
pub fn parse_range(range: &str, sheets: &[String]) -> BridgeResult<Target> {
    let range = range.trim();
    if range.is_empty() {
        return Err(invalid("the range is empty".into()));
    }
    let (sheet, cells) = if let Some(quoted) = range.strip_prefix('\'') {
        // 'Name' with '' for a quote inside, then ! and cells, or nothing.
        let mut name = String::new();
        let mut chars = quoted.char_indices().peekable();
        let mut rest = None;
        while let Some((at, ch)) = chars.next() {
            if ch == '\'' {
                if chars.peek().is_some_and(|(_, next)| *next == '\'') {
                    chars.next();
                    name.push('\'');
                    continue;
                }
                rest = Some(&quoted[at + 1..]);
                break;
            }
            name.push(ch);
        }
        let rest = rest.ok_or_else(|| {
            invalid(format!(
                "the range {range} opens a quoted sheet name and never closes it"
            ))
        })?;
        let cells = match rest.strip_prefix('!') {
            Some(cells) => cells,
            None if rest.is_empty() => "",
            None => {
                return Err(invalid(format!(
                    "the range {range} has {rest} after its quoted sheet name; write 'Sheet'!A1:C10"
                )));
            }
        };
        (Some(name), cells)
    } else if let Some((sheet, cells)) = range.rsplit_once('!') {
        (Some(sheet.to_owned()), cells)
    } else if let Some(known) = find_sheet(range, sheets) {
        (Some(known.to_owned()), "")
    } else {
        (None, range)
    };
    if let Some(name) = &sheet
        && name.is_empty()
    {
        return Err(invalid(format!("the range {range} names an empty sheet")));
    }
    if cells.trim().is_empty() {
        return Ok(Target { sheet, area: None });
    }
    match parse_area(cells)? {
        Some(area) => Ok(Target {
            sheet,
            area: Some(area),
        }),
        None if sheet.is_none() => Err(invalid(format!(
            "the workbook has no sheet named {range}, and it is not a range of cells (A1:C10); its sheets: {}",
            sheets.join(", ")
        ))),
        None => Err(invalid(format!(
            "{cells} is not a range of cells (A1:C10, or B7 for one)"
        ))),
    }
}

/// The workbook's sheet called `name`: the same name, or the same ignoring case (Excel's own
/// rule for sheet names).
pub fn find_sheet<'s>(name: &str, sheets: &'s [String]) -> Option<&'s str> {
    sheets
        .iter()
        .find(|sheet| *sheet == name)
        .or_else(|| {
            sheets
                .iter()
                .find(|sheet| sheet.to_lowercase() == name.to_lowercase())
        })
        .map(String::as_str)
}
