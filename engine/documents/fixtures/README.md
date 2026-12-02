# Document fixtures

Small sample files the format tests read, one folder per format: `pdf/`, `xlsx/`, `docx/`
(`.ai/patterns/documents.md`, the folder picture). No file is committed yet: the PDF tests
(DOC2) and the Excel tests (DOC3) make every file they read in memory, listed below; Word
arrives with DOC4 (`.ai/dev/plans/documents.md`).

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
| (in memory) a one-pixel PNG, and the same cut short | `png()` in `src/pdf/tests/write.rs` (and `runtime/devagotchi/tests/documents_broker.rs`): written byte by byte (IHDR, a stored zlib IDAT, IEND) | made by the tests |

The package tests (`src/package/tests.rs`) build their zips in memory and need no fixture.
