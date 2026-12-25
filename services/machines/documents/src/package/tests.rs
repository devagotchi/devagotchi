use std::io::{Cursor, Read, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::*;

/// A package of `parts`, each deflated unless its name ends in `.png` (stored, as Office
/// stores images).
fn package(parts: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in parts {
        let method = if name.ends_with(".png") {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        out.start_file(
            *name,
            SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        out.write_all(bytes).unwrap();
    }
    out.finish().unwrap().into_inner()
}

const DOCUMENT: &[(&str, &[u8])] = &[
    ("[Content_Types].xml", b"<Types/>"),
    ("word/document.xml", b"<w:document>old</w:document>"),
    ("word/media/image1.png", b"\x89PNG not really an image"),
    ("docProps/core.xml", b"<cp:coreProperties/>"),
];

/// Each part as the archive holds it: name, method, checksum, and its compressed bytes.
fn raw_parts(bytes: &[u8]) -> Vec<(String, CompressionMethod, u32, Vec<u8>)> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..archive.len())
        .map(|index| {
            let mut file = archive.by_index_raw(index).unwrap();
            let mut raw = Vec::new();
            file.read_to_end(&mut raw).unwrap();
            let name = file.name().unwrap().into_owned();
            (name, file.compression(), file.crc32(), raw)
        })
        .collect()
}

fn small(limits: impl FnOnce(&mut Limits)) -> Limits {
    let mut chosen = Limits::default();
    limits(&mut chosen);
    chosen
}

#[test]
fn a_part_reads_back_and_an_absent_part_is_none() {
    let bytes = package(DOCUMENT);
    let mut opened = Package::open(&bytes).unwrap();
    assert_eq!(opened.names().unwrap().len(), 4);
    assert_eq!(
        opened.read_part("word/document.xml").unwrap().unwrap(),
        b"<w:document>old</w:document>"
    );
    assert_eq!(opened.read_part("word/missing.xml").unwrap(), None);
}

#[test]
fn a_replace_leaves_every_other_part_byte_for_byte_and_in_order() {
    let bytes = package(DOCUMENT);
    let before = raw_parts(&bytes);
    let made = Package::open(&bytes)
        .unwrap()
        .rewrite(&[Change::Put {
            name: "word/document.xml",
            bytes: b"<w:document>new</w:document>",
        }])
        .unwrap();
    let after = raw_parts(&made);
    assert_eq!(after.len(), before.len());
    for (old, new) in before.iter().zip(&after) {
        assert_eq!(old.0, new.0, "the order is kept");
        if old.0 != "word/document.xml" {
            assert_eq!(old, new, "{} is copied raw", old.0);
        }
    }
    let mut reopened = Package::open(&made).unwrap();
    assert_eq!(
        reopened.read_part("word/document.xml").unwrap().unwrap(),
        b"<w:document>new</w:document>"
    );
}

#[test]
fn a_rewrite_adds_a_new_part_at_the_end_and_removes_one_named() {
    let bytes = package(DOCUMENT);
    let made = Package::open(&bytes)
        .unwrap()
        .rewrite(&[
            Change::Remove {
                name: "docProps/core.xml",
            },
            Change::Put {
                name: "customXml/item1.xml",
                bytes: b"<item/>",
            },
        ])
        .unwrap();
    let names = Package::open(&made).unwrap().names().unwrap();
    assert_eq!(
        names,
        [
            "[Content_Types].xml",
            "word/document.xml",
            "word/media/image1.png",
            "customXml/item1.xml"
        ]
    );
}

#[test]
fn a_part_changed_twice_is_refused() {
    let bytes = package(DOCUMENT);
    let refused = Package::open(&bytes)
        .unwrap()
        .rewrite(&[
            Change::Remove {
                name: "docProps/core.xml",
            },
            Change::Put {
                name: "docProps/core.xml",
                bytes: b"<x/>",
            },
        ])
        .unwrap_err();
    assert_eq!(refused.code, "invalid_request");
}

/// A zip bomb: a part that declares 1000 bytes and inflates to 2 MiB, past a 1 MiB part cap.
/// It is refused after at most one byte past what it declared, never buffered whole.
#[test]
fn a_part_that_inflates_past_its_declared_size_is_refused_as_damaged() {
    let mut bytes = package(&[("xl/worksheets/sheet1.xml", &vec![b'a'; 2 << 20])]);
    let declared = 1000u32.to_le_bytes();
    // The local header's uncompressed size (offset 22) and the central directory's (24).
    bytes[22..26].copy_from_slice(&declared);
    let central = bytes
        .windows(4)
        .position(|window| window == [b'P', b'K', 1, 2])
        .unwrap();
    bytes[central + 24..central + 28].copy_from_slice(&declared);
    let limits = small(|l| l.part_bytes = 1 << 20);
    let mut opened = Package::open_with(&bytes, limits).unwrap();
    let refused = opened.read_part("xl/worksheets/sheet1.xml").unwrap_err();
    assert_eq!(refused.code, "document_damaged", "{}", refused.message);
    assert!(refused.message.contains("1000"), "{}", refused.message);
}

#[test]
fn a_part_declared_past_the_part_bound_is_refused_naming_it() {
    let bytes = package(&[("xl/worksheets/sheet1.xml", &vec![b'a'; 4096])]);
    let mut opened = Package::open_with(&bytes, small(|l| l.part_bytes = 1024)).unwrap();
    let refused = opened.read_part("xl/worksheets/sheet1.xml").unwrap_err();
    assert_eq!(refused.code, "document_limit");
    assert!(
        refused.message.contains("MAX_PACKAGE_PART_BYTES"),
        "{}",
        refused.message
    );
}

#[test]
fn parts_that_add_up_past_the_total_bound_are_refused_naming_it() {
    let bytes = package(&[("a.xml", &[b'a'; 600]), ("b.xml", &[b'b'; 600])]);
    // Declared at open.
    let refused = Package::open_with(&bytes, small(|l| l.total_bytes = 1000))
        .err()
        .unwrap();
    assert_eq!(refused.code, "document_limit");
    assert!(
        refused.message.contains("MAX_PACKAGE_TOTAL_BYTES"),
        "{}",
        refused.message
    );
}

#[test]
fn too_many_entries_are_refused_before_the_directory_is_parsed() {
    let parts: Vec<(String, Vec<u8>)> = (0..6)
        .map(|i| (format!("part{i}.xml"), b"<x/>".to_vec()))
        .collect();
    let parts: Vec<(&str, &[u8])> = parts
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let bytes = package(&parts);
    let refused = Package::open_with(&bytes, small(|l| l.entries = 5))
        .err()
        .unwrap();
    assert_eq!(refused.code, "document_limit");
    assert!(
        refused.message.contains("MAX_PACKAGE_ENTRIES"),
        "{}",
        refused.message
    );
    assert!(Package::open_with(&bytes, small(|l| l.entries = 6)).is_ok());
}

#[test]
fn a_truncated_package_is_refused_as_damaged_at_every_cut() {
    let bytes = package(DOCUMENT);
    for cut in [bytes.len() - 1, bytes.len() - 22, bytes.len() / 2, 10, 0] {
        let refused = Package::open(&bytes[..cut]).err().unwrap();
        assert_eq!(
            refused.code, "document_damaged",
            "cut at {cut}: {}",
            refused.message
        );
    }
}

#[test]
fn a_package_past_the_document_bound_is_refused_as_too_large() {
    let bytes = package(DOCUMENT);
    let bound = bytes.len() as u64 - 1;
    let refused = Package::open_with(&bytes, small(|l| l.document_bytes = bound))
        .err()
        .unwrap();
    assert_eq!(refused.code, "document_too_large");
    assert!(
        refused.message.contains("MAX_DOCUMENT_BYTES"),
        "{}",
        refused.message
    );
}

#[test]
fn a_part_whose_local_header_disagrees_with_the_directory_is_refused() {
    let mut bytes = package(DOCUMENT);
    // The first local header's name, changed so it no longer matches its directory entry.
    bytes[30] = b'X';
    let refused = Package::open(&bytes).err().unwrap();
    assert_eq!(refused.code, "document_damaged", "{}", refused.message);
}
