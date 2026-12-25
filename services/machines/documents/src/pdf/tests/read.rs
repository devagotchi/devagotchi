//! `read_pdf`: text by page, paging from either end, metadata, a drawn page, and the bounds.

use super::*;
use crate::pdf::read::{check, page_image};
use devagotchi_contracts::{MAX_PAGE_IMAGE_WIDTH, MAX_PDF_TEXT_BYTES};

fn ask(offset: i64, length: u32) -> Ask {
    Ask {
        offset,
        length,
        include_metadata: true,
    }
}

#[test]
fn pages_read_back_in_order_from_the_start_and_from_the_end() {
    let bytes = by_hand(&["one", "two", "three", "four", "five"]);
    let reading = read_pdf(&bytes, ask(1, 2)).unwrap();
    assert_eq!((reading.total_pages, reading.from, reading.to), (5, 2, 3));
    let pages: Vec<_> = reading
        .pages
        .iter()
        .map(|page| (page.page, squeezed(&page.text)))
        .collect();
    assert_eq!(pages, [(2, "two".to_owned()), (3, "three".to_owned())]);
    assert_eq!(reading.next_offset, Some(3));
    let tail = read_pdf(&bytes, ask(-2, 10)).unwrap();
    assert_eq!((tail.from, tail.to, tail.next_offset), (4, 5, None));
    assert_eq!(squeezed(&tail.pages[1].text), "five");
    // Past the end is not an error: nothing is read and nothing follows.
    let past = read_pdf(&bytes, ask(9, 1)).unwrap();
    assert_eq!(
        (past.from, past.to, past.pages.len(), past.next_offset),
        (0, 0, 0, None)
    );
    // A file with no title or author says none.
    assert_eq!((past.title, past.author), (None, None));
}

/// The Go bridge read a length of 1000 as "the whole document"; here a length is a length.
#[test]
fn a_length_reads_that_many_pages_and_no_more() {
    let names: Vec<String> = (1..=12).map(|n| format!("page{n}")).collect();
    let bytes = by_hand(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let reading = read_pdf(&bytes, ask(0, 3)).unwrap();
    assert_eq!(reading.pages.len(), 3);
    assert_eq!(texts(&bytes).len(), 12);
}

#[test]
fn a_page_is_drawn_as_a_png_of_the_asked_width() {
    let bytes = by_hand(&["drawn"]);
    let drawn = page_image(&bytes, 1, 400).unwrap();
    assert!(drawn.png.starts_with(b"\x89PNG\r\n\x1a\n"));
    // 612 by 792 points at 400 pixels wide: 517.6 pixels high, drawn as 518.
    assert_eq!(drawn.width, 400);
    assert_eq!(drawn.height, 518);
    let refused = page_image(&bytes, 2, 400).unwrap_err();
    assert_eq!(code(refused, "1..=1"), "invalid_request");
}

#[test]
fn a_read_one_past_each_bound_refuses_document_limit_naming_it() {
    let bytes = by_hand(&["x"]);
    assert_eq!(
        code(
            read_pdf(&bytes, ask(0, MAX_PDF_READ_PAGES + 1)).unwrap_err(),
            "MAX_PDF_READ_PAGES"
        ),
        "document_limit"
    );
    assert_eq!(
        code(
            check(1, Some(MAX_PAGE_IMAGE_WIDTH + 1)).unwrap_err(),
            "MAX_PAGE_IMAGE_WIDTH"
        ),
        "document_limit"
    );
    // The answer's text bound cuts a page rather than refusing it.
    let long = "word ".repeat(MAX_PDF_TEXT_BYTES / 4);
    let reading = read_pdf(&pdf(&long), ask(0, 50)).unwrap();
    let carried: usize = reading.pages.iter().map(|page| page.text.len()).sum();
    assert!(carried <= MAX_PDF_TEXT_BYTES, "{carried}");
    assert!(reading.next_offset.is_some() || reading.pages.iter().any(|page| page.truncated));
}

#[test]
fn a_truncated_or_corrupt_pdf_refuses_document_damaged_never_a_panic() {
    let whole = by_hand(&["one", "two"]);
    for cut in [0, 8, whole.len() / 3, whole.len() / 2] {
        let refused = read_pdf(&whole[..cut], ask(0, 10));
        // lopdf repairs what it can; whatever it cannot read is refused, never a panic.
        if let Err(refused) = refused {
            assert_eq!(refused.code, "document_damaged", "cut at {cut}: {refused}");
        }
    }
    let refused = read_pdf(b"%PDF-1.7\nthis is not a PDF body", ask(0, 1)).unwrap_err();
    assert_eq!(refused.code, "document_damaged");
    let refused = read_pdf(b"plain text", ask(0, 1)).unwrap_err();
    assert_eq!(refused.code, "document_damaged");
    assert!(page_image(b"plain text", 1, 100).is_err());
}

#[test]
fn an_encrypted_pdf_says_so_or_refuses_document_encrypted() {
    let mut document = lopdf::Document::load_mem(&by_hand(&["secret"])).unwrap();
    let id = vec![
        Object::string_literal("0123456789abcdef"),
        Object::string_literal("0123456789abcdef"),
    ];
    document.trailer.set("ID", Object::Array(id));
    let state = lopdf::EncryptionState::try_from(lopdf::EncryptionVersion::V2 {
        document: &document,
        owner_password: "owner",
        user_password: "user",
        key_length: 128,
        permissions: lopdf::Permissions::all(),
    })
    .unwrap();
    document.encrypt(&state).unwrap();
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    let refused = read_pdf(&bytes, ask(0, 1)).unwrap_err();
    assert_eq!(refused.code, "document_encrypted", "{refused}");
}
