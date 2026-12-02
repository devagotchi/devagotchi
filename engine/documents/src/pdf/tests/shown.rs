//! `read_file` on a PDF (DOC7): `auto` shows a prose page as text and a scanned, chart-like
//! or form-like page as an image, never costing more than drawing every page; an image costs
//! what the formula says and at most the budget; running headers and footers are kept once;
//! the answer pages through what one call cannot hold. Every PDF is made here: the prose by
//! this crate's writer, the rest by hand with lopdf.

use super::*;
use crate::pdf::draw::fit;
use crate::pdf::glance::{Glance, Letters, glance, judge};
use crate::pdf::shown::{Ask, Shown, drop_repeated, show};
use devagotchi_contracts::{
    MAX_SHOWN_BYTES, MAX_VISUAL_EDGE, MAX_VISUAL_TOKENS, ReadAs, ShownAs, text_tokens,
    visual_tokens,
};

/// One hand-made page: what it draws, whether `/Im1` (a 120 by 160 grey scan) is among its
/// resources, and how many form fields it has.
struct Sheet {
    operations: Vec<Operation>,
    image: bool,
    fields: usize,
}

fn op(operator: &str, operands: Vec<Object>) -> Operation {
    Operation::new(operator, operands)
}

/// A line of Helvetica at `y`.
fn line(y: i64, text: &str) -> Vec<Operation> {
    vec![
        op("BT", vec![]),
        op("Tf", vec!["F1".into(), 11.into()]),
        op("Td", vec![72.into(), y.into()]),
        op("Tj", vec![Object::string_literal(text)]),
        op("ET", vec![]),
    ]
}

fn rect(x: i64, y: i64, w: i64, h: i64, paint: &str) -> Vec<Operation> {
    vec![
        op("re", vec![x.into(), y.into(), w.into(), h.into()]),
        op(paint, vec![]),
    ]
}

fn segment(x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<Operation> {
    vec![
        op("m", vec![x0.into(), y0.into()]),
        op("l", vec![x1.into(), y1.into()]),
        op("S", vec![]),
    ]
}

/// A4 pages made by hand with lopdf.
fn made(sheets: Vec<Sheet>) -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let font = document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    // A scan's grain: a gradient with a little noise, as paper under a scanner.
    let mut seed = 7u32;
    let pixels: Vec<u8> = (0..120 * 160)
        .map(|i| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (200 + (i % 120) / 4) as u8 ^ ((seed >> 16) as u8 & 0x0f)
        })
        .collect();
    let scan = document.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => 120,
            "Height" => 160,
            "ColorSpace" => "DeviceGray",
            "BitsPerComponent" => 8,
        },
        pixels,
    ));
    let pages_id = document.new_object_id();
    let mut kids = Vec::new();
    for sheet in sheets {
        let content = Content {
            operations: sheet.operations,
        };
        let stream = document.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let mut resources = dictionary! { "Font" => dictionary! { "F1" => font } };
        if sheet.image {
            resources.set("XObject", dictionary! { "Im1" => scan });
        }
        let fields: Vec<Object> = (0..sheet.fields)
            .map(|n| {
                document
                    .add_object(dictionary! {
                        "Type" => "Annot",
                        "Subtype" => "Widget",
                        "FT" => "Tx",
                        "T" => Object::string_literal(format!("field{n}")),
                        "Rect" => vec![200.into(), 700.into(), 400.into(), 720.into()],
                    })
                    .into()
            })
            .collect();
        let mut page = dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => stream,
            "Resources" => resources,
        };
        if !fields.is_empty() {
            page.set("Annots", fields);
        }
        kids.push(Object::Reference(document.add_object(page)));
    }
    let count = kids.len() as i64;
    document.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => count,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        }),
    );
    let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    document.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    bytes
}

/// A scanned page: one image over the whole page, no text.
fn scanned() -> Sheet {
    Sheet {
        operations: vec![
            op("q", vec![]),
            op(
                "cm",
                vec![
                    595.into(),
                    0.into(),
                    0.into(),
                    842.into(),
                    0.into(),
                    0.into(),
                ],
            ),
            op("Do", vec!["Im1".into()]),
            op("Q", vec![]),
        ],
        image: true,
        fields: 0,
    }
}

/// A bar chart: a title, axes, gridlines, eight bars and their labels.
fn chart() -> Sheet {
    let mut operations = line(780, "Sales by region, 2026");
    operations.extend(segment(80, 200, 80, 700));
    operations.extend(segment(80, 200, 540, 200));
    for grid in 1..=5 {
        operations.extend(segment(80, 200 + grid * 100, 540, 200 + grid * 100));
    }
    for (n, height) in [120, 340, 260, 410, 180, 300, 220, 380]
        .into_iter()
        .enumerate()
    {
        let x = 95 + n as i64 * 55;
        operations.extend(rect(x, 200, 40, height, "f"));
        operations.extend(line(185, &format!("R{n}")));
    }
    Sheet {
        operations,
        image: false,
        fields: 0,
    }
}

/// A form: a title, six labels each beside an empty box, and one field.
fn form() -> Sheet {
    let mut operations = line(780, "Application form");
    for (n, label) in ["Name", "Address", "City", "Phone", "Email", "Date"]
        .into_iter()
        .enumerate()
    {
        let y = 700 - n as i64 * 60;
        operations.extend(line(y, &format!("{label}:")));
        operations.extend(rect(200, y - 6, 300, 24, "S"));
    }
    Sheet {
        operations,
        image: false,
        fields: 1,
    }
}

/// Prose by this crate's writer: two pages of paragraphs.
fn prose() -> Vec<u8> {
    let paragraph = "The committee met on Tuesday to review the budget for the coming year. \
        Members agreed that the reserve should cover six months of running costs, and asked \
        the treasurer to report on the new supplier contracts before the next meeting.";
    let mut markdown = String::from("# Minutes\n\n");
    for _ in 0..12 {
        markdown.push_str(paragraph);
        markdown.push_str("\n\n");
    }
    pdf(&markdown)
}

fn ask(offset: i64, length: u32, read_as: ReadAs) -> Ask {
    Ask {
        offset,
        length,
        read_as,
        budget: MAX_SHOWN_BYTES,
        max_tokens: MAX_VISUAL_TOKENS,
    }
}

fn tokens(shown: &Shown) -> u64 {
    shown.pages.iter().map(|page| page.tokens).sum()
}

#[test]
fn auto_shows_prose_as_text_and_a_scan_a_chart_and_a_form_as_images() {
    let cases: [(&str, Vec<u8>, ShownAs); 4] = [
        ("prose", prose(), ShownAs::Text),
        ("scan", made(vec![scanned()]), ShownAs::Image),
        ("chart", made(vec![chart()]), ShownAs::Image),
        ("form", made(vec![form()]), ShownAs::Image),
    ];
    for (name, bytes, expected) in cases {
        let auto = show(&bytes, ask(0, 1, ReadAs::Auto)).unwrap();
        let page = &auto.pages[0];
        assert_eq!(page.shown_as, expected, "{name}: {:?}", page.why);
        let images = show(&bytes, ask(0, 1, ReadAs::Images)).unwrap();
        // auto never costs more than drawing the page.
        assert!(
            tokens(&auto) <= tokens(&images),
            "{name}: {} > {}",
            tokens(&auto),
            tokens(&images)
        );
        let text = show(&bytes, ask(0, 1, ReadAs::Text)).unwrap();
        match expected {
            ShownAs::Text => {
                assert_eq!(page.why, None);
                assert_eq!(page.tokens, text_tokens(page.text.as_deref().unwrap()));
                assert_eq!(tokens(&auto), tokens(&text));
            }
            _ => {
                // The text alternative is cheaper only because it loses the page.
                assert!(page.why.is_some(), "{name}");
                assert_eq!(tokens(&auto), tokens(&images));
            }
        }
        eprintln!(
            "{name}: auto {} ({:?}), text {}, images {}",
            tokens(&auto),
            page.why,
            tokens(&text),
            tokens(&images)
        );
    }
}

#[test]
fn a_page_image_costs_what_the_formula_says_and_at_most_the_budget() {
    for bytes in [made(vec![scanned()]), prose()] {
        let shown = show(&bytes, ask(0, 1, ReadAs::Images)).unwrap();
        let page = &shown.pages[0];
        let image = page.image.as_ref().unwrap();
        assert_eq!(page.tokens, visual_tokens(image.width, image.height));
        assert!(page.tokens <= MAX_VISUAL_TOKENS, "{}", page.tokens);
        assert!(image.width.max(image.height) <= MAX_VISUAL_EDGE);
        assert_eq!(shown.pictures.len(), image.bytes);
        let magic: &[u8] = if image.mime_type == "image/png" {
            b"\x89PNG"
        } else {
            b"\xff\xd8\xff"
        };
        assert!(shown.pictures.starts_with(magic), "{}", image.mime_type);
        assert!(shown.pictures.len().div_ceil(3) * 4 <= MAX_SHOWN_BYTES);
    }
    // The widest drawing within the budget: one pixel wider would pass it.
    for (wide, high) in [
        (595.28, 841.89),
        (612.0, 792.0),
        (842.0, 595.0),
        (200.0, 4000.0),
    ] {
        let (width, height) = fit(wide, high, MAX_VISUAL_TOKENS);
        assert!(visual_tokens(width, height) <= MAX_VISUAL_TOKENS);
        assert!(width.max(height) <= MAX_VISUAL_EDGE);
        let next = ((f64::from(width) + 1.5) * f64::from(high) / f64::from(wide)).ceil() as u32;
        assert!(
            visual_tokens(width + 1, next) > MAX_VISUAL_TOKENS
                || width + 1 > MAX_VISUAL_EDGE
                || next > MAX_VISUAL_EDGE,
            "{wide}x{high}: {width} is not the widest"
        );
    }
    // A4 at 1,568 tokens: 924 by at most 1,308 pixels, 33 by 47 patches.
    assert_eq!(fit(595.28, 841.89, MAX_VISUAL_TOKENS).0, 924);
}

#[test]
fn a_header_and_footer_on_every_page_are_shown_on_the_first_only() {
    let sections = ["Northern markets", "Southern markets", "Online sales"];
    let sheets = (1..=3)
        .map(|n| {
            let mut operations = line(800, "ACME Quarterly Report");
            operations.extend(line(700, sections[n - 1]));
            operations.extend(line(680, "Revenue grew in every region this quarter."));
            operations.extend(line(
                660,
                &format!("{} closed {n} new accounts.", sections[n - 1]),
            ));
            operations.extend(line(640, &format!("Costs in {} fell.", sections[n - 1])));
            operations.extend(line(40, &format!("Page {n} of 3")));
            Sheet {
                operations,
                image: false,
                fields: 0,
            }
        })
        .collect();
    let bytes = made(sheets);
    let shown = show(&bytes, ask(0, 3, ReadAs::Auto)).unwrap();
    let texts: Vec<&str> = shown
        .pages
        .iter()
        .map(|page| page.text.as_deref().unwrap())
        .collect();
    assert!(texts[0].contains("ACME Quarterly Report") && texts[0].contains("Page 1 of 3"));
    for (n, text) in texts.iter().enumerate().skip(1) {
        assert!(!text.contains("ACME"), "page {}: {text}", n + 1);
        assert!(!text.contains("Page "), "page {}: {text}", n + 1);
        assert!(text.starts_with(sections[n]), "{text}");
        // A line every page has, but not at an edge, stays.
        assert!(text.contains("Revenue grew"));
    }
    assert_eq!(shown.notes.len(), 1);
    assert!(
        shown.notes[0].contains("\"ACME Quarterly Report\""),
        "{}",
        shown.notes[0]
    );
    assert!(
        shown.notes[0].contains("\"Page 1 of 3\""),
        "{}",
        shown.notes[0]
    );
    // Pages that share no line keep every line.
    let mut alone = [String::from("one\ntwo\n"), String::from("three\nfour\n")];
    let [a, b] = &mut alone;
    assert!(drop_repeated(&mut [a, b]).is_empty());
    assert_eq!(alone[1], "three\nfour\n");
}

#[test]
fn what_one_answer_cannot_hold_is_left_for_the_next_call() {
    let bytes = made(vec![chart(), scanned(), form()]);
    let mut seen = Vec::new();
    let mut offset = 0;
    for _ in 0..4 {
        let shown = show(&bytes, ask(offset, 3, ReadAs::Auto)).unwrap();
        assert!(!shown.pages.is_empty());
        let used: usize = shown.pictures.len().div_ceil(3) * 4;
        assert!(used <= MAX_SHOWN_BYTES, "{used}");
        seen.extend(shown.pages.iter().map(|page| (page.page, page.shown_as)));
        match shown.next_offset {
            Some(next) => offset = next,
            None => break,
        }
    }
    assert_eq!(
        seen,
        [
            (1, ShownAs::Image),
            (2, ShownAs::Image),
            (3, ShownAs::Image)
        ]
    );
    // A small budget draws a first page smaller rather than refusing it.
    let small = show(
        &made(vec![scanned()]),
        Ask {
            budget: 40_000,
            ..ask(0, 1, ReadAs::Images)
        },
    )
    .unwrap();
    assert!(small.pages[0].tokens < MAX_VISUAL_TOKENS);
    assert!(small.pictures.len().div_ceil(3) * 4 <= 40_000);
}

#[test]
fn as_text_shows_every_page_as_text_and_a_bad_window_is_refused() {
    let bytes = made(vec![scanned(), chart()]);
    let shown = show(&bytes, ask(-1, 5, ReadAs::Text)).unwrap();
    assert_eq!(shown.pages.len(), 1);
    assert_eq!(shown.pages[0].page, 2);
    assert_eq!(shown.pages[0].shown_as, ShownAs::Text);
    assert!(
        shown.pages[0]
            .text
            .as_deref()
            .unwrap()
            .contains("Sales by region")
    );
    assert_eq!(shown.next_offset, None);
    let refused = show(&bytes, ask(0, 51, ReadAs::Auto)).unwrap_err();
    assert_eq!(code(refused, "MAX_PDF_READ_PAGES"), "document_limit");
    let refused = show(b"%PDF-1.7 not really", ask(0, 1, ReadAs::Auto)).unwrap_err();
    assert_eq!(refused.code, "document_damaged");
}

/// The measured values behind `glance`'s thresholds (documents plan, DOC7).
#[test]
fn the_usable_text_heuristic_on_measured_pages_and_strings() {
    let prose_bytes = prose();
    let document = lopdf::Document::load_mem(&prose_bytes).unwrap();
    let pages = document.get_pages();
    let text = document.extract_text(&[1]).unwrap();
    let looked = glance(&document, pages[&1]);
    eprintln!("prose: {:?} {:?}", Letters::of(&text), looked);
    assert_eq!(judge(&text, &looked), None);
    for (name, sheet) in [("scan", scanned()), ("chart", chart()), ("form", form())] {
        let bytes = made(vec![sheet]);
        let document = lopdf::Document::load_mem(&bytes).unwrap();
        let text = document.extract_text(&[1]).unwrap();
        let looked = glance(&document, document.get_pages()[&1]);
        eprintln!(
            "{name}: {:?} {:?} {:?}",
            Letters::of(&text),
            looked,
            judge(&text, &looked)
        );
        assert!(judge(&text, &looked).is_some(), "{name}");
    }
    // Strings: prose in three scripts is usable; replacement and private-use soup, and
    // symbol soup, are not.
    for usable in [
        "The reserve covers six months of costs.",
        "Η επιτροπή συνεδρίασε την Τρίτη.",
        "Комитет собрался во вторник.",
        "Totals: 1,204.50 (2025) and 1,388.25 (2026).",
    ] {
        assert_eq!(Letters::of(usable).garbled(), None, "{usable}");
    }
    for garbled in [
        "\u{FFFD}\u{FFFD}\u{FFFD} \u{FFFD}\u{FFFD}a\u{FFFD}",
        "\u{E001}\u{E002}\u{E003}\u{E004} text",
        "\u{1}\u{2}\u{3}\u{4}\u{5}\u{6} ab",
        "†‡§¶•°±×÷ ¤¦¨©",
    ] {
        assert!(Letters::of(garbled).garbled().is_some(), "{garbled:?}");
    }
    // A blank page is text (nothing to see); a page that draws but has no text is drawn.
    assert_eq!(judge("", &Glance::default()), None);
    let drawn = Glance {
        segments: 3,
        ..Glance::default()
    };
    assert!(judge("  \n", &drawn).is_some());
}
