//! `edit_xlsx`: cells written into a range, styles and every other part kept, `<dimension>`
//! made true, the calculation chain dropped, formulas never split, and the bounds.

use super::*;
use crate::package::Change;
use crate::xlsx::edit::{Edit, edit};
use devagotchi_contracts::{MAX_XLSX_CELL_CHARS, MAX_XML_DEPTH};
use rust_xlsxwriter::{Chart, ChartType, Format, Note, Workbook};

const SHEET: &str = "xl/worksheets/sheet1.xml";

fn edited(bytes: &[u8], range: &str, rows: Vec<Vec<Option<XlsxCell>>>) -> Vec<u8> {
    edit(
        bytes,
        &Edit {
            range,
            rows: &rows,
            literal_strings: false,
        },
    )
    .unwrap()
    .bytes
}

fn refused(bytes: &[u8], range: &str, rows: Vec<Vec<Option<XlsxCell>>>) -> BridgeError {
    edit(
        bytes,
        &Edit {
            range,
            rows: &rows,
            literal_strings: false,
        },
    )
    .unwrap_err()
}

fn sheet_xml(bytes: &[u8]) -> String {
    String::from_utf8(part(bytes, SHEET).unwrap()).unwrap()
}

/// A workbook with a bold cell, a chart and a comment (a note), as Excel users make them.
fn decorated() -> Vec<u8> {
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    sheet.set_name("Sales").unwrap();
    let bold = Format::new().set_bold();
    sheet
        .write_string_with_format(0, 0, "Month", &bold)
        .unwrap();
    sheet
        .write_string_with_format(0, 1, "Total", &bold)
        .unwrap();
    for (row, total) in [(1u32, 10.0), (2, 20.0), (3, 30.0)] {
        sheet.write_string(row, 0, format!("M{row}")).unwrap();
        sheet.write_number(row, 1, total).unwrap();
    }
    let mut chart = Chart::new(ChartType::Column);
    chart
        .add_series()
        .set_categories("Sales!$A$2:$A$4")
        .set_values("Sales!$B$2:$B$4");
    sheet.insert_chart(1, 4, &chart).unwrap();
    sheet
        .insert_note(0, 1, &Note::new("Totals are in dollars"))
        .unwrap();
    book.save_to_buffer().unwrap()
}

#[test]
fn written_cells_read_back_and_the_cells_beside_them_stay() {
    let bytes = workbook(&[
        sheet("First", vec![vec![t("keep")]]),
        sheet(
            "Data",
            vec![vec![t("a"), t("b"), t("c")], vec![n(1.0), n(2.0), n(3.0)]],
        ),
    ]);
    let result = edit(
        &bytes,
        &Edit {
            range: "Data!B2",
            rows: &[
                vec![n(20.0), t("thirty")],
                vec![t("new row"), None, Some(XlsxCell::Bool(true))],
            ],
            literal_strings: false,
        },
    )
    .unwrap();
    assert_eq!((result.sheets, result.cells), (2, 5));
    let reading = read_range(&result.bytes, "Data");
    assert_eq!(
        cells(&reading),
        [
            vec!["a", "b", "c"],
            vec!["1", "20", "thirty"],
            vec!["", "new row", "", "TRUE"],
        ]
    );
    assert_eq!(cells(&read_range(&result.bytes, "First")), [["keep"]]);
    // A formula is written as one; null empties a cell.
    let again = edited(&result.bytes, "Data!A1", vec![vec![t("=B2*2"), None]]);
    let both = read(
        &again,
        &Ask {
            range: Some("Data!A1:B1".into()),
            values: XlsxValues::Formulas,
            ..ask()
        },
    )
    .unwrap();
    assert_eq!(cells(&both), [["=B2*2"]]);
}

#[test]
fn an_edit_keeps_a_chart_a_comment_and_every_other_part_byte_for_byte() {
    let before = decorated();
    let after = edited(&before, "Sales!B3", vec![vec![n(25.0)], vec![n(35.0)]]);
    let mut original = zip::ZipArchive::new(std::io::Cursor::new(before.as_slice())).unwrap();
    let mut changed = zip::ZipArchive::new(std::io::Cursor::new(after.as_slice())).unwrap();
    let names = Package::open(&before).unwrap().names().unwrap();
    assert!(
        names.iter().any(|name| name.starts_with("xl/charts/chart")),
        "{names:?}"
    );
    assert!(
        names.iter().any(|name| name.starts_with("xl/comments")),
        "{names:?}"
    );
    for name in &names {
        if name == SHEET {
            continue;
        }
        let (crc, size, method) = {
            let file = original.by_name(name).unwrap();
            (file.crc32(), file.compressed_size(), file.compression())
        };
        let file = changed.by_name(name).unwrap();
        assert_eq!(
            (file.crc32(), file.compressed_size(), file.compression()),
            (crc, size, method),
            "{name} changed"
        );
        assert_eq!(part(&before, name), part(&after, name), "{name} changed");
    }
    assert_eq!(names.len(), changed.len());
    let totals = read_range(&after, "Sales!B1:B4");
    assert_eq!(cells(&totals), [["Total"], ["10"], ["25"], ["35"]]);
}

#[test]
fn an_overwritten_cell_keeps_its_style_and_a_new_one_takes_its_rows() {
    let before = decorated();
    let style_of = |xml: &str, cell: &str| {
        let at = xml.find(&format!("<c r=\"{cell}\"")).unwrap();
        let tag = &xml[at..at + xml[at..].find('>').unwrap()];
        tag.split(" s=\"")
            .nth(1)
            .map(|rest| rest[..rest.find('"').unwrap()].to_owned())
    };
    let bold = style_of(&sheet_xml(&before), "A1");
    assert!(bold.is_some());
    let after = edited(&before, "Sales!A1", vec![vec![t("Period")]]);
    assert_eq!(style_of(&sheet_xml(&after), "A1"), bold);
    assert_eq!(cells(&read_range(&after, "Sales!A1"))[0], ["Period"]);
}

/// The Go bridge left `<dimension>` as it was, so a reader trusting it missed the new cells.
#[test]
fn the_dimension_covers_the_cells_the_sheet_then_holds() {
    let bytes = workbook(&[sheet("S", vec![vec![t("a"), t("b")], vec![t("c")]])]);
    assert!(sheet_xml(&bytes).contains("<dimension ref=\"A1:B2\"/>"));
    let grown = edited(&bytes, "S!D5", vec![vec![n(1.0)]]);
    assert!(
        sheet_xml(&grown).contains("<dimension ref=\"A1:D5\"/>"),
        "{}",
        sheet_xml(&grown)
    );
    // A sheet with no dimension gets one.
    let xml = sheet_xml(&bytes).replace("<dimension ref=\"A1:B2\"/>", "");
    let bare = rewritten(
        &bytes,
        &[Change::Put {
            name: SHEET,
            bytes: xml.as_bytes(),
        }],
    );
    let given = edited(&bare, "S!C3", vec![vec![n(1.0)]]);
    assert!(sheet_xml(&given).contains("<dimension ref=\"A1:C3\"/>"));
}

#[test]
fn the_calculation_chain_is_dropped_with_its_references() {
    let bytes = workbook(&[sheet("S", vec![vec![n(1.0), t("=A1*2")]])]);
    let types = String::from_utf8(part(&bytes, "[Content_Types].xml").unwrap()).unwrap();
    let rels = String::from_utf8(part(&bytes, "xl/_rels/workbook.xml.rels").unwrap()).unwrap();
    let types = types.replace(
        "</Types>",
        "<Override PartName=\"/xl/calcChain.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.calcChain+xml\"/></Types>",
    );
    let rels = rels.replace(
        "</Relationships>",
        "<Relationship Id=\"rId99\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/calcChain\" Target=\"calcChain.xml\"/></Relationships>",
    );
    let chained = rewritten(
        &bytes,
        &[
            Change::Put {
                name: "[Content_Types].xml",
                bytes: types.as_bytes(),
            },
            Change::Put {
                name: "xl/_rels/workbook.xml.rels",
                bytes: rels.as_bytes(),
            },
            Change::Put {
                name: "xl/calcChain.xml",
                bytes: b"<calcChain xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><c r=\"B1\" i=\"1\"/></calcChain>",
            },
        ],
    );
    let after = edited(&chained, "S!A1", vec![vec![n(5.0)]]);
    assert_eq!(part(&after, "xl/calcChain.xml"), None);
    let types = String::from_utf8(part(&after, "[Content_Types].xml").unwrap()).unwrap();
    let rels = String::from_utf8(part(&after, "xl/_rels/workbook.xml.rels").unwrap()).unwrap();
    assert!(!types.contains("calcChain"), "{types}");
    assert!(!rels.contains("calcChain"), "{rels}");
    assert!(rels.contains("worksheets/sheet1.xml"));
    assert_eq!(cells(&read_range(&after, "S!A1"))[0], ["5"]);
}

#[test]
fn text_goes_to_the_shared_strings_with_true_counts_or_inline_without_them() {
    let bytes = workbook(&[sheet("S", vec![vec![t("old"), t("old")]])]);
    let after = edited(&bytes, "S!A1", vec![vec![t("new"), t("new"), t("other")]]);
    let table = String::from_utf8(part(&after, "xl/sharedStrings.xml").unwrap()).unwrap();
    // Two references to "old" released, three added; one entry kept, two added.
    assert!(table.contains("count=\"3\""), "{table}");
    assert!(table.contains("uniqueCount=\"3\""), "{table}");
    assert_eq!(cells(&read_range(&after, "S")), [["new", "new", "other"]]);
    // Numbers only: the writer keeps no shared strings, so text goes inline.
    let numbers = workbook(&[sheet("N", vec![vec![n(1.0)]])]);
    assert_eq!(part(&numbers, "xl/sharedStrings.xml"), None);
    let inline = edited(&numbers, "N!B1", vec![vec![t("a <b> & c")]]);
    assert_eq!(part(&inline, "xl/sharedStrings.xml"), None);
    assert!(sheet_xml(&inline).contains("t=\"inlineStr\""));
    assert_eq!(cells(&read_range(&inline, "N")), [["1", "a <b> & c"]]);
}

#[test]
fn an_edit_never_splits_a_shared_or_array_formula() {
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    sheet.set_name("F").unwrap();
    for row in 0..3 {
        sheet.write_number(row, 0, f64::from(row)).unwrap();
    }
    sheet.write_array_formula(0, 1, 2, 1, "{=A1:A3*2}").unwrap();
    let bytes = book.save_to_buffer().unwrap();
    let split = refused(&bytes, "F!B2", vec![vec![n(9.0)]]);
    assert_eq!(code(split, "B1:B3"), "invalid_request");
    // Every cell of it, written together, replaces it.
    let whole = edited(
        &bytes,
        "F!B1",
        vec![vec![n(1.0)], vec![n(2.0)], vec![n(3.0)]],
    );
    assert_eq!(cells(&read_range(&whole, "F!B1:B3")), [["1"], ["2"], ["3"]]);
}

/// The Go bridge had no column bound; a cell past XFD does not exist.
#[test]
fn rows_past_column_xfd_or_past_their_range_are_refused() {
    let bytes = workbook(&[sheet("S", vec![vec![t("a")]])]);
    let past = refused(&bytes, "S!XFD1", vec![vec![n(1.0), n(2.0)]]);
    assert_eq!(code(past, "MAX_XLSX_COLUMNS"), "document_limit");
    let named = refused(&bytes, "S!XFE1", vec![vec![n(1.0)]]);
    assert_eq!(code(named, "MAX_XLSX_COLUMNS"), "document_limit");
    let low = refused(&bytes, "S!A1048576", vec![vec![n(1.0)], vec![n(2.0)]]);
    assert_eq!(code(low, "MAX_XLSX_ROWS"), "document_limit");
    let outside = refused(&bytes, "S!A1:B2", vec![vec![n(1.0), n(2.0), n(3.0)]]);
    assert_eq!(code(outside, "A1:B2"), "invalid_request");
    // A range must name its sheet.
    assert_eq!(
        refused(&bytes, "B2", vec![vec![n(1.0)]]).code,
        "invalid_request"
    );
}

#[test]
fn an_edit_one_past_each_bound_refuses_document_limit_naming_it() {
    let bytes = workbook(&[sheet("S", vec![vec![t("a")]])]);
    let long = refused(
        &bytes,
        "S!A1",
        vec![vec![t(&"x".repeat(MAX_XLSX_CELL_CHARS + 1))]],
    );
    assert_eq!(code(long, "MAX_XLSX_CELL_CHARS"), "document_limit");
    let deep = format!(
        "<worksheet>{}<sheetData/>{}</worksheet>",
        "<extLst>".repeat(MAX_XML_DEPTH as usize),
        "</extLst>".repeat(MAX_XML_DEPTH as usize)
    );
    let nested = rewritten(
        &bytes,
        &[Change::Put {
            name: SHEET,
            bytes: deep.as_bytes(),
        }],
    );
    let refused_deep = refused(&nested, "S!A1", vec![vec![n(1.0)]]);
    assert_eq!(code(refused_deep, "MAX_XML_DEPTH"), "document_limit");
}

#[test]
fn a_damaged_workbook_refuses_document_damaged_never_a_panic() {
    let bytes = workbook(&[sheet("S", vec![vec![t("a"), n(1.0)]; 20])]);
    for cut in [10, bytes.len() / 2, bytes.len() - 30] {
        assert_eq!(
            refused(&bytes[..cut], "S!A1", vec![vec![n(1.0)]]).code,
            "document_damaged",
            "cut at {cut}"
        );
    }
    for broken in [
        "<worksheet><sheetData><row r=\"1\"><c r=\"A1\"></row></sheetData></worksheet>",
        "<worksheet><sheetData><row r=\"2\"/><row r=\"1\"/></sheetData></worksheet>",
        "<chartsheet/>",
    ] {
        let damaged = rewritten(
            &bytes,
            &[Change::Put {
                name: SHEET,
                bytes: broken.as_bytes(),
            }],
        );
        assert_eq!(
            refused(&damaged, "S!A1", vec![vec![n(1.0)]]).code,
            "document_damaged",
            "{broken}"
        );
    }
}
