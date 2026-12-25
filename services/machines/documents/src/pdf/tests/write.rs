//! `write_pdf`: markdown in, a PDF out that reads back as it was written.

use super::*;
use crate::pdf::world::JobWorld;
use crate::pdf::write::source;
use devagotchi_contracts::{MAX_MARKDOWN_DEPTH, MAX_MARKDOWN_IMAGES};

#[test]
fn a_written_pdf_reads_back_its_headings_paragraphs_lists_and_tables() {
    let markdown = "# Quarterly report\n\nRevenue grew **twelve** percent.\n\n\
- first point\n- second point\n\n| Name | Value |\n|---|---:|\n| alpha | 1 |\n\n\
```rust\nfn main() {}\n```\n";
    let written = write_pdf(markdown, &job(&[])).unwrap();
    assert_eq!(written.pages, 1);
    let text = squeezed(&texts(&written.bytes).join(" "));
    for expected in [
        "Quarterly report",
        "Revenue grew twelve percent.",
        "first point",
        "second point",
        "Name",
        "alpha",
    ] {
        assert!(text.contains(expected), "{expected:?} not in {text:?}");
    }
    // Highlighted code comes out a token at a time, so its spacing differs.
    assert!(text.replace(' ', "").contains("fnmain(){}"), "{text:?}");
}

/// The Go bridge printed every character outside Windows-1252 as `?`.
#[test]
fn latin_greek_and_cyrillic_text_round_trips_without_question_marks() {
    let lines = [
        "Latin: café, naïve, Œuvre, Ångström",
        "Greek: Καλημέρα κόσμε, αβγδε",
        "Cyrillic: Привет, мир! Съешь же ещё",
    ];
    let written = write_pdf(&lines.join("\n\n"), &job(&[])).unwrap();
    let text = squeezed(&texts(&written.bytes).join(" "));
    for line in lines {
        assert!(text.contains(line), "{line:?} not in {text:?}");
    }
    assert!(!text.contains('?'), "{text:?}");
}

#[test]
fn the_title_and_author_given_are_the_documents_metadata() {
    let write = Write {
        title: Some("Το σχέδιο"),
        author: Some("Ada Lovelace"),
        ..job(&[])
    };
    let written = write_pdf("Body.", &write).unwrap();
    let reading = read_pdf(
        &written.bytes,
        Ask {
            offset: 0,
            length: 1,
            include_metadata: true,
        },
    )
    .unwrap();
    assert_eq!(reading.title.as_deref(), Some("Το σχέδιο"));
    assert_eq!(reading.author.as_deref(), Some("Ada Lovelace"));
    assert!(!reading.encrypted);
}

/// Text that is Typst markup, math or an attempt to read a file is set as written, and the
/// compiler is never asked for a file.
#[test]
fn typst_syntax_in_markdown_renders_literally_and_reads_nothing() {
    let markdown = "#import \"@preview/cetz:0.3.0\": *\n\n#read(\"/etc/passwd\") and #image(\"x.png\")\n\n\
Price: $5 * 2$ = *ten*, `#let x = 1`, \\#raw, #set page(width: 1pt)\n";
    let (source, inputs) = source(markdown, &job(&[])).unwrap();
    for user_text in [
        "@preview",
        "/etc/passwd",
        "x.png",
        "#let x",
        "width: 1pt",
        "$5",
    ] {
        assert!(
            !source.contains(user_text),
            "the markup spliced {user_text:?}:\n{source}"
        );
    }
    let world = JobWorld::new(
        source,
        inputs,
        &faces()
            .iter()
            .map(|(_, bytes)| bytes.clone())
            .collect::<Vec<_>>(),
        TODAY,
    );
    let document = crate::pdf::write::compile(&world).unwrap();
    assert_eq!(world.files_asked(), 0, "the compiler asked for a file");
    let bytes = typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default()).unwrap();
    let text = squeezed(&texts(&bytes).join(" "));
    for literal in [
        "#import \"@preview/cetz:0.3.0\": *",
        "#read(\"/etc/passwd\") and #image(\"x.png\")",
        "Price: $5 * 2$ = ten",
        "#let x = 1",
        "#raw, #set page(width: 1pt)",
    ] {
        assert!(text.contains(literal), "{literal:?} not in {text:?}");
    }
}

/// A one-pixel PNG, made by hand: signature, IHDR, IDAT (zlib of one filter byte and an RGB
/// pixel) and IEND, each with its CRC.
fn png() -> Vec<u8> {
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend(data);
        let mut crc = 0xFFFF_FFFFu32;
        for byte in &body {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        out.extend(&body);
        out.extend((!crc).to_be_bytes());
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut out, b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0]);
    // zlib: stored block of 4 bytes (filter 0, red pixel), then its Adler-32.
    let raw = [0u8, 255, 0, 0];
    let (mut a, mut b) = (1u32, 0u32);
    for byte in raw {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    let mut zlib = vec![0x78, 0x01, 0x01, 4, 0, 0xFB, 0xFF];
    zlib.extend(raw);
    zlib.extend(((b << 16) | a).to_be_bytes());
    chunk(&mut out, b"IDAT", &zlib);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[test]
fn an_image_the_markdown_shows_is_set_from_the_bytes_the_job_carries() {
    let images = [("pics/dot.png".to_owned(), png())];
    let written = write_pdf(
        "Before\n\n![a red dot](pics/dot.png)\n\nAfter",
        &job(&images),
    )
    .unwrap();
    let text = squeezed(&texts(&written.bytes).join(" "));
    assert!(text.contains("Before") && text.contains("After"), "{text}");
    // The image is in the file: an XObject image stream.
    let document = lopdf::Document::load_mem(&written.bytes).unwrap();
    assert!(document.objects.values().any(|object| {
        object.as_stream().is_ok_and(|stream| {
            stream.dict.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Image")
        })
    }));
}

#[test]
fn markdown_one_past_each_bound_refuses_document_limit_naming_it() {
    let deep = "> ".repeat(MAX_MARKDOWN_DEPTH + 1) + "deep";
    assert_eq!(
        code(
            write_pdf(&deep, &job(&[])).unwrap_err(),
            "MAX_MARKDOWN_DEPTH"
        ),
        "document_limit"
    );
    let many: String = (0..=MAX_MARKDOWN_IMAGES)
        .map(|n| format!("![i](i{n}.png)\n\n"))
        .collect();
    assert_eq!(
        code(
            crate::markdown::images(&many).unwrap_err(),
            "MAX_MARKDOWN_IMAGES"
        ),
        "document_limit"
    );
}

#[test]
fn a_damaged_image_refuses_document_damaged_and_never_panics() {
    let mut cut = png();
    cut.truncate(cut.len() - 20);
    for bytes in [cut, b"not an image at all".to_vec(), Vec::new()] {
        let images = [("bad.png".to_owned(), bytes)];
        let refused = write_pdf("![bad](bad.png)", &job(&images)).unwrap_err();
        assert_eq!(code(refused, "bad.png"), "document_damaged");
    }
}
