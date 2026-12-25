---
status: implemented
category: machines
type: plan
updated: 2026-12-25
---

# Documents on a machine: PDF, Excel and Word (P10 and the documents part of D3)

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-11-30: F5, Desktop Commander parity, as the first solo
  release; documents are the largest gap left ([parity](../research/2026-12-05-desktop-commander-gaps.md)).
  Then: "have online research ... so it will be truly aligned with existing code".
- PR: not_created
- Objective: an AI reads, writes and edits PDF, Excel and Word files on a connected machine,
  locally and through a hub (account hubs included), through the broker and its grants, with
  nothing downloaded at run time.
- Non-goals: OCR; outside converters (LibreOffice, pandoc, Chrome); legacy `.doc`; macros;
  formula evaluation; PDF form filling; reading PDFs from URLs (`read_url` then `read_pdf`).
- Architecture: [the documents pattern](../patterns/documents.md) (D1 to D10). Evidence,
  versions and sources: [documents-research.md](../research/2026-11-30-documents-research.md). The PDF detail of
  [write-pdf.md](write-pdf.md) holds where this plan does not correct it (its header lists what).

## Decisions

1. **Nine tools, verb first** (pattern D1): `read_`, `write_`, `edit_` for `pdf`, `xlsx`,
   `docx`, each with one closed schema. `read_file` also reads documents, as Desktop
   Commander's does, with token-optimized representations (DOC7; operator, 2026-12-01).
2. **One crate, `engine/documents`** (`devagotchi-documents`), bytes in and bytes out (D2).
3. **Every job in the render child, outside the mutation gate, holding for its deadline** (D3).
4. **Libraries** (pinned exactly; features as listed; each passes `cargo deny` before it lands):

   | Job | Crate | Features |
   |---|---|---|
   | PDF from markdown | `typst =0.15.1`, `typst-pdf =0.15.1` (own `World`; no `typst-kit`) | default |
   | Markdown events | `pulldown-cmark =0.13.6` | `default-features = false` |
   | PDF pages, text, outline, metadata | `lopdf =0.47.0` | `default-features = false` |
   | PDF page to PNG | `hayro =0.9.0` | default (embedded CMaps and standard fonts) |
   | Excel read | `calamine =0.39.0` | `default-features = false, features = ["chrono"]` |
   | Excel write | `rust_xlsxwriter =0.105.0` | `default-features = false` |
   | Excel edit, Word read and edit | `zip =9.9.0`, `quick-xml =0.42.0` | `zip`: `default-features = false, features = ["deflate"]` |
   | Word write | WordprocessingML parts written here with `quick-xml`'s escaping (DOC4's spike: not `ooxmlsdk =0.15.0`) | as above |

5. **Edits patch only the parts they change** and copy every other zip part byte for byte
   (`src/package/`): no library round-trips a whole workbook or document.
6. **Fonts committed, by role**, under `engine/documents/fonts/`, from their upstream releases
   with license files: Libertinus Serif (text), Libertinus Math (math), DejaVu Sans Mono (mono),
   Inter 4.1 (ui). The UI's woff2 files are Inter's own upstream web copies (`web/`), so no
   converter and no `devtool/font-pack`. Each font ships with its license file; the pack's
   only check is that it loads and covers every role (operator, 2026-12-01: the sha256 and
   license allow-list machinery was more than the pack needs). Nothing downloaded at build or
   run time; nothing from the operator's `Fonts.zip` (no licenses).
   **Embedded in the binary** (operator, 2026-12-01: "the correct work not the fastest"):
   every install path then has the fonts (our installers, a hand-unpacked archive, the image,
   self-update, a source build, later packages), with one source of truth instead of four
   copy steps. About 5.3 MiB of binary; loaded only in the render child. DOC1c replaces the
   delivery of increment 322.
7. **Account hubs admit documents** (D10) in DOC6, with the same machinery P13 needs for search
   sessions (built at DOC6: remote file access 2; DOC5's `not_granted` refusal is gone).

## Milestones

### DOC1: the crate, the bounded child, the font pack

- `Cargo.toml`: `engine/documents` in `members` and `default-members`; a path entry in
  `[workspace.dependencies]`.
- `engine/documents/`: `Cargo.toml`, `src/lib.rs`, the empty format folders with their front
  doors, `src/package/` (bounded zip open: entry count, declared and actual sizes via `take`,
  overlapping entries; part read; part replace; copy the rest), `src/fonts/` (`fonts.json`
  reader, discovery order of write-pdf §10 with `documents.fonts_dirs`), `src/render/`
  (`cli`, job and answer frames), `fixtures/README.md`.
- `engine/documents/fonts/`: `fonts.json` (file, family, style, role), `text/`, `math/`,
  `mono/`, `ui/`, `web/` (Inter's upstream woff2), `LICENSES/`, `README.md`.
- `engine/machine-engine/src/execution/platform/{linux,windows}.rs`: the bounded child.
  `RLIMIT_AS` and `RLIMIT_CPU` in `pre_exec` with its own process group; Windows
  `JOB_OBJECT_LIMIT_PROCESS_MEMORY` with `KILL_ON_JOB_CLOSE`; a wall-clock kill. Real-OS tests.
- `engine/machine-engine/src/broker.rs` `BrokerConfig`: `#[serde(default)] documents:
  DocumentSettings` (`enabled`, `deadline_ms`, `memory_mib`, `fonts_dirs`, `system_fonts`),
  `deny_unknown_fields`, defaults from `settings::default_*`. The operator's, not changed live.
- `engine/machine-engine/src/files/write/mod.rs`: a `pub(crate)` put-bytes commit factored out
  of `replace()`, without the 32 KiB inline cap, still checking `expected_sha256`.
- `runtime/devagotchi/src/main.rs`: `Some("render")`, kept out of `USAGE`, with a test.
- Delivery of the pack (replaced by DOC1c, the pack embedded; kept as the record of what
  increment 322 built): dist's `include` (`runtime/devagotchi/Cargo.toml`
  `[package.metadata.dist]`, where the repo keeps its dist package settings), which puts it at
  the archive's top as `fonts/` beside the binary (an include keeps its directory's name, so
  `share/devagotchi/fonts` cannot be made by `include` alone); `deploy/linux/install-devagotchi.sh`
  and `deploy/windows/install-devagotchi.ps1` copy it to `share/devagotchi/fonts/` in the version
  directory; `deploy/compose/Dockerfile` copies it to `/usr/share/devagotchi/fonts`, the
  `fonts::BUILT_IN` const, as `downloads` and `ui` do. The search order also finds `fonts`
  beside the binary, for an archive unpacked by hand.
- Acceptance: a render past its deadline refuses `render_timeout` and past its memory cap
  `render_failed`, and the broker answers the next call (Linux and Windows CI); the committed
  pack loads and covers every role; the release archive lists `fonts/fonts.json` and both
  installers put it at `share/devagotchi/fonts/fonts.json`; `cargo deny check` passes.
- State: the code half merged as #321; the font half (increment 322, branch
  `increment-322/font-pack`) is built.
  - Done: the crate (`engine/documents`, front doors for `pdf`, `xlsx`, `docx`, `markdown`);
    the bounds and shared refusal codes in `platform/contracts/src/documents/`; `package/`
    (bounded open with the entry count read from the end record before the directory is
    parsed, part read through `take`, rewrite that copies every other part raw; tests for a
    zip bomb, too many entries, truncation, header disagreement and a byte-for-byte replace);
    `fonts/` (`fonts.json` model, `load`, the search order, faces by role); `render/` (`cli`,
    the frames, a `probe` job); the bounded child in
    `engine/machine-engine/src/execution/platform/bounded/` (its own folder: `linux.rs` and
    `windows.rs` are at their size-cap baselines), with real-OS tests that re-run the test
    binary as the child; `BrokerConfig.documents` (now in `broker/config.rs`, split out of
    `broker.rs` by subject); `Scope::put`, the one whole-file commit `write_file` now uses;
    `devagotchi render`; the D2 source scan (`runtime/devagotchi/tests/documents_boundary.rs`).
  - Done in increment 322: the pack (`engine/documents/fonts/`: eleven faces, Inter's woff2,
    three license files, `fonts.json`, `README.md`; `-text` in `.gitattributes` so every
    checkout has upstream's bytes); `fonts::load` cut to the minimum (every listed file there,
    every role covered; the sha256 and license checks and their tests removed); the test over
    the committed pack; the delivery (dist `include`, both installers with their CI checks
    and `tests/machine_update_probe.py`'s archives, the Dockerfile and `fonts::BUILT_IN`).
  - Only a release proves: that dist's archives hold `fonts/fonts.json` (no local dist; CI's
    release build runs on tags), and the installers' CI checks run only in CI.
  - Not covered: the README's install line (dist's own installers) installs the binary alone,
    so a machine installed that way has no pack. Resolved by DOC1c (embedded) and
    free-edition D8 (one install line, ours).
  - Moves to DOC2: the broker's `render_timeout` and `render_failed` refusals and "the broker
    answers the next call" (`broker/tests/documents.rs`); DOC1 proves the child under the
    bounded primitive (a child past its deadline is a timeout, one past its memory cap
    fails, the next child answers).

### DOC1c: the fonts embedded

- `engine/documents/src/fonts/`: the pack's files and `fonts.json` embedded with
  `include_bytes!`/`include_str!`; `fonts::load` returns the embedded faces plus any in
  `documents.fonts_dirs`; `BUILT_IN`, the search order and `locate` removed.
- Removed: dist `include` (`runtime/devagotchi/Cargo.toml`), `install_fonts` and
  `Install-FontPack` with their CI checks, the Dockerfile's font copy, the archives in
  `tests/machine_update_probe.py`. The UI's woff2 files are built into the UI bundle from
  `engine/documents/fonts/web/` when the UI uses them.
- Acceptance: a binary copied alone to an empty directory renders a PDF with every role's
  font (DOC2's tests); the release binary's size before and after is recorded here.
- State: built on `increment-333/fonts-embedded-one-install` (local commit, not pushed), with
  free-edition D8.
  - Done: `src/fonts/mod.rs` embeds `fonts.json` (`include_str!`), the eleven faces it lists
    (`include_bytes!`, `EMBEDDED_FILES`) and the three license texts (`LICENSES`, so the
    binary that carries the fonts carries their licenses); `fonts::embedded()` is the built-in
    pack, `fonts::load(added)` the built-in faces then each `documents.fonts_dirs` pack's
    (an added pack need not cover every role; a directory that is not a pack is refused
    `fonts_missing`, a broken one `fonts_damaged`), and `read_faces` serves bytes, never
    paths. The render frame's `Setup.fonts` became `Setup.fonts_dirs`, the operator's added
    directories only; the broker no longer passes its own program's directory. Removed:
    `BUILT_IN`, `search_order`, `locate`, `find`, `Pack::dir`/`path`, `WEB_DIR` (nothing in
    the binary serves the woff2 copies, so `web/` is not embedded); dist's `include`;
    `install_fonts` and `Install-FontPack` and their checks in both `ci-install-check`
    scripts; the Dockerfile's copy; the archives' `fonts/` in `tests/machine_update_probe.py`;
    `tests/e2e.py`'s `documents.fonts_dirs`, and `tests/pdf_broker`'s. The `fonts_missing`
    and `fonts_damaged` refusals now name the operator's added directories (contracts'
    `next`).
  - Acceptance test: `runtime/devagotchi/tests/render_child.rs`
    `the_binary_alone_in_an_empty_directory_renders_a_pdf_in_the_built_in_fonts` copies the
    built `devagotchi` alone into an empty temporary directory, checks the copy holds bytes
    of a face of every role (text, math, mono, ui), runs `render` there with no font
    directory, and reads the PDF's font dictionaries (lopdf, dev-only, the crate's own pin):
    Libertinus Serif regular, italic and bold, and DejaVu Sans Mono. The PDF writer sets no
    math (markdown math stays text, `src/markdown/`) and the UI role is not a PDF's, so those two
    are proven built in by their bytes, not by a rendered page.
  - Binary size: see Verification receipts (DOC1c).

### DOC2: PDF (`read_pdf`, `write_pdf`, `edit_pdf`), local surface

- `platform/contracts/src/documents/{mod.rs, pdf.rs, tests.rs}`: bounds, `DocumentWritten`,
  the refusal table with `next`; `PdfReadInput {path, offset (page; negative = from the end),
  length?, include_metadata}`, `PdfContent {path, total_pages, from, to, pages: [{page, text}],
  title?, author?, encrypted, sha256}`; `PdfWriteInput {path, markdown? | source_path?,
  overwrite, expected_sha256?, deadline_ms}`; `PdfEditInput {path, output_path?, operations:
  [delete {pages} | insert {at, markdown? | source_path?} | rotate {pages, degrees} | merge
  {source_path}], expected_sha256?, deadline_ms}`, applied in order, each on the previous
  result; `page_image {page, into}` as a read option writing a PNG for `read_image`.
- Every table the variants join: `RequestBody`, `held_for()`, `ResponseBody`, `kind()`,
  `REQUEST_METHODS`, `target()`/`caller()`/`caller_slot()`, `describe.rs` and `BROKER_TOOLS`,
  `export-contracts.rs`, then `node scripts/generate-contracts.cjs` and `--check`.
- `engine/documents/src/{markdown, pdf}/`: pulldown-cmark events to a block model, the block
  model to typst markup with every text run passed through `sys.inputs`, never spliced; the
  `World` serving only the job's named bytes and the pack's fonts; lopdf for pages, text and
  metadata; hayro for the page image.
- `engine/machine-engine/src/broker/documents/{mod.rs, pdf.rs}` and its rows in `Broker::handle`,
  `mutation()`, `answer()`.
- `interfaces/mcp/src/adapter/documents_tools.rs`, registered in `adapter.rs`; `read_pdf` in
  `UNTRUSTED` (`pattern.rs`). `read_file` is unchanged here (DOC7).
- Acceptance: the canonical three tests per verb; a Unicode round trip (Latin, Greek, Cyrillic)
  that the Go bridge printed as `?`; delete, insert, rotate and merge keep the expected page
  order; a measured compile time and peak memory for a 20-page document, written here.
- State: built on `increment-323/documents-pdf` (local commits, not pushed).
  - Done: the contracts (`documents/pdf.rs`: `PdfReadInput` with `page_image`, `PdfContent`,
    `PdfWriteInput`, `PdfEditInput` with `PdfOperation`, `DocumentWritten`; in `mod.rs` the
    PDF and markdown bounds, `render_deadline_ms`, `DocumentRefusal::of` with `next` for every
    shared code); the three variants in
    every table, regenerated (`generate-contracts --check` passes). `engine/documents`:
    `markdown/` (pulldown-cmark to the block model), `pdf/{read,write,edit,world}.rs` with
    `pdf/tests/{read,write,edit}.rs`, the render jobs in `render/pdf.rs`. The broker:
    `broker/documents/{mod.rs, pdf.rs}` (paths and images resolved and read through the grant
    first; `Scope::check_target` before the render; `run_bounded` with the program injectable
    through `Broker::render_with`; the gate only for `Scope::put`) and `files/whole.rs`.
    The local tools in `adapter/documents_tools.rs`;
    `read_pdf` in `UNTRUSTED`. Tests: `broker/tests/documents.rs` (deadline, memory cap, the
    next call, a `write_file` during a render, the grant before any job, switched off), the
    real child end to end in `runtime/devagotchi/tests/documents_broker/main.rs`, and
    `tests/adapter_documents_probe.py` in the e2e's account broker.
  - Where this differs from the list above, and why: every input carries `deadline_ms`
    (the read too: it runs in the child, and `held_for` must cover it); `PdfWriteInput` takes
    `title` and `author` and `PdfEditInput` `overwrite` (D6: an existing `output_path` is
    refused without it); `PdfPage` says `truncated` and `unreadable`; an edit in place is
    always guarded by the checksum of what was read, `expected_sha256` or not; the child
    runs with two rayon workers and two malloc arenas (Verification receipts); `read_file`
    on a `.pdf` is not refused (operator, 2026-12-01, decision 1), so there is no
    `use_document_tool` code. The pack is found with `fonts::find`, which is DOC1's
    `fonts::locate` and `fonts::load` unchanged, over DOC1's `fonts::search_order`; the pack
    is to be embedded in the binary in a change of its own, so nothing new is built on the
    install paths. (DOC1c did: `fonts::load` is now the embedded pack plus
    `documents.fonts_dirs`.)
  - Not done here: the `DEVAGOTCHI_FONTS_DIR` read (dropped at DOC1c: the pack is built
    in, and `documents.fonts_dirs` adds to it);
    `documents.system_fonts` is not used (the pack alone sets text, so a script the pack
    lacks, CJK for one, has no glyphs); `get_file_info` adding pages (D1); markdown images
    named with backslashes (markdown reads `\` as an escape: write `/`). The hub tools and
    every hub list are DOC5; the hub's parity test names the three as `HUB_LATER`.
  - Measured on the maintainer's Windows 11 machine, release build, `devagotchi render` run
    by hand on one `pdf_write` job (21 A4 pages from 61 KiB of markdown: 23 sections of
    headings, paragraphs with Greek and Cyrillic, a list, a table and a highlighted code
    block), four runs: 133 to 227 ms from start to exit, the child's start included (627 ms
    for the first, cold run); peak working set 64 to 66 MiB, peak private memory 53 MiB. With
    the child's environment as the broker now sets it (two rayon workers, two malloc arenas):
    124 to 130 ms (566 ms cold), 65 to 66 MiB, 52 MiB: no slower. So
    the default deadline (60 s) and memory cap (1 GiB) hold such a document with room by two
    orders of magnitude; they stay as they are, sized for hostile and huge files, not for
    this one. The child per job is kept (D3): its start is a small part of those figures.
  - The release binary grew from 80,188,416 bytes (main at 8c79ef9) to 126,138,880 (+45.9 MB),
    far past write-pdf's estimate of about 10 MB: Typst's tree (syntax definitions for code
    highlighting, hayro's embedded fonts and CMaps, two hayro versions) is most of it. Not
    trimmed here; a decision for the operator (Risks, Size).

### DOC3: Excel (`read_xlsx`, `write_xlsx`, `edit_xlsx`)

- `platform/contracts/src/documents/xlsx.rs`: `XlsxReadInput {path, sheet?, range?
  ("Sheet!A1:C10"; the range's sheet wins), offset, length, values: cached | formulas | both,
  dates: serial | iso}`, `XlsxContent {path, sheet, sheets: [{name, rows, cols}], from_row,
  rows, truncated, merged: ["A1:B2"]}`; `XlsxWriteInput {path, sheets: [{name, rows}] (ordered),
  literal_strings, source_path?, overwrite}`; `XlsxEditInput {path, range ("Sheet!A1:C10" or
  "Sheet"), rows, expected_sha256?}`.
- `engine/documents/src/xlsx/`: calamine reads; rust_xlsxwriter writes; edits patch
  `xl/worksheets/sheetN.xml` and `xl/sharedStrings.xml` only, keep each cell's style, update
  `<dimension>`, drop `calcChain.xml` and its references, bound columns at XFD.
- Acceptance: the canonical tests; the Go bridge's five fixed bugs each have a test (range
  sheet, sheet order, whole-sheet range, dimension, column bound); an edit keeps a chart and a
  comment byte for byte (fixture from rust_xlsxwriter).
- State: built on `increment-330/documents-excel` (local commit, not pushed), on every surface
  the PDF tools have: `devagotchi mcp`, a hub, and a hub with its own accounts (DOC5 and DOC6's
  rows, done here for Excel).
  - Contracts (`documents/xlsx.rs`): `XlsxReadInput`, `XlsxContent` (with `XlsxSheet`,
    `XlsxFormula`), `XlsxWriteInput` (with `XlsxSheetRows`), `XlsxEditInput`; a cell is
    `XlsxCell` (untagged: number, boolean, text; null for none). The bounds in `mod.rs`:
    `MAX_XLSX_ROWS`, `MAX_XLSX_COLUMNS` (the grid, XFD), `MAX_XLSX_SHEETS` (256),
    `MAX_XLSX_READ_ROWS` (1000, default 100), `MAX_XLSX_TEXT_BYTES` (128 KiB),
    `MAX_XLSX_WRITE_CELLS` (1,000,000), `MAX_XLSX_CELL_CHARS` (32,767, Excel's own),
    `MAX_XLSX_SOURCE_BYTES` (16 MiB). The variants in every table (`RequestBody`, `held_for`,
    `ResponseBody::Xlsx`, `kind`, `REQUEST_METHODS`, `target`/`caller`/`caller_slot`,
    `describe.rs` and `BROKER_TOOLS`, the exporter), regenerated; `FileOperation` gains
    `XlsxRead`, `XlsxWrite`, `XlsxEdit` at remote file access 3 (`REMOTE_FILE_ACCESS_XLSX`,
    now `REMOTE_FILE_ACCESS_VERSION`; pattern D10), with `paths()`
    (`path`, a CSV `source_path`, `output_path`), `action()`, `require_guard()` (as the PDF
    writes), `version()` and `held_for()`. `DocumentWritten` gains `sheets` and `cells`.
  - `engine/documents/src/xlsx/`: `read.rs` (calamine's cell reader, streamed: no sheet is
    held whole; every part calamine reads whole is first read through `package`'s `take`),
    `write.rs` (rust_xlsxwriter; the creation date is the broker's `today`), `edit.rs` (the
    shared strings, the calculation chain and the package rewrite) with `sheet.rs` (the sheet
    part's layout by byte span, and the patch), `book.rs` (which part is which sheet, from the
    relationships), `reference.rs` (cells and ranges), `table.rs` (CSV out and in), `xml.rs`
    (quick-xml walked under `MAX_XML_DEPTH`); `render/xlsx.rs` (rows travel as a frame file,
    never in the job's header). The broker: `broker/documents/xlsx.rs`. The local tools in
    `adapter/documents_tools.rs` (`read_xlsx` in `UNTRUSTED`); the hub's in
    `machines/documents/xlsx/` (a sub-domain, `mcp.rs` beside it holding the PDF three);
    scopes (`read_xlsx` `FilesRead`, the other two `FilesWrite`), `identity/model.rs` rows,
    `mcp/callers/start.rs`, and every list (landing popups, `site.json`, the machines skill,
    `tests/hub_probe.py`, `tests/mcp_protocol.py`, `tests/adapter_documents_probe.py`, the
    parity doc, `mcp-tools.md`, the lexicon, `CHANGELOG.md`).
  - Where this differs from the list above, and why: every input carries `deadline_ms` (as at
    DOC2); `XlsxContent` adds `range` (the cells answered), `formulas` (with `values: both`),
    `next_offset` and `sha256`, and its `rows` is a CSV table (DOC7's compact table; a row's
    trailing empty cells left out); `XlsxWriteInput` adds `expected_sha256` (the account guard
    needs it, as `write_pdf`'s does) and its `source_path` is a CSV filling one sheet, which
    `sheets` may name; `XlsxEditInput` adds `literal_strings`, `output_path`, `overwrite` and
    `deadline_ms` (D1: in place or into `output_path`), and its range may also be one cell
    (`Sheet!B2`), from which the rows go; a range must name its sheet. An edit touches two
    parts besides the sheet and the shared strings, to drop the calculation chain's
    references: the workbook's relationships and `[Content_Types].xml`. A workbook with no
    shared strings part gets inline strings (`t="inlineStr"`) rather than a new part. An edit
    that would split a shared or array formula from its cells is refused `invalid_request`. A
    new cell takes its row's style (`customFormat`), else its column's.
  - Tests: `src/xlsx/tests/{read,write,edit}.rs` (the canonical three per verb; the Go
    bridge's five bugs: `the_sheet_named_in_a_range_wins_over_the_requests_sheet`,
    `sheets_are_written_in_the_order_given`, `a_sheets_name_alone_is_the_whole_sheet_not_a_cell`,
    `the_dimension_covers_the_cells_the_sheet_then_holds`,
    `a_range_past_column_xfd_refuses_document_limit_naming_the_bound` and
    `rows_past_column_xfd_or_past_their_range_are_refused`; a chart and a comment kept byte for
    byte, by CRC, size and method, with every other part:
    `an_edit_keeps_a_chart_a_comment_and_every_other_part_byte_for_byte`); the frames in
    `render/tests.rs`; the broker's refusals before a child starts
    (`broker/tests/documents.rs`); the real child end to end (`runtime/devagotchi/tests/documents_broker/main.rs`)
    and through an account's grant (`documents_account/main.rs`); the contracts' tables and the
    grant's paths and guards; the hub on Postgres (`agenticff/http/tests/access_documents_xlsx.rs`).
  - Not done here: formulas are stored, never computed (a non-goal): a formula `edit_xlsx`
    writes has no cached value until a spreadsheet program recalculates it, so read it with
    `values: formulas`; `get_file_info` adding sheets (D1); `read_file` on `.xlsx` (DOC7).
  - The link change, additive and gated (`link.md` rule 3), as DOC6's was: remote file access
    is now 3 (`REMOTE_FILE_ACCESS_XLSX`). A broker built after DOC6 and before this answers 2
    and could not parse an Excel invocation, so the hub (`access/broker/prepared.rs` `needs`)
    refuses every Excel tool `machine_update_required`, naming `machine_update`, after asking
    only its capabilities; version 1 still serves the plain file tools and 2 the PDF tools and
    search sessions. Tests: `a_broker_is_sent_only_what_its_file_access_version_reads`
    (`machines/access/broker/files/tests.rs`, no database) and
    `a_broker_that_speaks_version_2_is_never_sent_an_excel_job`
    (`agenticff/http/tests/access_documents_xlsx.rs`, Postgres, CI). A hub from before this
    change accepts version 3 file capabilities (it asks `>= 1`), so the order is the same as
    DOC6's: update hubs first. (Pattern D10 said the Excel verbs would join version 2; it now
    gives each format a version of its own.)

### DOC4: Word (`read_docx`, `write_docx`, `edit_docx`)

- `platform/contracts/src/documents/docx.rs`: `DocxReadInput {path, mode: outline | text |
  xml, part (document, header*, footer*), offset, length}`, `DocxContent {path, parts, outline?
  [{index, style, text, kind}], lines?, total_lines?, sha256}`; `DocxWriteInput {path, markdown? |
  source_path?, overwrite}`; `DocxEditInput {path, part?, old_xml, new_xml,
  expected_replacements (default 1), expected_sha256?}`.
- `engine/documents/src/docx/`: the outline with the true body index, field codes and tracked
  deletions left out; the byte-lossless pretty and compact XML view (from the Go bridge); exact
  replace, the XML checked well-formed before commit; writing from the shared block model with
  real numbering and embedded images. A spike decides `ooxmlsdk` against quick-xml parts
  (build time, binary size, output opened by Word and LibreOffice); the result is written here.
- Acceptance: the canonical tests; the Go bridge's docx tests ported; a malformed `new_xml`
  refuses `document_damaged` and leaves the file unchanged.
- The writer spike (2026-12-02, the maintainer's Windows 11 machine, release builds at `-j 2`,
  each from an empty target directory): a program that opens a `.docx` and saves it with
  `ooxmlsdk =0.15.0` (the README's round trip, nothing typed) took 7 min 49 s (470 s, 34
  crates) to build and is 31,379,968 bytes; the same round trip with `zip =9.9.0` and
  `quick-xml =0.42.0` alone took 15.7 s and is 806,400 bytes. So ooxmlsdk adds about 7.5
  minutes to a clean release build and about 30.6 MB to the binary before any typed
  WordprocessingML is used (a writer building typed elements would keep more of it), and it
  brings `quick-xml 0.41` beside the pinned 0.42 (two versions) and `zip` with its zlib-rs
  backend. **Decision: WordprocessingML parts written with quick-xml's escaping**
  (`docx/write/`): a new document is five fixed parts (content types, relationships, styles,
  numbering, settings, core properties) and one body, which a typed tree does not make
  safer, and the release binary already grew 45.9 MB at DOC2. ooxmlsdk's round-trip corpus
  is no gain here either: an edit never round-trips a document (decision 5). The binary
  without ooxmlsdk was not rebuilt to measure DOC4's own size (only the documents crate's own
  code was added). The output opens in Word (Verification receipts, DOC4); LibreOffice is
  not installed on this machine, so whether it opens there is not yet known.
- State: built on `increment-331/documents-word` (local commit, not pushed), on every surface
  the PDF and Excel tools have: `devagotchi mcp`, a hub, and a hub with its own accounts.
  - Contracts (`documents/docx.rs`): `DocxReadInput`, `DocxMode`, `DocxContent` with
    `DocxBlock` and `DocxBlockKind`, `DocxWriteInput`, `DocxEditInput`. The bounds in `mod.rs`:
    `MAX_DOCX_READ_ITEMS` (1000, default 200), `MAX_DOCX_TEXT_BYTES` (128 KiB),
    `MAX_DOCX_IMAGE_BYTES` (16 MiB). The variants in every table (`RequestBody`, `held_for`,
    `ResponseBody::Docx`, `kind`, `REQUEST_METHODS`, `target`/`caller`/`caller_slot`,
    `describe.rs` and `BROKER_TOOLS`, the exporter), regenerated; `FileOperation` gains
    `DocxRead`, `DocxWrite`, `DocxEdit` at remote file access 4 (`REMOTE_FILE_ACCESS_DOCX`, now
    `REMOTE_FILE_ACCESS_VERSION`), with `paths()` (`path`, a markdown `source_path`,
    `output_path`; the images a markdown shows are added by the broker, `named_images`),
    `action()`, `require_guard()` (as the PDF and Excel writes; the guards moved to
    `grants/files/guard.rs` to keep `mod.rs` under the size cap), `version()` and
    `held_for()`. `DocumentWritten` gains `part` and `replacements`.
  - `engine/documents/src/docx/`: `parts.rs` (the main document from the package's
    relationships, then its headers and footers: the one list both the reader and the edit
    use), `xml.rs` (tokens with byte spans, checked well-formed: end names, attributes,
    entities, one root, `MAX_XML_DEPTH`), `view.rs` (the Go bridge's XML view, an element a
    line, with where each byte came from), `blocks.rs` (the outline), `read.rs`, `edit.rs`,
    `write/` (`body.rs` from the block model, `package.rs` the fixed parts, `image.rs` PNG,
    JPEG and GIF sizes from their headers); `render/docx.rs` (an edit's XML travels as a
    frame file, never in the job's header). The block model gains `Block::PageBreak`
    (`<!-- pagebreak -->`, a page-break `<div>`, a paragraph `\pagebreak`), which the PDF
    writer places as `#pagebreak(weak: true)`. The broker: `broker/documents/docx.rs`. The
    local tools in `adapter/documents_tools.rs` (`read_docx` in `UNTRUSTED`); the hub's in
    `machines/documents/docx/`; scopes (`read_docx` `FilesRead`, the other two
    `FilesWrite`), `identity/model.rs` rows, `mcp/callers/start.rs`, `link/calls.rs`, and every
    list (landing popups, `site.json`, the machines skill, `tests/hub_probe.py`,
    `tests/mcp_protocol.py`, `tests/adapter_documents_probe.py`, the parity doc,
    `mcp-tools.md`, the lexicon, `CHANGELOG.md`).
  - Where this differs from the list above, and why: every input carries `deadline_ms` (as at
    DOC2 and DOC3); `DocxReadInput.offset` is signed (negative from the end) and counts the
    blocks the outline lists, not their index; `DocxContent` answers `part`, `mode`, `from`,
    `total`, `next_offset` and `truncated`, and its `lines` (text and xml modes) is one string
    of whole lines; an outline leaves out empty paragraphs while its `index` still counts
    them, and counts paragraphs, tables and content controls (not bookmarks or the section
    properties); `DocxWriteInput` adds `title`, `author` and `expected_sha256` (the account
    guard needs it, as `write_pdf`'s does); `DocxEditInput` adds `output_path`, `overwrite`
    and `deadline_ms` (D1: in place or into `output_path`). A miss is `edit_mismatch` (the
    code `edit_file` answers), naming the closest line of the view. The view drops only
    whitespace between tags; an edit copies every byte of the part outside what it matched,
    so nothing else moves, the declaration's CRLF included. `new_xml`'s line breaks, and the
    indentation after one before a tag, are dropped; text keeps its spaces. A part not in
    UTF-8 is `format_unsupported`; a legacy `.doc` too, and an encrypted document
    `document_encrypted`.
  - Tests: `src/docx/tests/{read,write,edit}.rs` (21: the canonical three per verb; the Go
    bridge's docx test ported, `the_go_bridges_create_outline_replace_test_passes`; its Word
    bugs: `a_negative_offset_counts_from_the_end_and_never_panics`,
    `an_edit_reaches_only_the_part_it_names`, `a_malformed_new_xml_refuses_document_damaged`,
    `the_outline_index_counts_empty_paragraphs`,
    `field_codes_and_tracked_deletions_are_not_text`; styles and every other part kept byte
    for byte by CRC, method and compressed bytes,
    `an_edit_keeps_untouched_styles_and_every_other_part_byte_for_byte`); the page break in
    `markdown/tests.rs`; the broker's refusals before a child starts
    (`broker/tests/documents_docx.rs`); the real child end to end, a malformed `new_xml`
    leaving the file's sha256 as it was (`runtime/devagotchi/tests/documents_broker/main.rs`), and
    through an account's grant, a markdown image the grant misses refused
    (`documents_account/word.rs`); the contracts' tables and the grant's paths and guards;
    the version gate (`a_broker_older_than_file_access_4_is_never_sent_a_word_job`,
    `machines/access/broker/files/tests.rs`, no database); the hub on Postgres
    (`agenticff/http/tests/access_documents_docx.rs`: the three through an account hub, and
    `a_broker_that_speaks_version_3_is_never_sent_a_word_job`; CI runs them).
  - Not done here: `get_file_info` adding parts (D1); `read_file` on `.docx` (DOC7); footnotes,
    endnotes and comments are not parts the tools show or change; `write_docx` sets text in
    Calibri and Consolas by name (Word's own fonts), not the pack's (D8 is the PDF writer's:
    a `.docx` names fonts, it does not embed them); an image in another format (SVG, WebP) is
    refused `format_unsupported`.
  - The link change, additive and gated (`link.md` rule 3), as DOC3's was: remote file access
    is now 4 (`REMOTE_FILE_ACCESS_DOCX`). A broker that answers 3 could not parse a Word
    invocation, so the hub refuses every Word tool `machine_update_required`, naming
    `machine_update`, after asking only its capabilities; 3 still serves the Excel tools, 2
    the PDF tools and search sessions, 1 the file tools. Hubs update first, as before.

### DOC5: the hub tools and every list that names a tool

- `engine/hub/src/machines/documents/{mod.rs, mcp.rs}` (flat `*OnMachine` inputs), merged in
  `machines/mod.rs`; `scope_for` (`FilesRead`/`FilesWrite`) and `identity/model.rs` `TOOLS`
  rows; `machines/link/calls.rs` `jobs_saw`.
- Lists: `site/web/landing/popups.rs`, `site.json` instructions, the machines skill,
  `tests/hub_probe.py`, `tests/mcp_protocol.py`, `.ai/machines/research/2026-12-05-desktop-commander-gaps.md`,
  `.ai/clients/patterns/mcp-tools.md` N2 exceptions, `CHANGELOG.md`, `.ai/lexicon.yaml`.
- Acceptance: the served-tool tests and probes list the nine; `generate-contracts --check`
  passes (run by hand; no workflow runs it).
- State: the PDF three built on `increment-327/documents-hub-tools` (local commit, not
  pushed); Excel and Word reach the hub with DOC3 and DOC4, in the same places.
  - Done: `machines/documents/{mod.rs, mcp.rs, tests.rs}` with `ReadPdfOnMachine`,
    `WritePdfOnMachine`, `EditPdfOnMachine` (the contracts' fields, flat, `machine` first) and
    `documents_router` merged in `machine_router`; a refusal is a `DocumentRefusal` with `next`
    from `DocumentRefusal::of`, and the hub adds one for `not_granted`. `HUB_LATER` in
    `machines/tests/parity.rs` is empty, so the three are held to the local tools' schemas,
    words and hints. `mcp/callers/start.rs`: on a hub with its own accounts the three refuse
    `not_granted` before anything reaches the machine, as search sessions do (pattern D10),
    until DOC6. Scopes: `scope_for` gives `read_pdf` `FilesRead` and `write_pdf`/`edit_pdf`
    `FilesWrite`; a new `also_needs` asks `FilesWrite` too of `read_pdf` with `page_image`
    (it writes a PNG), checked in `KeyLimits::check`; `identity/model.rs` `TOOLS` rows under
    the machines-files switch. `jobs_saw` already named `Pdf` and `DocumentWritten` (DOC2),
    and the hub has no other table over request or answer variants. Lists: the landing
    page's `TOOLS`, `site.json`'s instructions, the machines skill, `tests/hub_probe.py`
    (`broker_tools`, and a PDF probe on e2e's hub, which has no accounts: write, a refused
    second write, read with a page image, a guarded edit, a stale checksum, a non-PDF), the
    parity doc, the lexicon, `CHANGELOG.md`. `tests/mcp_protocol.py` probes the local adapter
    only and already named the three (DOC2); `mcp-tools.md` N2 already named them.
  - Not done here: the account-hub refusal's test (`documents/tests.rs`) and the hub probe
    need Postgres and the e2e harness: CI runs them.

### DOC6: documents on account hubs (and search sessions, P13)

- `platform/contracts/src/grants/files/`: document operations in `FileOperation` (or a sibling
  enum) with `paths()` declaring every path (`output_path`, `source_path`, merged and inserted
  PDFs, markdown images), `action()` and `require_guard()`; an additive link change gated by a
  new `REMOTE_FILE_ACCESS_VERSION` (`link.md`); receipts in `journal/files`; `idempotency_key`
  on the hub inputs.
- Acceptance: the nine tools work through an account hub on Postgres; a revoked grant refuses
  the next call; P13's search sessions are admitted the same way or the row says why not.
- State: the PDF three and P13's four built on `increment-328/account-hub-documents` (local
  commit, not pushed); Excel and Word join the same enum with DOC3 and DOC4.
  - Contracts (`grants/files/mod.rs`): `FileOperation` gains `PdfRead`, `PdfWrite`, `PdfEdit`,
    `SearchStart`, `SearchRead`, `SearchStop`, `SearchList`. `paths()` names `path`, a page
    image's `into`, `source_path`, `output_path` and every inserted or merged PDF; a session's
    later steps name none. `action()`: `read_pdf` with a page image writes. `require_guard()`:
    `write_pdf` replaces only with `expected_sha256`, `edit_pdf` in place only with it, into
    `output_path` never over a file. `version()` and `held_for()` per operation;
    `RemoteRequest::held_for()` is the one rule every hop (hub link call, link pool, IPC client)
    waits by. A search input's `caller` is cleared: the broker names it from the authority.
  - The link change, additive and gated (`link.md` rule 3): `REMOTE_FILE_ACCESS_VERSION` is 2
    (`REMOTE_FILE_ACCESS_JOBS`; 1 is `REMOTE_FILE_ACCESS_FIRST`). The hub accepts any version
    from 1 for the file tools and asks `FileInvocation::version()` of the rest
    (`access/broker/prepared.rs` `needs`): an older broker is refused
    `machine_update_required`, naming `machine_update`, before a `PrepareFiles` it could not
    parse is sent. A hub from before this change refuses a version 2 machine's file
    capabilities (it matched version 1 exactly): hubs update first, as `link.md` says.
  - The broker: `Scope::project` takes `named` paths, the ones a named file names in turn
    (`broker/remote/files/jobs.rs` `Broker::named`: a markdown's images through
    `broker/documents/named.rs` `named_images`, which reads a `write_pdf` source file; a
    session's root from the account's own `search_list`). With none named the identity is
    version 1's, so older receipts still match. `remote/files/mod.rs` shares admission
    (`admit`), the grant's check (`checker`) and the receipt (`journal`) between file
    operations and jobs. A job runs in a task of its own (a dropped wait never drops a
    pending mutation): admitted, then the documents path with a `Granted` (every path it
    resolves checked against the admitted call, the gate only to commit, the render ended by
    the authority), or the broker's searches with the caller set from the authority; a
    `search_list` shows only the sessions named at admission, and with none held the broker
    answers `search_none_held`, which the hub returns as the empty list. A `read_pdf` receipt
    keeps no page text (the journal holds no read contents).
  - The hub: `mcp/callers/start.rs` sends the seven to `files_granted`; the two `not_granted`
    arms and DOC5's `NOT_GRANTED_NEXT` are gone. The PDF tools take `idempotency_key`
    (`documents/mcp.rs`; the parity test drops it as it does for the file tools).
  - Tests: `paths()`, action, guard, version and `held_for` of every new operation
    (`grants/files/tests/mod.rs`); the broker's sessions through remote envelopes
    (`broker/tests/remote_files/sessions.rs`: the root named, another account refused, a grant
    narrowed or interrupted after the start refusing the next read); the real render child
    through remote envelopes (`runtime/devagotchi/tests/documents_account/main.rs`: every named
    path in the call, an image outside the grant refused before a render, a markdown file
    changed after admission refused, a receipt answering the retry); the hub on Postgres
    (`agenticff/http/tests/access_documents.rs`: the seven through an account hub, a path and
    a markdown image outside the grant, writes without their guard or key, a revoked grant
    refusing the next `search_read` and `read_pdf`, an older broker's coded refusal).
  - Not done here: a held search's background run keeps no grant authority, as locally (it
    shows nothing except through an admitted read); a job's deadline is at most the grant's
    authority (`authority_ttl_ms`, 10 s by default), with no refresh during a render.

### DOC7: `read_file` reads documents, optimized for tokens

- `read_file` on `.pdf`, `.xlsx`, `.docx` runs the format's reader in the render child and
  answers in the cheapest representation that keeps what the model needs, with
  `as: auto | text | images` and a page or range window:
  - PDF, `auto`: text for pages with a usable text layer; a page image for scanned pages,
    pages that are mostly charts or images, and pages whose extracted text is empty or
    garbled; header and footer lines repeated on every page dropped once noted.
  - Page images sized to a token budget (token-economy TOK5: ⌈w/28⌉ × ⌈h/28⌉, default 1,568).
  - Excel: rows as a compact table, not JSON arrays of strings; Word: the outline or text.
  - The answer names the representation chosen per page and its estimated tokens.
- Acceptance: for a fixture set (prose, a scanned page, a chart page, a form), `auto` picks the
  expected representation, and its tokens are at most the alternative's (TOK1's estimates).
- State: built on `increment-332/read-file-documents` (a local commit, not pushed; no PR).
  - Done: the contract (`documents/shown.rs`): `ReadAs` (`as: auto | text | images`),
    `DocumentFormat` (by extension), `DocumentShown` with a `ShownPart` per page (or one for a
    workbook's rows or a Word outline or text) naming what it is shown `as`, `why` an image, and
    its `tokens`, the answer's total, `notes`; `DocumentFacts` on `FileInfo.document`;
    `visual_tokens` (⌈w/28⌉ × ⌈h/28⌉), `text_tokens` (⌈chars/4⌉), `MAX_VISUAL_TOKENS` (1,568),
    `MAX_VISUAL_EDGE` (1,568 px), `MAX_SHOWN_BYTES` (192 KiB). `FileReadInput` gains `as` and
    `range`; `offset` and `line_count` are the page, row or block window. `RequestBody::held_for`
    and `FileOperation::held_for` hold a document read or info for the render deadline; remote
    file access 5 (`REMOTE_FILE_ACCESS_DOCUMENT_FILES`) for `read_file` and `get_file_info` on a
    document, admitted as the read of that one path. The engine: `pdf/glance.rs` (what a page
    draws: image cover by the CTM at each `Do` and inline image, vector segments, text runs,
    Widget annotations; the usable-text judgement), `pdf/draw.rs` (the widest drawing within
    the token budget, drawn by hayro, PNG or JPEG whichever is smaller, grey when colourless),
    `pdf/shown.rs` (the window, running header and footer lines dropped after the first page,
    the byte budget: a later page that does not fit is the next call, a first page's text is
    cut, a first page image is drawn smaller), `render/shown.rs` (`Job::PdfShow`, `Job::Facts`;
    the pages travel as a frame file, since text can pass the 64 KiB header), `read::pages`,
    `docx::read::counts`. The broker: `broker/documents/shown.rs` (a workbook through
    `Job::XlsxRead`, a Word document through `Job::DocxRead`, shaped into `DocumentShown`; the
    facts on `get_file_info`, a refusal kept in `unreadable`), routed from `on_files` and, on an
    account's grant, from `run_job`. Both surfaces: `interfaces/mcp/src/shown.rs` (a text file's
    answer unchanged; a document's is one JSON text with each image moved out into image
    content after it, labelled by page, and no structured content).
  - Usable text, one line: a page is its text unless it draws something and has no
    extractable text, more than 10% of its characters are replacement, control or private-use
    or fewer than 50% are letters or digits, images cover half the page or more, it has form
    fields, or it draws at least 24 vector segments and one for every 4 characters.
  - Measured on the fixtures (`pdf/tests/shown.rs`, `cargo test -p devagotchi-documents shown
    -- --nocapture`): prose (Typst, A4) 2,336 characters besides spaces, 98% letters or digits, no drawing:
    text, 720 tokens against 1,551 as an image; the scan: no text, images cover 100%: image,
    1,551; the chart: 34 characters, 39 segments: image, 1,551 (its 12 tokens of text are
    the labels alone); the form: 50 characters, 24 segments, one field: image, 1,551 (text
    15). An A4 page draws at 924 by at most 1,308 pixels, 33 × 47 = 1,551 visual tokens.
  - Where this differs from the list above, and why: the window is `offset` and `line_count`
    (`read_file` has no `length`); a workbook's sheet and cells are `range`, as `read_xlsx`'s;
    a scanned page whose text layer is an OCR layer still draws as an image (images cover it),
    keeping what the scan shows at the image's cost; a dense text page stays text even when its
    image would cost fewer tokens, since a drawn page of small type is read less reliably;
    `read_file` drops its output schema (a document's answer is text and images, and Claude
    Code passes only structured content when there is any); `read_multiple_files` refuses a
    document and points to `read_file`; `get_file_info` on a document holds for the render
    deadline. `as: images` on a workbook or Word document, `range` on anything but a workbook
    and `start_line` on a document are `invalid_request`.
  - Not done here: per-script token factors (TOK1 estimates ⌈chars/4⌉ alone); `fidelity: high`
    (4,784 tokens); `read_image` downscaling (TOK5's other half).

## Risks

- **Size:** the PDF engine adds about 10 MB to the download (write-pdf §4). Approved 2026-11-30.
  Measured at DOC2: +45.9 MB to the release binary (see DOC2's state), which the approval did
  not foresee.
- **Hostile files:** held by D3 (the child) and D4 (bounds before trust), each with a test.
  hayro and Typst both have known timeout and memory paths; the child is the answer, not trust.
- **Unverified:** Typst compile time and memory (measured at DOC2); lopdf's text quality on
  real-world PDFs (sources disagree; a fixture set at DOC2); ooxmlsdk build cost (measured at
  DOC4's spike, and not taken).
- **Two `hayro-syntax` versions** (typst-library pins 0.7): accepted, noted in `deny.toml`'s
  duplicates if the bans check flags it.

## Verification receipts

- DOC1c with free-edition D8 (increment 333, 2026-12-02), on the maintainer's Windows 11
  machine, every build at `-j 2`: `cargo fmt --check`; `cargo check --workspace
  --all-targets --exclude devagotchi-desktop` (no new warnings); `cargo test -p
  devagotchi-documents` 106 passed; `cargo test -p devagotchi --test documents_broker --test
  render_child --test ai_lexicon` all passed, the new empty-directory render among them;
  `cargo deny check` advisories, bans, licenses and sources ok; `bebop check --all` no
  violations; `bash -n` on the changed scripts and the PowerShell parser on both `.ps1`
  files. The Linux installer's POSIX head was run from a pipe under dash and under bash
  against a stamped copy served on 127.0.0.1 (`--print-target`, so nothing installed): it
  fetched and checked its own copy; a tampered copy and an unstamped copy were refused. The
  installers' CI checks, `tests/install_check.py` and `tests/machine_update_probe.py` install
  for real and run only in CI. Binary size: not measured. The release build before needs a
  checkout of `dbd31bc` beside this one, which this branch's work stays out of; the embedded
  payload is 4,798,452 bytes (`fonts.json`, the eleven faces and the three licenses), which
  is what the release binary grows by before compression. CI's release build records the
  sizes.

- DOC1 code half (increment 321, 2026-11-30), on the maintainer's Windows 11 machine: the
  workspace suite (desktop excluded) 1433 passed, 0 failed, 1 ignored (the bounded tests'
  child); the Postgres-backed tests skipped there (no `DEVAGOTCHI_TEST_POSTGRES_URL`). The bounded-child tests also
  ran on Linux, in a `rust:1.99.1-bookworm` container: 7 passed. On both, a child past its
  deadline was killed and reported as a timeout, a child past a 512 MiB cap failed (the same
  allocation run without the cap succeeds, checked by hand on Windows), and the next child
  answered. `cargo deny check`: advisories, bans, licenses and sources ok. CI has not run
  this branch yet.

- DOC2 (increment 323, 2026-12-01), on the maintainer's Windows 11 machine: the workspace
  suite (desktop excluded) 1466 passed, 0 failed, 2 ignored (the two re-run children); no
  `DEVAGOTCHI_TEST_POSTGRES_URL`, so the store tests took their skip path. `tests/e2e.py
  --no-hub` passed (35 of 35 tools exercised, the PDF tools by
  `tests/adapter_documents_probe.py` with the real `devagotchi render`); the hub probes need
  Postgres and were not run. `cargo deny check`: advisories, bans, licenses and sources ok
  (the new exceptions are in `deny.toml`; 25 more crates in two versions, warned).
  `generate-contracts --check`, `api-codegen --check`, `cargo fmt --check` and `bebop check
  --all` pass. On Linux, in a throwaway `rust:1.99.1-bookworm` container (24 cores): the
  contracts (49), documents (52) and machine-engine (190) suites and the runtime document
  tests (`documents_broker`, `render_child`, `documents_boundary`) pass. The first Linux run
  found what Windows could not: under the 1 GiB address-space cap, rayon's pool (a thread
  per core, each with a glibc malloc arena) could not start, and the job failed
  `render_failed`; the broker now gives the child `RAYON_NUM_THREADS=2` and
  `MALLOC_ARENA_MAX=2` (`CHILD_ENV` in `broker/documents/mod.rs`). CI has not run this
  branch.

- DOC5 (increment 327, 2026-12-01), on the maintainer's Windows 11 machine: the workspace
  suite (desktop excluded) 1480 passed, 0 failed, 2 ignored, over 43 test binaries; no
  `DEVAGOTCHI_TEST_POSTGRES_URL`, so the store tests, the account-hub refusal test among them,
  took their skip path. The parity test runs with `HUB_LATER` empty. `cargo fmt --check`,
  `cargo check --workspace --all-targets`, `cargo deny check`, `api-codegen --check` and
  `bebop check --all` pass. `tests/hub_probe.py` was checked for syntax only: the e2e
  harness, and so the hub-side PDF probe, was not run. CI has not run this branch.

- DOC6 (increment 328, 2026-12-01), on the maintainer's Windows 11 machine: the workspace
  suite (desktop excluded) over 44 test binaries ran 1489 passed, 1 failed, 2 ignored; the one
  failure was the hub's brand scan finding a product name in the new refusal's words, which
  were changed, and the hub's suite then ran 778 passed, 0 failed (the hub's own count in
  the first run was 777 and 1). No `DEVAGOTCHI_TEST_POSTGRES_URL`, so the store tests, the new
  `access_documents.rs` among them, took their skip path: they compile, and only CI runs them.
  The broker's session tests and the real child through remote envelopes
  (`documents_account/main.rs`) ran and passed. `cargo fmt --check`, `cargo check --workspace
  --all-targets`, `cargo deny check`, `api-codegen --check`, `generate-contracts --check` and
  `bebop check --all` pass. CI has not run this branch.

- DOC3 (increment 330, 2026-12-02), on the maintainer's Windows 11 machine, every build at
  `-j 2`; the full workspace suite was not run here (CI runs it). `cargo test` of contracts
  (56), documents (79), machine-engine (195 passed, 2 ignored: the re-run children) and mcp
  (41) passed; the hub's `machines::` tests 130 passed, and its landing, `api_keys`,
  `mcp::tests` and `identity::tests` filters passed; the runtime's `documents_broker` (2) and
  `documents_account` (3), with the real `devagotchi render`, passed. No
  `DEVAGOTCHI_TEST_POSTGRES_URL`: `access_documents_xlsx.rs` compiles and only CI runs it.
  `cargo fmt --check`, `cargo check --workspace --all-targets` (desktop excluded),
  `cargo deny check` (advisories, bans, licenses, sources ok; `cfb` now in two versions,
  warned), `api-codegen --check`, `generate-contracts --check` and `bebop check --all`
  pass. Python probes checked for syntax only; the e2e harness was not run. CI has not run
  this branch.

- DOC4 (increment 331, 2026-12-02), on the maintainer's Windows 11 machine, every build at
  `-j 2`; the full workspace suite was not run here (CI runs it). The Word tests in
  `engine/documents` (`cargo test -p devagotchi-documents docx`: 21 passed) ran before the
  rest was wired. `cargo test` of contracts, documents, machine-engine and mcp together was
  stopped by the session for low system memory while it compiled, before any test ran, and was
  not run again: the contracts' new tests (the Word request, `a_word_job_declares_its_paths_and_needs_its_guard`),
  the broker's (`documents_docx.rs`), the markdown page break and mcp's tool list are compiled
  (`cargo check --workspace --all-targets`, desktop excluded, passes) and only CI runs them.
  The hub's `machines::` tests 132 passed (the Word version gate and the parity test among
  them); the runtime's `ai_lexicon` (1), `documents_broker` (3) and `documents_account` (4),
  with the real `devagotchi render`, passed. No `DEVAGOTCHI_TEST_POSTGRES_URL`:
  `access_documents_docx.rs` compiles and only CI runs it. `cargo fmt --check`, `cargo deny
  check` (advisories, bans, licenses, sources ok; no new crate), `api-codegen --check`,
  `generate-contracts --check` (its TypeScript generator taken from the live checkout's
  `node_modules` by `NODE_PATH`, nothing downloaded) and `bebop check --all` pass (bebop found
  two modules in two homes, fixed: `grants/files/tests/mod.rs`,
  `runtime/devagotchi/tests/documents_account/main.rs`; `broker.rs`'s size-cap baseline was
  lowered to 550 by moving `check_size` to `broker/control.rs`). Word itself (Microsoft 365, by
  COM, read-only, no repair) opened a document `devagotchi render` wrote from markdown (two
  headings, a numbered list from 3 with a nested bullet list, code, a quote, a page break, a
  table, a PNG) and the same document after an `edit_docx` job: 20 paragraphs, one table, one
  inline picture, two lists, the headings in Word's own Heading 1 and Heading 2 styles, the
  list numbered from 3. LibreOffice is not installed here. Python probes checked for syntax
  only; the e2e harness was not run. CI has not run this branch.

- DOC7 (increment 332, 2026-12-02), on the maintainer's Windows 11 machine, every build at
  `-j 2`; the full workspace suite was not run here (CI runs it). `cargo test` of contracts
  (61) and documents (107, the six `pdf/tests/shown.rs` among them) passed; mcp (42) passed;
  the hub's whole lib suite (785, `machines::` 133 with the parity test and the version-5 gate)
  passed; the runtime's `ai_lexicon` (1), `documents_broker` (4, `read_file` on each document
  with the real `devagotchi render`) and `documents_account` (5, the read through a grant)
  passed. `cargo test -p devagotchi-machine-engine` (`files::` and the broker's new
  `documents_read_file.rs`) was stopped by the session for low system memory while it
  compiled and was not run again: those tests are compiled (`cargo check --workspace
  --all-targets`, desktop excluded, passes) and only CI runs them. `cargo fmt --check`,
  `cargo deny check` (advisories, bans, licenses, sources ok; `image` was already in the
  tree for Typst, no new crate), `api-codegen --check`, `generate-contracts --check` (after
  regenerating; NODE_PATH to the live checkout's `node_modules`) and `bebop check --all` pass.
  The desktop's TypeScript was not type-checked. CI has not run this branch.

## Delivery

DOC1c (the fonts embedded, with free-edition D8): committed on
`increment-333/fonts-embedded-one-install`, the integration branch, not pushed; no PR.
DOC7 (`read_file` reads documents, on every surface): committed on
`increment-332/read-file-documents`, not pushed; no PR.
DOC4 (Word, on every surface): committed on `increment-331/documents-word`, not pushed; no PR.
DOC3 (Excel, on every surface): committed on `increment-330/documents-excel`, not pushed; no
PR. DOC6 (with the parity plan's P13): committed on `increment-328/account-hub-documents`, not
pushed; no PR. DOC0 merged as #315. This revision (research and corrections): implementation in progress.
DOC1's code half merged as #321, the font half as #322. DOC2 merged as #324. DOC5 (the PDF
three through a hub): committed on `increment-327/documents-hub-tools`, not pushed; no PR.
