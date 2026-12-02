//! `write_xlsx`: cells of every kind, sheets in order, a CSV source, and the bounds.

use super::*;
use crate::xlsx::write::sheet_from_csv;
use devagotchi_contracts::{
    MAX_XLSX_CELL_CHARS, MAX_XLSX_COLUMNS, MAX_XLSX_SHEETS, MAX_XLSX_WRITE_CELLS, XlsxValues,
};

#[test]
fn every_kind_of_cell_reads_back_as_written() {
    let written = write(&Write {
        sheets: &[sheet(
            "Kinds",
            vec![
                vec![t("text"), n(42.0), n(-0.5), Some(XlsxCell::Bool(false))],
                vec![None, t("é ñ Ж ψ"), t("=SUM(B1:C1)"), t("  padded  ")],
            ],
        )],
        literal_strings: false,
        today: TODAY,
    })
    .unwrap();
    assert_eq!((written.sheets, written.cells), (1, 7));
    let reading = read(
        &written.bytes,
        &Ask {
            values: XlsxValues::Formulas,
            ..ask()
        },
    )
    .unwrap();
    assert_eq!(
        cells(&reading),
        [
            vec!["text", "42", "-0.5", "FALSE"],
            vec!["", "é ñ Ж ψ", "=SUM(B1:C1)", "  padded  "],
        ]
    );
}

/// The Go bridge took the sheets as a map and wrote them in whatever order it iterated.
#[test]
fn sheets_are_written_in_the_order_given() {
    let names = ["Zeta", "Alpha", "Mid", "beta", "Omega"];
    let sheets: Vec<_> = names
        .iter()
        .map(|name| sheet(name, vec![vec![t(name)]]))
        .collect();
    let reading = read(&workbook(&sheets), &ask()).unwrap();
    let order: Vec<_> = reading.sheets.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(order, names);
    assert_eq!(reading.sheet, "Zeta");
}

#[test]
fn literal_strings_keep_an_equals_sign_as_text() {
    let written = write(&Write {
        sheets: &[sheet("S", vec![vec![t("=1+1"), t("=")]])],
        literal_strings: true,
        today: TODAY,
    })
    .unwrap();
    let reading = read(
        &written.bytes,
        &Ask {
            values: XlsxValues::Both,
            ..ask()
        },
    )
    .unwrap();
    assert_eq!(cells(&reading), [["=1+1", "="]]);
    assert!(reading.formulas.is_empty());
}

#[test]
fn a_csv_source_makes_one_sheet_numbers_where_plain() {
    let csv = "\u{feff}id,zip,amount,note\r\n1,007,12.50,\"a, b\"\n2,10001,1e3,\"line\nbreak\"\n3,1234567890123456789,-4,\"\"\"quoted\"\"\"\n";
    let sheet = sheet_from_csv(Some("Imported"), csv).unwrap();
    assert_eq!(sheet.rows.len(), 4);
    assert_eq!(sheet.rows[1][0], n(1.0));
    assert_eq!(sheet.rows[1][1], t("007"));
    assert_eq!(sheet.rows[2][2], n(1000.0));
    assert_eq!(sheet.rows[3][1], t("1234567890123456789"));
    let bytes = workbook(&[sheet]);
    let reading = read(&bytes, &ask()).unwrap();
    assert_eq!(reading.sheet, "Imported");
    assert_eq!(
        cells(&reading),
        [
            vec!["id", "zip", "amount", "note"],
            vec!["1", "007", "12.5", "a, b"],
            vec!["2", "10001", "1000", "line\nbreak"],
            vec!["3", "1234567890123456789", "-4", "\"quoted\""],
        ]
    );
}

#[test]
fn a_write_one_past_each_bound_refuses_document_limit_naming_it() {
    let refuse = |sheets: Vec<XlsxSheetRows>| {
        write(&Write {
            sheets: &sheets,
            literal_strings: false,
            today: TODAY,
        })
        .unwrap_err()
    };
    let many: Vec<_> = (0..=MAX_XLSX_SHEETS)
        .map(|n| sheet(&format!("S{n}"), vec![]))
        .collect();
    assert_eq!(code(refuse(many), "MAX_XLSX_SHEETS"), "document_limit");
    let wide = vec![sheet("S", vec![vec![None; MAX_XLSX_COLUMNS as usize + 1]])];
    assert_eq!(code(refuse(wide), "MAX_XLSX_COLUMNS"), "document_limit");
    let long = vec![sheet(
        "S",
        vec![vec![t(&"x".repeat(MAX_XLSX_CELL_CHARS + 1))]],
    )];
    assert_eq!(code(refuse(long), "MAX_XLSX_CELL_CHARS"), "document_limit");
    let rows = MAX_XLSX_WRITE_CELLS / 1000 + 1;
    let lots = vec![sheet("S", vec![vec![None; 1000]; rows])];
    assert_eq!(code(refuse(lots), "MAX_XLSX_WRITE_CELLS"), "document_limit");
    // Names Excel refuses are refused before anything is written.
    for name in ["", "a/b", "[x]", &"n".repeat(32)] {
        assert_eq!(refuse(vec![sheet(name, vec![])]).code, "invalid_request");
    }
    let twins = vec![sheet("Same", vec![]), sheet("SAME", vec![])];
    assert_eq!(refuse(twins).code, "invalid_request");
}

#[test]
fn a_damaged_csv_refuses_never_a_panic() {
    let csv = "a,b\n\"one, two\",3\n\"open";
    let refused = sheet_from_csv(None, csv).unwrap_err();
    assert_eq!(refused.code, "invalid_request");
    // Cut anywhere, a CSV parses or is refused; nothing panics.
    let whole = "a,\"b\"\"c\",d\r\n\"e\nf\",,g\n";
    for cut in 0..=whole.len() {
        if whole.is_char_boundary(cut) {
            let _ = sheet_from_csv(None, &whole[..cut]);
        }
    }
    let wide = format!("{}\n", ",".repeat(MAX_XLSX_COLUMNS as usize));
    assert_eq!(
        code(sheet_from_csv(None, &wide).unwrap_err(), "MAX_XLSX_COLUMNS"),
        "document_limit"
    );
}
