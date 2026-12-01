//! `edit_pdf`: each step on the result of the one before, pages where they should be.

use super::*;
use crate::pdf::edit::{Pages, Step, edit};
use devagotchi_contracts::MAX_PDF_OPERATIONS;

fn pages(bytes: &[u8]) -> Vec<String> {
    texts(bytes).iter().map(|text| squeezed(text)).collect()
}

fn rotation(bytes: &[u8], page: u32) -> i64 {
    let document = lopdf::Document::load_mem(bytes).unwrap();
    let id = document.get_pages()[&page];
    document
        .get_dictionary(id)
        .unwrap()
        .get(b"Rotate")
        .and_then(Object::as_i64)
        .unwrap_or(0)
}

#[test]
fn delete_insert_rotate_and_merge_keep_the_expected_page_order() {
    let base = by_hand(&["A", "B", "C", "D"]);
    let other = by_hand(&["X", "Y"]);
    let merged = by_hand(&["Z"]);
    let edited = edit(
        &base,
        &[
            // A B C D -> A C D
            Step::Delete(&[2]),
            // A C D -> A X Y C D
            Step::Insert {
                at: 2,
                pages: Pages::Pdf(&other),
            },
            // ... -> A X Y C D Z
            Step::Merge(&merged),
            // ... -> M A X Y C D Z (markdown set by Typst, before page 1)
            Step::Insert {
                at: 1,
                pages: Pages::Markdown("Made from markdown"),
            },
            // Turn what is now page 3 (X) and the last (Z).
            Step::Rotate {
                pages: &[3, 7],
                degrees: 90,
            },
            // And Z once more, the other way round past zero.
            Step::Rotate {
                pages: &[7],
                degrees: -180,
            },
        ],
        &job(&[]),
    )
    .unwrap();
    assert_eq!(edited.pages, 7);
    assert_eq!(
        pages(&edited.bytes),
        // Typst numbers its pages; the hand-made pages have no number.
        ["Made from markdown 1", "A", "X", "Y", "C", "D", "Z"]
    );
    assert_eq!(rotation(&edited.bytes, 3), 90);
    assert_eq!(rotation(&edited.bytes, 7), 270);
    assert_eq!(rotation(&edited.bytes, 2), 0);
    // Pages carried from a nested tree keep what they inherited: their font, so their text.
    let document = lopdf::Document::load_mem(&edited.bytes).unwrap();
    for (_, id) in document.get_pages() {
        let page = document.get_dictionary(id).unwrap();
        assert!(page.get(b"MediaBox").is_ok() && page.get(b"Resources").is_ok());
    }
}

#[test]
fn an_edit_round_trips_through_a_typst_written_pdf() {
    let base = pdf("# One\n\nThe first page.");
    let edited = edit(
        &base,
        &[Step::Insert {
            at: 2,
            pages: Pages::Markdown("# Two\n\nThe second page, in Ελληνικά."),
        }],
        &job(&[]),
    )
    .unwrap();
    assert_eq!(
        pages(&edited.bytes),
        [
            "One The first page. 1",
            "Two The second page, in Ελληνικά. 1"
        ]
    );
}

#[test]
fn a_page_that_is_not_there_at_its_step_is_refused_and_nothing_is_made() {
    let base = by_hand(&["A", "B"]);
    // After the delete there is one page, so page 2 no longer exists.
    let refused = edit(&base, &[Step::Delete(&[1]), Step::Delete(&[2])], &job(&[])).unwrap_err();
    assert_eq!(code(refused, "step 2 names page 2"), "invalid_request");
    let refused = edit(&base, &[Step::Delete(&[1, 2])], &job(&[])).unwrap_err();
    assert_eq!(code(refused, "no pages"), "invalid_request");
    let refused = edit(
        &base,
        &[Step::Rotate {
            pages: &[1],
            degrees: 45,
        }],
        &job(&[]),
    )
    .unwrap_err();
    assert_eq!(code(refused, "45"), "invalid_request");
    let refused = edit(
        &base,
        &[Step::Insert {
            at: 4,
            pages: Pages::Markdown("x"),
        }],
        &job(&[]),
    )
    .unwrap_err();
    assert_eq!(code(refused, "1..=3"), "invalid_request");
}

#[test]
fn an_edit_one_past_the_operations_bound_refuses_document_limit_naming_it() {
    let base = by_hand(&["A"]);
    let steps = vec![
        Step::Rotate {
            pages: &[1],
            degrees: 90
        };
        MAX_PDF_OPERATIONS + 1
    ];
    assert_eq!(
        code(
            edit(&base, &steps, &job(&[])).unwrap_err(),
            "MAX_PDF_OPERATIONS"
        ),
        "document_limit"
    );
    assert_eq!(
        code(
            edit(&base, &[], &job(&[])).unwrap_err(),
            "MAX_PDF_OPERATIONS"
        ),
        "document_limit"
    );
}

#[test]
fn a_damaged_pdf_or_source_refuses_document_damaged_never_a_panic() {
    let base = by_hand(&["A"]);
    let refused = edit(b"not a pdf", &[Step::Delete(&[1])], &job(&[])).unwrap_err();
    assert_eq!(refused.code, "document_damaged");
    let refused = edit(&base, &[Step::Merge(b"%PDF-1.4 cut")], &job(&[])).unwrap_err();
    assert_eq!(refused.code, "document_damaged");
}
