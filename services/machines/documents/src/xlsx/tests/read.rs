//! `read_xlsx`: cells as CSV, paging, ranges, formulas and dates, merged ranges, and the bounds.

use super::*;
use crate::xlsx::read::check;
use devagotchi_contracts::{
    MAX_XLSX_READ_ROWS, MAX_XLSX_SHEETS, MAX_XLSX_TEXT_BYTES, XlsxFormula, XlsxSheet,
};
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};

#[test]
fn cells_read_back_as_written_with_every_sheets_extent() {
    let bytes = workbook(&[
        sheet(
            "People",
            vec![
                vec![t("name"), t("age"), t("note")],
                vec![t("Ada"), n(36.0), t("said \"hi\", then left")],
                vec![t("Bob"), n(0.25), None, Some(XlsxCell::Bool(true))],
            ],
        ),
        sheet("Empty", vec![]),
    ]);
    let reading = read(&bytes, &ask()).unwrap();
    assert_eq!(reading.sheet, "People");
    assert_eq!(
        reading.sheets,
        [
            XlsxSheet {
                name: "People".into(),
                rows: 3,
                cols: 4
            },
            XlsxSheet {
                name: "Empty".into(),
                rows: 0,
                cols: 0
            },
        ]
    );
    assert_eq!((reading.range.as_str(), reading.from_row), ("A1:D3", 1));
    assert_eq!(
        cells(&reading),
        [
            vec!["name", "age", "note"],
            vec!["Ada", "36", "said \"hi\", then left"],
            vec!["Bob", "0.25", "", "TRUE"],
        ]
    );
    // A row's trailing empty cells are left out; a quote is doubled inside quotes.
    assert!(reading.rows.contains("\"said \"\"hi\"\", then left\""));
    assert_eq!(reading.next_offset, None);
    assert!(!reading.truncated);
    // An empty sheet reads as nothing, not an error.
    let empty = read_range(&bytes, "Empty");
    assert_eq!((empty.range.as_str(), empty.rows.as_str()), ("", ""));
}

#[test]
fn rows_page_through_a_range_with_next_offset() {
    let rows: Vec<_> = (1..=25)
        .map(|n| vec![super::n(f64::from(n)), t("x")])
        .collect();
    let bytes = workbook(&[sheet("Data", rows)]);
    let first = read(
        &bytes,
        &Ask {
            range: Some("Data!A3:A20".into()),
            length: 10,
            ..ask()
        },
    )
    .unwrap();
    assert_eq!(first.range, "A3:A12");
    assert_eq!(first.from_row, 3);
    assert_eq!(cells(&first)[0], ["3"]);
    assert_eq!(first.next_offset, Some(10));
    let rest = read(
        &bytes,
        &Ask {
            range: Some("Data!A3:A20".into()),
            offset: 10,
            length: 10,
            ..ask()
        },
    )
    .unwrap();
    assert_eq!((rest.range.as_str(), rest.next_offset), ("A13:A20", None));
    assert_eq!(cells(&rest).len(), 8);
    // Past the range's end: nothing read, nothing follows.
    let past = read(
        &bytes,
        &Ask {
            range: Some("Data!A3:A20".into()),
            offset: 18,
            ..ask()
        },
    )
    .unwrap();
    assert_eq!((past.rows.as_str(), past.next_offset), ("", None));
}

/// The Go bridge ignored the sheet named inside a range and read the request's sheet.
#[test]
fn the_sheet_named_in_a_range_wins_over_the_requests_sheet() {
    let bytes = workbook(&[
        sheet("One", vec![vec![t("from one")]]),
        sheet("Two Words", vec![vec![t("from two")]]),
    ]);
    let reading = read(
        &bytes,
        &Ask {
            sheet: Some("One".into()),
            range: Some("'Two Words'!A1".into()),
            ..ask()
        },
    )
    .unwrap();
    assert_eq!(reading.sheet, "Two Words");
    assert_eq!(cells(&reading), [["from two"]]);
    // Without a sheet in the range, the request's sheet holds; names ignore case.
    let other = read(
        &bytes,
        &Ask {
            sheet: Some("two words".into()),
            range: Some("A1".into()),
            ..ask()
        },
    )
    .unwrap();
    assert_eq!(other.sheet, "Two Words");
}

/// The Go bridge parsed `Sheet1` alone as a cell; a name the workbook has is that sheet.
#[test]
fn a_sheets_name_alone_is_the_whole_sheet_not_a_cell() {
    let bytes = workbook(&[
        sheet("Data", vec![vec![t("data")]]),
        sheet("AB1", vec![vec![t("a1"), t("b1")], vec![t("a2")]]),
        sheet("Sheet1", vec![vec![t("s")]]),
    ]);
    let whole = read_range(&bytes, "AB1");
    assert_eq!(whole.sheet, "AB1");
    assert_eq!(cells(&whole), [vec!["a1", "b1"], vec!["a2"]]);
    assert_eq!(read_range(&bytes, "Sheet1").sheet, "Sheet1");
    assert_eq!(read_range(&bytes, "'Sheet1'").sheet, "Sheet1");
    // A name the workbook lacks is refused, naming its sheets.
    let refused = read(
        &bytes,
        &Ask {
            range: Some("Sheet9".into()),
            ..ask()
        },
    )
    .unwrap_err();
    assert_eq!(code(refused, "Data, AB1, Sheet1"), "invalid_request");
}

#[test]
fn formulas_show_as_cached_values_as_text_or_both() {
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    sheet.write_number(0, 0, 2).unwrap();
    sheet.write_number(0, 1, 3).unwrap();
    sheet
        .write_formula(
            0,
            2,
            rust_xlsxwriter::Formula::new("=A1+B1").set_result("5"),
        )
        .unwrap();
    let bytes = book.save_to_buffer().unwrap();
    let with = |values| read(&bytes, &Ask { values, ..ask() }).unwrap();
    assert_eq!(cells(&with(XlsxValues::Cached)), [["2", "3", "5"]]);
    assert_eq!(cells(&with(XlsxValues::Formulas)), [["2", "3", "=A1+B1"]]);
    let both = with(XlsxValues::Both);
    assert_eq!(cells(&both), [["2", "3", "5"]]);
    assert_eq!(
        both.formulas,
        [XlsxFormula {
            cell: "C1".into(),
            formula: "=A1+B1".into()
        }]
    );
}

#[test]
fn dates_show_as_iso_or_as_serial_numbers_and_merged_ranges_are_named() {
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    let day = Format::new().set_num_format("yyyy-mm-dd");
    let moment = Format::new().set_num_format("yyyy-mm-dd hh:mm");
    sheet
        .write_datetime_with_format(0, 0, &ExcelDateTime::from_ymd(2026, 12, 2).unwrap(), &day)
        .unwrap();
    sheet
        .write_datetime_with_format(
            0,
            1,
            &ExcelDateTime::from_ymd(2026, 12, 2)
                .unwrap()
                .and_hms(9, 30, 0)
                .unwrap(),
            &moment,
        )
        .unwrap();
    sheet
        .merge_range(2, 0, 3, 1, "merged", &Format::new())
        .unwrap();
    let bytes = book.save_to_buffer().unwrap();
    let iso = read(&bytes, &ask()).unwrap();
    assert_eq!(cells(&iso)[0], ["2026-12-02", "2026-12-02T09:30:00"]);
    assert_eq!(iso.merged, ["A3:B4"]);
    let serial = read(
        &bytes,
        &Ask {
            dates: XlsxDates::Serial,
            ..ask()
        },
    )
    .unwrap();
    let serial = cells(&serial);
    assert_eq!(serial[0][0], "46358");
    assert!(serial[0][1].starts_with("46358.3958"), "{serial:?}");
    // A merged range outside the cells read is not listed.
    assert!(read_range(&bytes, "A1:B1").merged.is_empty());
}

#[test]
fn a_row_past_the_answers_bound_is_cut_and_says_so() {
    let long = "x".repeat(20_000);
    let row: Vec<_> = (0..10).map(|_| t(&long)).collect();
    let bytes = workbook(&[sheet("Wide", vec![row.clone(), row])]);
    let reading = read(&bytes, &ask()).unwrap();
    assert!(reading.truncated);
    assert!(
        reading.rows.len() <= MAX_XLSX_TEXT_BYTES,
        "{}",
        reading.rows.len()
    );
    assert_eq!(reading.range, "A1:J1");
    assert_eq!(reading.next_offset, Some(1));
}

#[test]
fn a_read_one_past_each_bound_refuses_document_limit_naming_it() {
    for length in [0, MAX_XLSX_READ_ROWS + 1] {
        let refused = check(length).unwrap_err();
        assert_eq!(code(refused, "MAX_XLSX_READ_ROWS"), "document_limit");
    }
    let bytes = workbook(&[sheet("Data", vec![vec![t("a")]])]);
    let refused = read(
        &bytes,
        &Ask {
            range: Some("Data!A1048577".into()),
            ..ask()
        },
    )
    .unwrap_err();
    assert_eq!(code(refused, "MAX_XLSX_ROWS"), "document_limit");
    let many: Vec<_> = (0..=MAX_XLSX_SHEETS)
        .map(|n| super::sheet(&format!("S{n}"), vec![]))
        .collect();
    let mut book = Workbook::new();
    for sheet in &many {
        book.add_worksheet().set_name(&sheet.name).unwrap();
    }
    let refused = read(&book.save_to_buffer().unwrap(), &ask()).unwrap_err();
    assert_eq!(code(refused, "MAX_XLSX_SHEETS"), "document_limit");
}

/// The Go bridge had no column bound; a cell past XFD does not exist.
#[test]
fn a_range_past_column_xfd_refuses_document_limit_naming_the_bound() {
    let bytes = workbook(&[sheet("Data", vec![vec![t("a")]])]);
    for range in ["Data!XFE1", "Data!A1:XFE2", "XFE1"] {
        let refused = read(
            &bytes,
            &Ask {
                range: Some(range.into()),
                ..ask()
            },
        )
        .unwrap_err();
        assert_eq!(
            code(refused, "MAX_XLSX_COLUMNS"),
            "document_limit",
            "{range}"
        );
    }
    // XFD itself is the last column, and reads.
    let last = read_range(&bytes, "Data!XFD1");
    assert_eq!((last.range.as_str(), last.rows.as_str()), ("XFD1", ""));
}

#[test]
fn a_damaged_workbook_refuses_document_damaged_never_a_panic() {
    let bytes = workbook(&[sheet("Data", vec![vec![t("a"), n(1.0)]; 50])]);
    for cut in [10, bytes.len() / 3, bytes.len() / 2, bytes.len() - 30] {
        let refused = read(&bytes[..cut], &ask()).unwrap_err();
        assert_eq!(refused.code, "document_damaged", "cut at {cut}");
    }
    let refused = read(b"not a workbook at all", &ask()).unwrap_err();
    assert_eq!(refused.code, "document_damaged");
    // A sheet whose XML is broken.
    let broken = rewritten(
        &bytes,
        &[crate::package::Change::Put {
            name: "xl/worksheets/sheet1.xml",
            bytes: b"<worksheet><sheetData><row><c r=\"A1\"></row></sheetData>",
        }],
    );
    let refused = read(&broken, &ask()).unwrap_err();
    assert_eq!(refused.code, "document_damaged");
    // A legacy .xls is not read here.
    let mut legacy = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    legacy.extend([0; 512]);
    assert_eq!(
        read(&legacy, &ask()).unwrap_err().code,
        "format_unsupported"
    );
}
