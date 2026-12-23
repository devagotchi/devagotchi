# Document fixtures

Small sample files the format tests read, one folder per format: `pdf/`, `xlsx/`, `docx/`
(`.ai/machines/patterns/documents.md`, the folder picture). No file is committed yet: the PDF tests
(DOC2, DOC7), the Excel tests (DOC3) and the Word tests (DOC4) make every file they read in memory,
listed below (`.ai/machines/archive/documents-plan.md`).

Every fixture is listed below with where it came from and its license, in the same change
that adds it. A fixture is either made by this repository's own tests or tools (say which),
or taken from a source whose license allows it here (name the source and the license). Nothing
is downloaded at build or test time.

| File | Source | License |
|---|---|---|
| (in memory) PDFs from markdown | `pdf()` and `write_pdf` in `src/pdf/tests/`: this crate's writer (Typst), with the committed font pack | made by the tests; the fonts' licenses are in `fonts/LICENSES/` |
| (in memory) hand-made PDFs | `by_hand()` in `src/pdf/tests/mod.rs`: lopdf, one Helvetica (WinAnsi) page per string under a nested page tree whose resources and media box are inherited, a producer other than Typst | made by the tests |
| (in memory) an encrypted PDF | `an_encrypted_pdf_says_so_or_refuses_document_encrypted` in `src/pdf/tests/read.rs`: a hand-made PDF encrypted by lopdf (RC4 128-bit, user and owner passwords) | made by the test |
| (in memory) damaged PDFs | `src/pdf/tests/read.rs` and `edit.rs`: a hand-made PDF cut at several lengths, a `%PDF` header with no body, plain text | made by the tests |
| (in memory) workbooks from rows | `workbook()` in `src/xlsx/tests/mod.rs`: this crate's writer (rust_xlsxwriter) | made by the tests |
| (in memory) a workbook with a bold cell, a chart and a comment; dates, a formula with its result, a merged range, an array formula; 257 sheets | `decorated()` in `src/xlsx/tests/edit.rs` and the tests in `src/xlsx/tests/read.rs` and `edit.rs`: rust_xlsxwriter directly | made by the tests |
| (in memory) damaged workbooks | `src/xlsx/tests/read.rs` and `edit.rs`: a workbook cut at several lengths, plain text, a Compound File header, a sheet part replaced by broken, out-of-order or too-deep XML, a calculation chain added by hand | made by the tests |
| (in memory) Word documents from markdown | `written()` in `src/docx/tests/mod.rs`: this crate's writer | made by the tests |
| (in memory) a hand-made Word document: a heading, an empty paragraph, a field and a tracked deletion beside an insertion, a list item, a table, a header and a footer, whitespace between the blocks and a CRLF after the declaration | `hand_made()` in `src/docx/tests/mod.rs`: its parts written as text and zipped by the test | made by the tests |
| (in memory) damaged Word documents | `src/docx/tests/read.rs` and `edit.rs`: a document cut at several lengths, a body whose tags do not match, an undefined entity, a body nested past `MAX_XML_DEPTH`, a package with no main document, a Compound File header with and without `EncryptedPackage` | made by the tests |
| (in memory) PNG headers of a given size, and bytes that are no image | `png()` in `src/docx/tests/write.rs`: the signature and an IHDR, written byte by byte | made by the tests |
| (in memory) A4 pages for `read_file` (DOC7): a scan (a 120 by 160 grey image over the whole page, no text), a bar chart (axes, gridlines, eight bars, labels), a form (six labels beside boxes, one text field), and three pages with a running header and a page number | `made()` and its pages in `src/pdf/tests/shown.rs`: lopdf, Helvetica (WinAnsi), the image's pixels a gradient with noise from a fixed seed | made by the tests |
| (in memory) a one-pixel PNG, and the same cut short | `png()` in `src/pdf/tests/write.rs` (and `runtime/devagotchi/tests/documents_broker/main.rs`): written byte by byte (IHDR, a stored zlib IDAT, IEND) | made by the tests |

The package tests (`src/package/tests.rs`) build their zips in memory and need no fixture.
