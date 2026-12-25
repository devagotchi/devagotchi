# Documents: one format, three verbs, the same folders every time

> ALPHA = PRE-RELEASE. Read [../README.md](../../README.md) first.

A document format (PDF, Excel, Word) is read, written and edited on a machine the way a file is:
through the broker, under the machine's grants, with the same atomic write and the same refusals.
The format's own code is a library that turns bytes into answers and answers into bytes. It
decides nothing about paths, people or permissions.

Plan: [documents.md](../archive/documents-plan.md). Evidence: [documents-research.md](../archive/2026-11-30-documents-research.md).
Status: **partly built.** DOC1 exists: the crate with its front doors, `package/`, `fonts/`
and `render/`, the bounds in `platform/contracts/src/documents/`, the bounded child
(`services/machines/machine-engine/src/execution/platform/bounded/`, a folder of its own because the
platform's `linux.rs` and `windows.rs` sit at their size-cap baselines), `devagotchi render`,
and the font pack, embedded in the binary (DOC1c, D8), so every way of installing or running
Devagotchi has it.
DOC2 built PDF on the local surface (`devagotchi mcp`): `read_pdf`, `write_pdf`, `edit_pdf`.
It is the exemplar: `platform/contracts/src/documents/pdf.rs`; `services/machines/documents/src/pdf/`
(`read.rs`, `write.rs`, `edit.rs`, `world.rs`, the Typst `World`) with `src/markdown/` and
`src/render/pdf.rs`; `services/machines/machine-engine/src/broker/documents/{mod.rs, pdf.rs}`;
`services/clients/mcp/src/adapter/documents_tools.rs`. DOC5 serves the three through a hub
(`apps/hub/src/machines/documents/`); DOC6 admits them on a hub with its own accounts (D10).
DOC3 built Excel the same way on every one of those surfaces: `read_xlsx`, `write_xlsx`,
`edit_xlsx` (`documents/xlsx.rs`, `services/machines/documents/src/xlsx/`, `broker/documents/xlsx.rs`,
`machines/documents/xlsx/`). DOC4 built Word likewise: `read_docx`, `write_docx`, `edit_docx`
(`documents/docx.rs`, `services/machines/documents/src/docx/`, `broker/documents/docx.rs`,
`machines/documents/docx/`); its writer is WordprocessingML written here with quick-xml's
escaping, not a part library (the documents plan's DOC4 spike). DOC7 made `read_file` read
documents: the contract in `documents/shown.rs`; a PDF's pages as text or images in
`services/machines/documents/src/pdf/{shown,glance,draw}.rs` (the read's own option, not a fourth verb),
run by `render/shown.rs`; the broker's half in `broker/documents/shown.rs`; both surfaces'
answer in `services/clients/mcp/src/shown.rs`.

## The shape, in one picture

Every format repeats the same folders, the same three verbs and the same file names. Learn one
and you know all three. Each layer follows the family that came before it (search sessions,
#317), so nothing here is new except the names.

```
platform/contracts/src/documents/            the wire (machine-capability.md, step 1)
  mod.rs                                     front door; MAX_* / DEFAULT_* and default_*; DocumentWritten
  pdf.rs  xlsx.rs  docx.rs                   <Format><Verb>Input, <Format>Content
  tests.rs

services/machines/documents/                            crate devagotchi-documents: bytes in, bytes out
  src/lib.rs                                 wiring only
  src/pdf/  src/xlsx/  src/docx/             one folder per format, identical inside:
    mod.rs                                     front door: Owns / Serves / Settings / Depends on
    read.rs                                    bytes -> <Format>Content
    write.rs                                   <Format>WriteInput (+ named bytes) -> bytes
    edit.rs                                    bytes + <Format>EditInput -> bytes
    tests/read.rs  tests/write.rs  tests/edit.rs
  src/markdown/                              markdown -> one block model, shared by the pdf and docx writers
  src/package/                               the zip package: bounded open, part read, part replace, copy the rest
  src/fonts/                                 fonts.json, the pack's directory, faces by role
  src/render/                                the child: one job in on stdin, one answer out on stdout
  fonts/                                     the font pack (committed): text/ math/ mono/ ui/ web/ LICENSES/ fonts.json README.md
  fixtures/<format>/<case>.<ext>             small samples; source and license in fixtures/README.md

services/machines/machine-engine/src/broker/documents/  the broker: paths, grant, child, commit
  mod.rs  pdf.rs  xlsx.rs  docx.rs
services/machines/machine-engine/src/execution/platform/bounded/{mod,linux,windows}.rs   the bounded child (memory, CPU, wall clock)
services/clients/mcp/src/adapter/documents_tools.rs    the local tools (devagotchi mcp)
apps/hub/src/machines/documents/{mod.rs, mcp.rs}  the hub tools
apps/devagotchi/src/main.rs               Some("render") => devagotchi_documents::render::cli
```

## Rules

**D1. Three verbs, nine tools, one name shape.**
- Tools: `read_pdf`, `write_pdf`, `edit_pdf`, `read_xlsx`, `write_xlsx`, `edit_xlsx`, `read_docx`,
  `write_docx`, `edit_docx`. The file family's parity shape (`read_file`, `write_file`), set by
  Desktop Commander's `write_pdf`: a named exception to `mcp-tools.md` N2, like the file tools.
- Broker methods are noun then verb, as `file_read` is: `pdf_read`, `xlsx_edit`, `docx_write`.
  Request variants `PdfRead(PdfReadInput)`; answers `PdfContent`, `XlsxContent`, `DocxContent`,
  and one `DocumentWritten` for every write and edit.
- A format never gets a fourth verb. A new job is an option of one of the three.
- `read`: what is in it, paged. `write`: a new file from content or from a source file.
  `edit`: an existing file changed, guarded by `expected_sha256`, in place or into `output_path`.
- `read_file` reads documents too, as Desktop Commander's does (operator, 2026-12-01): on a
  `.pdf`, `.xlsx` or `.docx` it answers with the same reader as `read_<format>`, choosing the
  cheapest representation that keeps what the model needs (text for text-rich pages, a page
  image sized to a token budget for scans, charts and forms), and says which it chose and what
  it cost (documents plan DOC7, token-economy plan). `get_file_info` adds pages or sheets.
  Desktop Commander's page operations in `write_pdf` are `edit_pdf` here; its description says so.

**D2. The format crate decides nothing about the machine.** `services/machines/documents` takes bytes and
an input, and returns bytes, an answer, or a coded refusal. No `std::fs` or `std::env` outside
`fonts/` (which reads the pack once) and `render/` (stdin and stdout); no network, no async, no
clock (`today` is passed in). The broker resolves every path the job names (the file, `output_path`,
`source_path`, each PDF to insert, each image a markdown file links) through the grant before
the job starts, and passes their bytes in. Checked by a source scan; HTTP clients are already
banned for any crate not on a `deny.toml` wrappers list.

**D3. Every document job runs in the render child, outside the mutation gate.**
- The broker starts `devagotchi render` through the bounded-child primitive in
  `execution/platform/*` (memory cap, CPU limit, wall-clock deadline, killed with its process
  group or Job Object). A hostile or huge file can kill the child, never the broker.
- The job goes in on stdin (one JSON frame, then the named input files' bytes, length-prefixed);
  the answer comes back the same way on stdout.
- The broker renders first, then takes the mutation gate only to check `expected_sha256` and
  commit. The gate is never held during a render (P11's `MUTATION_WAIT`).
- A document request holds for its render deadline, as `operation_wait` holds for its timeout:
  `held_for()` returns the request's `deadline_ms` (default and maximum are contract bounds,
  clamped by the broker's `documents` settings).
- One path for all formats and verbs: no in-process shortcut for small files until a
  measurement says the child costs too much, and the measurement goes in the plan.

**D4. Readers are bounded before they trust.** Before allocating by them, every reader checks
the file size, the zip's entry count and declared sizes (and caps every read with `take`),
XML depth, pages, sheets, rows, cells. Each bound is a `pub const MAX_*` in
`platform/contracts/src/documents/mod.rs` (G3, G6) and is named in the refusal's message.

**D5. Answers fit the wire.** A request is at most 64 KiB and an answer at most 256 KiB.
- Reads page: text by page, rows by range or offset, outline or XML lines by offset.
- Large content goes in as a file (`source_path`), never inline past the frame.
- `read_pdf`'s page image is written to a file the AI names, and `read_image` reads it.
  `read_file`'s page images (DOC7) go inline as image content, never to a file, within the
  answer's 192 KiB of text and images (`MAX_SHOWN_BYTES`); a page that does not fit is the
  next call.

**D6. Writes commit through the file domain's atomic write.** A new file beside the target,
renamed into place; `expected_sha256` refuses `changed_since_read`; an existing file is not
overwritten unless the input says `overwrite`. `DocumentWritten` carries `path`, `size`, `sha256`
and `created`, like `FileWritten`, plus the format's counts (`pages`, `sheets`, `cells`, `parts`).

**D7. One refusal list for the family.** Shared codes: `document_too_large`, `document_damaged`,
`document_encrypted`, `document_limit` (naming the bound), `format_unsupported` (naming the
format), `render_failed`, `render_timeout`, and the font pack's `fonts_missing` and
`fonts_damaged`. A format adds a code only for a
meaning no other format has. The broker answers `{code, message}`; `next` comes from one table in
the contracts, mapped on both surfaces, as `ConfigRefusal::of` does.

**D8. Fonts come from the pack, by role.** Writers pick faces by role (`text`, `math`, `mono`,
`ui`) from `fonts.json`, never by a file name in code. Folders are named by role (`core` is a
forbidden folder name). Each font ships with its license file in `fonts/LICENSES/`.
typst-assets' own fonts stay off (GUST and GPL licenses `cargo deny` cannot see). The pack is
embedded in the binary (`include_bytes!`, documents plan DOC1c), so every way of installing
or running Devagotchi has it; `documents.fonts_dirs` in `broker.json` adds fonts, never
replaces the pack.

**D9. The UI is dumb and parallel.** If a screen shows a document job, its route folder uses the
same names (`apps/web/src/routes/machines/documents/`), its types come from the generated client
(`api.md`), and it renders the engine's answer and refusals as they are.

**D10. Account hubs admit documents like files, or refuse.** On a hub with its own accounts,
a document tool goes through the account access admission with every path it names declared up
front, its guard, and a receipt, as `read_file` and `write_file` do (DOC6). The verbs are
`FileOperation` variants (`platform/contracts/src/grants/files/`); `paths()` names what the
input names, and the broker adds what those files name in turn (a markdown's images:
`broker/documents/named.rs` `named_images`) before the call goes to the grant. The job runs as
it does locally, with every path it resolves checked against the admitted call and its end
bound to the grant's authority (`Granted`). A new format's verbs join the same enum with a
remote file access version of their own, since a broker built before them cannot parse them:
PDF is 2 (`REMOTE_FILE_ACCESS_JOBS`), Excel 3 (`REMOTE_FILE_ACCESS_XLSX`), Word 4
(`REMOTE_FILE_ACCESS_DOCX`), and `read_file` and `get_file_info` on a document 5
(`REMOTE_FILE_ACCESS_DOCUMENT_FILES`: still the read of one path, run in the child). A
broker too old for a verb is refused `machine_update_required`, never sent it.

## The canonical test

Each verb of each format has the same three tests, in `src/<format>/tests/<verb>.rs`:
1. **Round trip:** write, then read, gives back what was written (text, cells, pages).
2. **Bound:** an input one past each `MAX_*` refuses with `document_limit` naming that bound.
3. **Damage:** a truncated or corrupt fixture refuses with `document_damaged`, never a panic.

The broker's tests (`broker/tests/documents.rs`) prove the grant, the commit and the child: a
job past its deadline refuses `render_timeout`, a job past its memory cap refuses
`render_failed`, the broker answers the next call, and a file write during a render is not
held up by it.

## Anti-patterns

- A fourth verb, or a tool named by a library (`typst_compile`, `calamine_read`).
- Reading a file inside `services/machines/documents` (D2), or a reader that trusts a declared size.
- Holding the mutation gate while a document renders.
- A format writer with its own font list, or a font without a license file.
- A refusal string that only one format uses for a meaning they share.
- An answer that only fits the wire for small files.

## The mechanical checks

| Check | Holds | Status |
|---|---|---|
| Served tool lists (hub probe, `mcp_protocol.py`, landing popups) contain the nine tools | D1 | in place (PDF DOC5, Excel DOC3, Word DOC4): `tests/hub_probe.py`, `tests/mcp_protocol.py`, `the_tool_list_is_the_tools_the_hub_serves` and the parity test (`apps/hub/src/machines/tests/parity.rs`) |
| Source scan of `services/machines/documents` (no `std::fs`/`std::env` outside `fonts/` and `render/`; no network, process or clock) | D2 | in place (DOC1): `apps/devagotchi/tests/documents_boundary.rs` |
| A child past its deadline is killed as a timeout, one past its memory cap fails, the next answers | D3 | in place (DOC1): `services/machines/machine-engine/src/execution/platform/bounded/tests.rs`, Linux and Windows; macOS (a watchdog on the physical footprint, MAC4) on CI's macOS runner |
| The broker refuses `render_timeout` and `render_failed` and answers the next call; a `write_file` during a render is not held up; every path is refused by the grant before a job starts | D2, D3 | in place (DOC2): `services/machines/machine-engine/src/broker/tests/documents.rs`; the real child end to end in `apps/devagotchi/tests/documents_broker/main.rs` and `tests/adapter_documents_probe.py` |
| Package bounds: zip bomb, entry count, truncation, header disagreement, raw copy | D4 | in place (DOC1): `services/machines/documents/src/package/tests.rs` |
| Per-format round-trip, bound and damage tests | D4, D5, D7 | PDF in place (DOC2): `services/machines/documents/src/pdf/tests/{read,write,edit}.rs`; Excel in place (DOC3): `services/machines/documents/src/xlsx/tests/{read,write,edit}.rs`, with the Go bridge's five Excel bugs and a chart and comment kept byte for byte; Word in place (DOC4): `services/machines/documents/src/docx/tests/{read,write,edit}.rs`, with the Go bridge's docx test ported, its Word bugs each tested, a malformed `new_xml` refused `document_damaged`, and styles and every other part kept byte for byte |
| Markdown text reaches Typst only as `sys.inputs` strings; the compiler is asked for no file | D2 | in place (DOC2): `typst_syntax_in_markdown_renders_literally_and_reads_nothing` in `services/machines/documents/src/pdf/tests/write.rs` |
| The committed pack loads and covers every role | D8 | in place (DOC1): `services/machines/documents/src/fonts/tests.rs` |
| Account-hub admission tests on Postgres | D10 | PDF in place (DOC6): `apps/hub/src/agenticff/http/tests/access_documents.rs` (CI's Postgres); Excel (DOC3): `access_documents_xlsx.rs` beside it; Word (DOC4): `access_documents_docx.rs`; the broker's half with the real child in `apps/devagotchi/tests/documents_account/main.rs`; `paths()` of every operation in `platform/contracts/src/grants/files/tests/` |
