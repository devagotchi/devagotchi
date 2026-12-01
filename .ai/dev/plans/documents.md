# Documents on a machine: PDF, Excel and Word (P10 and the documents part of D3)

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-11-30: F5, Desktop Commander parity, as the first solo
  release; documents are the largest gap left ([parity](../../docs/desktop-commander-parity.md)).
  Then: "have online research ... so it will be truly aligned with existing code".
- PR: not_created
- Objective: an AI reads, writes and edits PDF, Excel and Word files on a connected machine,
  locally and through a hub (account hubs included), through the broker and its grants, with
  nothing downloaded at run time.
- Non-goals: OCR; outside converters (LibreOffice, pandoc, Chrome); legacy `.doc`; macros;
  formula evaluation; PDF form filling; reading PDFs from URLs (`read_url` then `read_pdf`).
- Architecture: [the documents pattern](../../patterns/documents.md) (D1 to D10). Evidence,
  versions and sources: [documents-research.md](documents-research.md). The PDF detail of
  [write-pdf.md](write-pdf.md) holds where this plan does not correct it (its header lists what).

## Decisions

1. **Nine tools, verb first** (pattern D1): `read_`, `write_`, `edit_` for `pdf`, `xlsx`,
   `docx`. Desktop Commander overloads `read_file` and `edit_block`; here each tool has one
   closed schema, and `read_file` on a document refuses `use_document_tool` naming the right one.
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
   | Word write | `ooxmlsdk =0.15.0`, or quick-xml parts if DOC4's spike says so | default |

5. **Edits patch only the parts they change** and copy every other zip part byte for byte
   (`src/package/`): no library round-trips a whole workbook or document.
6. **Fonts committed, by role**, under `engine/documents/fonts/`, from their upstream releases
   with license files: Libertinus Serif (text), Libertinus Math (math), DejaVu Sans Mono (mono),
   Inter 4.1 (ui, unless the operator picks another OFL family). Nothing downloaded at build or
   run time; nothing from the operator's `Fonts.zip` (no licenses).
7. **Account hubs admit documents** (D10) in DOC6, with the same machinery P13 needs for search
   sessions; until then the hub tools refuse `not_granted` there.

## Milestones

### DOC1: the crate, the bounded child, the font pack

- `Cargo.toml`: `engine/documents` in `members` and `default-members`; a path entry in
  `[workspace.dependencies]`.
- `engine/documents/`: `Cargo.toml`, `src/lib.rs`, the empty format folders with their front
  doors, `src/package/` (bounded zip open: entry count, declared and actual sizes via `take`,
  overlapping entries; part read; part replace; copy the rest), `src/fonts/` (`fonts.json`
  reader, discovery order of write-pdf §10 with `documents.fonts_dirs`), `src/render/`
  (`cli`, job and answer frames), `fixtures/README.md`.
- `engine/documents/fonts/`: `fonts.json` (file, family, role, license, sha256), `text/`,
  `math/`, `mono/`, `ui/`, `web/` (woff2 made by `devtool/font-pack` with `ttf2woff2`), `LICENSES/`.
- `engine/machine-engine/src/execution/platform/{linux,windows}.rs`: the bounded child.
  `RLIMIT_AS` and `RLIMIT_CPU` in `pre_exec` with its own process group; Windows
  `JOB_OBJECT_LIMIT_PROCESS_MEMORY` with `KILL_ON_JOB_CLOSE`; a wall-clock kill. Real-OS tests.
- `engine/machine-engine/src/broker.rs` `BrokerConfig`: `#[serde(default)] documents:
  DocumentSettings` (`enabled`, `deadline_ms`, `memory_mib`, `fonts_dirs`, `system_fonts`),
  `deny_unknown_fields`, defaults from `settings::default_*`. The operator's, not changed live.
- `engine/machine-engine/src/files/write/mod.rs`: a `pub(crate)` put-bytes commit factored out
  of `replace()`, without the 32 KiB inline cap, still checking `expected_sha256`.
- `runtime/devagotchi/src/main.rs`: `Some("render")`, kept out of `USAGE`, with a test.
- Delivery of the pack: `dist-workspace.toml` `include`; `deploy/linux/install-devagotchi.sh`
  and `deploy/windows/install-devagotchi.ps1` copy `share/devagotchi/fonts/` into the version
  directory; `deploy/compose/Dockerfile` copies it to `/usr/share/devagotchi/fonts` with a
  `BUILT_IN` const, as `downloads` and `ui` do.
- Acceptance: a render past its deadline refuses `render_timeout` and past its memory cap
  `render_failed`, and the broker answers the next call (Linux and Windows CI); the `fonts.json`
  test passes and fails on a removed license; the release archive lists
  `share/devagotchi/fonts/fonts.json`; `cargo deny check` passes.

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
  `UNTRUSTED` (`pattern.rs`); `read_file` on `.pdf` refuses `use_document_tool`.
- Acceptance: the canonical three tests per verb; a Unicode round trip (Latin, Greek, Cyrillic)
  that the Go bridge printed as `?`; delete, insert, rotate and merge keep the expected page
  order; a measured compile time and peak memory for a 20-page document, written here.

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

### DOC5: the hub tools and every list that names a tool

- `engine/hub/src/machines/documents/{mod.rs, mcp.rs}` (flat `*OnMachine` inputs), merged in
  `machines/mod.rs`; `scope_for` (`FilesRead`/`FilesWrite`) and `identity/model.rs` `TOOLS`
  rows; `machines/link/calls.rs` `jobs_saw`.
- Lists: `site/web/landing/popups.rs`, `site.json` instructions, the machines skill,
  `tests/hub_probe.py`, `tests/mcp_protocol.py`, `.ai/docs/desktop-commander-parity.md`,
  `.ai/patterns/mcp-tools.md` N2 exceptions, `CHANGELOG.md`, `.ai/lexicon.yaml`.
- Acceptance: the served-tool tests and probes list the nine; `generate-contracts --check`
  passes (run by hand; no workflow runs it).

### DOC6: documents on account hubs (and search sessions, P13)

- `platform/contracts/src/grants/files/`: document operations in `FileOperation` (or a sibling
  enum) with `paths()` declaring every path (`output_path`, `source_path`, merged and inserted
  PDFs, markdown images), `action()` and `require_guard()`; an additive link change gated by a
  new `REMOTE_FILE_ACCESS_VERSION` (`link.md`); receipts in `journal/files`; `idempotency_key`
  on the hub inputs.
- Acceptance: the nine tools work through an account hub on Postgres; a revoked grant refuses
  the next call; P13's search sessions are admitted the same way or the row says why not.

## Risks

- **Size:** the PDF engine adds about 10 MB to the download (write-pdf §4). Approved 2026-11-30.
- **Hostile files:** held by D3 (the child) and D4 (bounds before trust), each with a test.
  hayro and Typst both have known timeout and memory paths; the child is the answer, not trust.
- **Unverified:** Typst compile time and memory (measured at DOC2); lopdf's text quality on
  real-world PDFs (sources disagree; a fixture set at DOC2); ooxmlsdk build cost (DOC4 spike).
- **Two `hayro-syntax` versions** (typst-library pins 0.7): accepted, noted in `deny.toml`'s
  duplicates if the bans check flags it.

## Verification receipts

None yet.

## Delivery

DOC0 merged as #315. This revision (research and corrections): implementation in progress.
