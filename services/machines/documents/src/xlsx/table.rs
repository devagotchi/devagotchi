//! Cells as CSV (RFC 4180), both ways: a read's rows go out as a compact table (a row per line,
//! a cell quoted only when it holds a comma, a quote or a line break), and a write's
//! `source_path` comes in as one. CSV costs a model far fewer tokens than JSON arrays of
//! strings (the documents plan, DOC7), and every spreadsheet program reads it.

use std::borrow::Cow;

use devagotchi_contracts::{
    BridgeError, BridgeResult, MAX_XLSX_COLUMNS, MAX_XLSX_ROWS, MAX_XLSX_WRITE_CELLS,
    REFUSAL_DOCUMENT_LIMIT, XlsxCell,
};

/// One cell's text as a CSV field.
pub fn field(text: &str) -> Cow<'_, str> {
    if text.contains([',', '"', '\n', '\r']) {
        Cow::Owned(format!("\"{}\"", text.replace('"', "\"\"")))
    } else {
        Cow::Borrowed(text)
    }
}

/// One row as a CSV line (no line break), its trailing empty cells left out.
pub fn line<S: AsRef<str>>(cells: &[S]) -> String {
    let used = cells
        .iter()
        .rposition(|cell| !cell.as_ref().is_empty())
        .map_or(0, |last| last + 1);
    cells[..used]
        .iter()
        .map(|cell| field(cell.as_ref()))
        .collect::<Vec<_>>()
        .join(",")
}

fn limit(message: String) -> BridgeError {
    BridgeError::new(REFUSAL_DOCUMENT_LIMIT, message)
}

/// `text` (CSV, UTF-8, an optional byte order mark) as rows of fields. Records end with CRLF
/// or LF; a quoted field may hold commas, quotes (doubled) and line breaks. Bounded as a sheet
/// is: `MAX_XLSX_ROWS` rows, `MAX_XLSX_COLUMNS` fields a row, `MAX_XLSX_WRITE_CELLS` fields.
pub fn parse(text: &str) -> BridgeResult<Vec<Vec<String>>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut cells = 0usize;
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    let mut started = false;
    let mut end_field = |row: &mut Vec<String>, field: &mut String| -> BridgeResult<()> {
        cells += 1;
        if cells > MAX_XLSX_WRITE_CELLS {
            return Err(limit(format!(
                "the CSV holds more than {MAX_XLSX_WRITE_CELLS} cells (MAX_XLSX_WRITE_CELLS)"
            )));
        }
        if row.len() >= MAX_XLSX_COLUMNS as usize {
            return Err(limit(format!(
                "a CSV row has more than {MAX_XLSX_COLUMNS} fields (MAX_XLSX_COLUMNS, A to XFD)"
            )));
        }
        row.push(std::mem::take(field));
        Ok(())
    };
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' if field.is_empty() => quoted = true,
            ',' => end_field(&mut row, &mut field)?,
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                end_field(&mut row, &mut field)?;
                if rows.len() >= MAX_XLSX_ROWS as usize {
                    return Err(limit(format!(
                        "the CSV has more than {MAX_XLSX_ROWS} rows (MAX_XLSX_ROWS)"
                    )));
                }
                rows.push(std::mem::take(&mut row));
                started = false;
                continue;
            }
            other => field.push(other),
        }
        started = true;
    }
    if quoted {
        return Err(BridgeError::new(
            "invalid_request",
            "the CSV opens a quoted field and never closes it",
        ));
    }
    if started || !field.is_empty() || !row.is_empty() {
        end_field(&mut row, &mut field)?;
        if rows.len() >= MAX_XLSX_ROWS as usize {
            return Err(limit(format!(
                "the CSV has more than {MAX_XLSX_ROWS} rows (MAX_XLSX_ROWS)"
            )));
        }
        rows.push(row);
    }
    Ok(rows)
}

/// A CSV field as a cell: nothing when empty, a number when it is a plain number of at most
/// 15 significant digits (so `007`, `1e999` and a 19-digit id stay text, exact), text
/// otherwise.
pub fn cell(text: String) -> Option<XlsxCell> {
    if text.is_empty() {
        return None;
    }
    match plain_number(&text) {
        Some(number) => Some(XlsxCell::Number(number)),
        None => Some(XlsxCell::Text(text)),
    }
}

fn plain_number(text: &str) -> Option<f64> {
    let body = text.strip_prefix('-').unwrap_or(text);
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(at) => (&body[..at], Some(&body[at + 1..])),
        None => (body, None),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (mantissa, None),
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || (whole.len() > 1 && whole.starts_with('0')) {
        return None;
    }
    if fraction.is_some_and(|fraction| !digits(fraction)) {
        return None;
    }
    if let Some(exponent) = exponent {
        let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        if !digits(exponent) || exponent.len() > 3 {
            return None;
        }
    }
    let significant = format!("{whole}{}", fraction.unwrap_or(""));
    if significant.trim_start_matches('0').len() > 15 {
        return None;
    }
    text.parse::<f64>().ok().filter(|number| number.is_finite())
}
