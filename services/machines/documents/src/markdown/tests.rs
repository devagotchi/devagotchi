use super::*;

fn text(s: &str) -> Inline {
    Inline::Text(s.into())
}

#[test]
fn headings_paragraphs_and_marks_become_blocks_and_runs() {
    let blocks =
        parse("# Title\n\nSome *soft* and **strong** `code` ~~gone~~.\nNext line.").unwrap();
    assert_eq!(
        blocks,
        [
            Block::Heading {
                level: 1,
                inlines: vec![text("Title")]
            },
            Block::Paragraph(vec![
                text("Some "),
                Inline::Emphasis(vec![text("soft")]),
                text(" and "),
                Inline::Strong(vec![text("strong")]),
                text(" "),
                Inline::Code("code".into()),
                text(" "),
                Inline::Strikethrough(vec![text("gone")]),
                text("."),
                text(" "),
                text("Next line."),
            ])
        ]
    );
}

#[test]
fn tight_and_loose_list_items_hold_their_text_and_nested_lists() {
    let blocks = parse("1. one\n2. two\n   - inner\n\n- [x] done\n").unwrap();
    let Block::List { start, items } = &blocks[0] else {
        panic!("{blocks:?}")
    };
    assert_eq!(*start, Some(1));
    assert_eq!(items[0], [Block::Paragraph(vec![text("one")])]);
    assert_eq!(items[1][0], Block::Paragraph(vec![text("two")]));
    assert!(matches!(&items[1][1], Block::List { start: None, .. }));
    let Block::List { start: None, items } = &blocks[1] else {
        panic!("{blocks:?}")
    };
    assert_eq!(
        items[0],
        [Block::Paragraph(vec![text("[x] "), text("done")])]
    );
}

#[test]
fn a_table_keeps_its_header_rows_and_alignment() {
    let blocks = parse("| a | b |\n|:--|--:|\n| 1 | **2** |\n").unwrap();
    assert_eq!(
        blocks,
        [Block::Table {
            columns: vec![Align::Left, Align::Right],
            header: vec![vec![text("a")], vec![text("b")]],
            rows: vec![vec![vec![text("1")], vec![Inline::Strong(vec![text("2")])]]],
        }]
    );
}

#[test]
fn code_quotes_links_images_and_rules_keep_their_content() {
    let blocks = parse(
        "```rust title\nfn main() {}\n```\n\n> quoted\n\n[site](https://example.org) ![a cat](img/cat.png)\n\n---\n",
    )
    .unwrap();
    assert_eq!(
        blocks[0],
        Block::Code {
            lang: Some("rust".into()),
            text: "fn main() {}\n".into()
        }
    );
    assert_eq!(
        blocks[1],
        Block::Quote(vec![Block::Paragraph(vec![text("quoted")])])
    );
    assert_eq!(
        blocks[2],
        Block::Paragraph(vec![
            Inline::Link {
                url: "https://example.org".into(),
                inlines: vec![text("site")]
            },
            text(" "),
            Inline::Image {
                source: "img/cat.png".into(),
                alt: "a cat".into()
            },
        ])
    );
    assert_eq!(blocks[3], Block::Rule);
}

/// Markup of the PDF engine, math and HTML are text like any other: a writer shows them as
/// written.
#[test]
fn typst_syntax_math_and_html_stay_plain_text() {
    let source =
        "#import \"@preview/x:0.1.0\": *\n\n#read(\"/etc/passwd\") $x^2$ <b>bold</b> [[wiki]]";
    let blocks = parse(source).unwrap();
    let all: String = blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph(inlines) => plain(inlines),
            other => panic!("{other:?}"),
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(all.contains("#import \"@preview/x:0.1.0\": *"), "{all}");
    assert!(
        all.contains("#read(\"/etc/passwd\") $x^2$ <b>bold</b> [[wiki]]"),
        "{all}"
    );
}

#[test]
fn images_are_listed_once_each_in_order_and_bounded() {
    assert_eq!(
        images("![a](x.png) ![b](y.jpg) ![c](x.png)").unwrap(),
        ["x.png", "y.jpg"]
    );
    let many: String = (0..=MAX_MARKDOWN_IMAGES)
        .map(|n| format!("![i](i{n}.png) "))
        .collect();
    let refused = images(&many).unwrap_err();
    assert_eq!(refused.code, "document_limit");
    assert!(refused.message.contains("MAX_MARKDOWN_IMAGES"));
}

#[test]
fn nesting_past_the_bound_is_refused_not_a_stack_overflow() {
    let deep = ">".repeat(MAX_MARKDOWN_DEPTH + 5) + " deep";
    let refused = parse(&deep).unwrap_err();
    assert_eq!(refused.code, "document_limit");
    assert!(refused.message.contains("MAX_MARKDOWN_DEPTH"));
    // Just under the bound is read.
    assert!(parse(&(">".repeat(MAX_MARKDOWN_DEPTH - 3) + " ok")).is_ok());
}

#[test]
fn a_page_break_is_a_block_of_its_own_and_other_html_stays_text() {
    let blocks = parse(
        "one\n\n<!-- pagebreak -->\n\ntwo\n\n<div style=\"page-break-before: always;\"></div>\n\nthree\n\n<div>kept</div>\n",
    )
    .unwrap();
    assert_eq!(blocks[1], Block::PageBreak);
    assert_eq!(blocks[3], Block::PageBreak);
    assert!(matches!(&blocks[5], Block::Code { lang: None, text } if text.contains("kept")));
    let blocks = parse("one\n\n\\pagebreak\n\ntwo\n").unwrap();
    assert_eq!(blocks[1], Block::PageBreak);
}
