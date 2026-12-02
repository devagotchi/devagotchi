//! The PDF verbs, each with the canonical three (`.ai/patterns/documents.md`): a round trip, a
//! bound one past its `MAX_*`, and damage that refuses `document_damaged` rather than
//! panicking. Every PDF here is made by the tests themselves, with this crate's writer (Typst)
//! or by hand with lopdf (`engine/documents/fixtures/README.md` lists them), and the fonts are
//! the committed pack.

mod edit;
mod read;
mod shown;
mod write;

use std::path::PathBuf;
use std::sync::OnceLock;

use devagotchi_contracts::{BridgeError, MAX_PDF_READ_PAGES};
use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, Stream, dictionary};

use super::read::{Ask, read as read_pdf};
use super::world::Day;
use super::write::{ROLES, Write, write as write_pdf};
use crate::fonts::{self, Face};

pub(super) const TODAY: Day = Day {
    year: 2026,
    month: 12,
    day: 1,
};

/// The committed pack's faces for a PDF, read once.
pub(super) fn faces() -> &'static [(Face, Vec<u8>)] {
    static FACES: OnceLock<Vec<(Face, Vec<u8>)>> = OnceLock::new();
    FACES.get_or_init(|| {
        let pack = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fonts");
        fonts::read_faces(&fonts::find(&[pack]).unwrap(), &ROLES).unwrap()
    })
}

/// A write with the pack's faces and `images`.
pub(super) fn job<'a>(images: &'a [(String, Vec<u8>)]) -> Write<'a> {
    Write {
        title: None,
        author: None,
        images,
        faces: faces(),
        today: TODAY,
    }
}

/// `markdown` as a PDF, made by this crate's writer.
pub(super) fn pdf(markdown: &str) -> Vec<u8> {
    write_pdf(markdown, &job(&[])).unwrap().bytes
}

/// Every page's text, in order.
pub(super) fn texts(bytes: &[u8]) -> Vec<String> {
    let mut texts = Vec::new();
    let mut offset = 0;
    loop {
        let reading = read_pdf(
            bytes,
            Ask {
                offset,
                length: MAX_PDF_READ_PAGES,
                include_metadata: false,
            },
        )
        .unwrap();
        texts.extend(reading.pages.into_iter().map(|page| page.text));
        match reading.next_offset {
            Some(next) => offset = next,
            None => return texts,
        }
    }
}

/// `text` with its whitespace made single spaces, for comparing extracted text.
pub(super) fn squeezed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A PDF of one page per entry of `pages`, each showing its text in Helvetica, made by hand
/// with lopdf: a producer other than Typst, with a simple font and a nested page tree.
pub(super) fn by_hand(pages: &[&str]) -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let font = document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let resources = document.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font },
    });
    let root_pages = document.new_object_id();
    // A middle node holds the pages, and the resources and media box are inherited from it, so
    // an edit has something to carry down.
    let middle = document.new_object_id();
    let mut kids = Vec::new();
    for text in pages {
        let content = Content {
            operations: vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 24.into()]),
                Operation::new("Td", vec![72.into(), 700.into()]),
                Operation::new("Tj", vec![Object::string_literal(*text)]),
                Operation::new("ET", vec![]),
            ],
        };
        let stream = document.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page = document.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => middle,
            "Contents" => stream,
        });
        kids.push(Object::Reference(page));
    }
    let count = kids.len() as i64;
    document.objects.insert(
        middle,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Parent" => root_pages,
            "Kids" => kids,
            "Count" => count,
            "Resources" => resources,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        }),
    );
    document.objects.insert(
        root_pages,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![middle.into()],
            "Count" => count,
        }),
    );
    let catalog = document.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => root_pages,
    });
    document.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    bytes
}

/// The refusal's code, after checking its message names `names`.
pub(super) fn code(refused: BridgeError, names: &str) -> String {
    assert!(
        refused.message.contains(names),
        "{} does not name {names}",
        refused.message
    );
    refused.code
}
