# Documents: one format, three verbs, the same folders every time

> ALPHA = PRE-RELEASE. Read [../README.md](../README.md) first.

A document format (PDF, Excel, Word) is read, written and edited on a machine the way a file is:
through the broker, under the machine's grants, with the same atomic write and the same refusals.
The format's own code is a library that turns bytes into answers and answers into bytes. It
decides nothing about paths, people or permissions.

Plan: [documents.md](../dev/plans/documents.md). PDF detail: [write-pdf.md](../dev/plans/write-pdf.md).
Status: **planned.** Nothing below exists yet. The first format built (PDF) becomes the exemplar,
and this page then names its files instead of describing them.

## The shape, in one picture

Every format repeats the same folders, the same three verbs and the same file names. Learn one
and you know all three.

```
platform/contracts/src/documents/          the wire: what an AI sends and gets back
  mod.rs                                   front door; bounds (MAX_*), defaults (DEFAULT_*)
  pdf.rs  xlsx.rs  docx.rs                 <Format>ReadInput/Answer, WriteInput/Answer, EditInput/Answer
  tests.rs

engine/documents/                          crate devagotchi-documents: bytes in, bytes out
  src/lib.rs                               wiring only
  src/pdf/   src/xlsx/   src/docx/         one folder per format, identical inside:
    mod.rs                                   front door: Owns / Serves / Settings / Depends on
    read.rs                                  bytes -> <Format>ReadAnswer
    write.rs                                 <Format>WriteInput -> bytes
    edit.rs                                  bytes + <Format>EditInput -> bytes
    tests/read.rs  tests/write.rs  tests/edit.rs
  src/markdown/                            markdown -> one document model, shared by pdf and docx writers
  src/fonts/                               the font pack: fonts.json, discovery order, roles
  src/limits/                              the bounds every reader enforces (zip size, entries, pages, cells)
  fixtures/<format>/<case>.<ext>           small samples, each with its source and license in fixtures/README.md

engine/machine-engine/src/broker/documents/  the broker: which path, which grant, the atomic write
  mod.rs  pdf.rs  xlsx.rs  docx.rs
interfaces/mcp/src/adapter/documents_tools.rs   the local tools (devagotchi mcp)
engine/hub/src/machines/documents.rs            the hub tools
```

## Rules

**D1. Three verbs, nine tools, one name shape.** Each format has `read_<format>`,
`write_<format>` and `edit_<format>`: `read_pdf`, `write_pdf`, `edit_pdf`, `read_xlsx`,
`write_xlsx`, `edit_xlsx`, `read_docx`, `write_docx`, `edit_docx`. The shape is the file family's
(`read_file`, `write_file`, `edit_file`) and Desktop Commander's `write_pdf`. A format never gets a
fourth verb. A new job is an option of one of the three (`edit_pdf` with `split`, `read_xlsx`
with `sheets_only`). Checked by a test listing the served tools.
- `read`: what is in it. Text, structure, metadata, paged like `read_file`.
- `write`: a new file from content (markdown, rows, a document model).
- `edit`: an existing file changed in place or into `output_path`, guarded by `expected_sha256`.
- Desktop Commander puts page operations in `write_pdf`. Here they are `edit_pdf`, and the
  tool's description says so, so an AI that knows Desktop Commander finds it.

**D2. The format crate decides nothing about the machine.** `engine/documents` has no
filesystem policy, no network, no async, no clock, no environment reads. It takes bytes and an
input struct, returns bytes or an answer, or a coded refusal. The broker owns paths, grants, the
mutation gate, the atomic write and the audit (G1). Checked by `deny.toml` (no HTTP client) and a
source scan (no `std::fs`, `std::env`, `tokio` in the crate outside `fonts/`, which reads the
font pack's directory once at start).

**D3. Every document job runs in the render child.** The broker starts `devagotchi render` (the
same binary, a child of itself) with a deadline and a memory cap from `broker.json`, writes the
job to its stdin and reads the answer from its stdout. A hostile or huge file can kill the child,
never the broker. One path for all three formats and all three verbs: no "small files run
in-process" shortcut until a measurement says the child costs too much, and then the
measurement goes in the plan.

**D4. Readers are bounded before they trust.** Every reader checks, before it allocates by
them: the compressed size (`MAX_DOCUMENT_BYTES`), the unzipped total and the entry count (zip
bombs), pages, sheets, rows, cells, and nesting depth. Each bound is a `pub const MAX_*` in
`platform/contracts/src/documents/mod.rs` (G3, G6), named in the refusal's message.

**D5. Answers page like files.** Text comes back in the same pages as `read_file` (the same
`MAX_*` per call, the same `offset`/`length` or cursor). A spreadsheet reads by sheet and range
(`A1:F200`). A whole workbook never comes back in one answer.

**D6. Writes go through the file domain's atomic write.** A new file beside the target, renamed
into place; `expected_sha256` against lost updates; the mutation gate (P11). The answer carries
`path`, `size`, `sha256` and `created` like `write_file`, plus the format's counts (`pages`,
`sheets`, `paragraphs`).

**D7. One refusal list per family.** Codes are shared across formats where the meaning is
shared: `document_too_large`, `document_damaged`, `document_encrypted`, `document_limit`
(with which bound), `format_unsupported` (with the format named), `render_failed`,
`render_timeout`. A format adds a code only for a meaning no other format has. Each code has
words and a `next`.

**D8. Fonts come from the pack, by role.** Writers pick faces by role (`text`, `mono`, `math`,
`ui`) from `fonts.json`, never by a file name in code. The hub serves the same pack's `web/`
faces to the UI, so a PDF and the app look alike. A font enters the pack only with its license
file and an allowed license (OFL-1.1, Apache-2.0, Bitstream Vera, Ubuntu Font Licence 1.0, MIT),
checked by a test over `fonts.json`.

**D9. The UI is dumb and parallel.** If a screen shows a document job, its route folder uses the
same names (`ui/src/routes/machines/documents/`), its types come from the generated client
(`api.md`), and it renders the engine's answer and refusals as they are. No document logic in
TypeScript.

## The canonical test

Each verb of each format has the same three tests, in `src/<format>/tests/<verb>.rs`:
1. **Round trip:** write, then read, gives back what was written (text, cells, pages).
2. **Bound:** an input one past each `MAX_*` refuses with `document_limit` naming that bound.
3. **Damage:** a truncated or corrupt fixture refuses with `document_damaged`, never a panic.

The broker's tests (`broker/tests/documents.rs`) prove the grant, the atomic write and the child:
a job past its deadline refuses with `render_timeout` and the broker still answers the next call.

## Anti-patterns

- A fourth verb, or a tool named by a library (`typst_compile`, `calamine_read`).
- Reading the file inside `engine/documents` (D2), or a reader that trusts a declared size.
- A format writer with its own font list.
- A refusal string that only one format uses for a meaning they share.
- A shortcut that runs a parser in the broker's process "because the file is small".

## The mechanical checks

| Check | Holds | Status |
|---|---|---|
| Served tool list contains exactly the nine document tools | D1 | planned (documents plan DOC5) |
| Source scan of `engine/documents` | D2 | planned (DOC1) |
| `deny.toml` bans an HTTP client in `devagotchi-documents` | D2 | planned (DOC1) |
| Per-format round-trip, bound and damage tests | D4, D5, D7 | planned (DOC2 to DOC4) |
| `fonts.json` license and sha256 test | D8 | planned (DOC1) |
