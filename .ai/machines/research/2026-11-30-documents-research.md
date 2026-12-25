---
status: active
category: machines
type: research
updated: 2026-12-25
---

# Documents: research notes (2026-11-30)

The evidence behind [documents.md](../plans/documents-plan.md). Three passes: what the code requires, what
the libraries can do, and what Desktop Commander and the operator's Go bridge actually do.
Versions, licenses and MSRVs were checked with `cargo info` on 2026-11-30; every other claim
carries its source. Where a claim could not be verified, it says so.

## 1. What the code requires (main at bd1f2a0)

The newest capability family is search sessions (#317, commit 68fa43b4: 66 files). Documents
touch the same set, in the same places.

| Concern | Where it lives | What documents must do |
|---|---|---|
| Wire envelope | `platform/contracts/src/lib.rs`: `RequestBody` (adjacently tagged `{method, params}`), `held_for()`, `ResponseBody`, `kind()` | Add variants `PdfRead(PdfReadInput)` and so on; methods are noun-then-verb (`file_read`, so `pdf_read`) |
| Method list | `REQUEST_METHODS` in `platform/contracts/src/system.rs`, in `RequestBody` order | Nine entries |
| Who and what a request names | `target()`, `caller()`, `caller_slot()` in `platform/contracts/src/interactive.rs` | A row per variant (G5: no `_ =>`) |
| Descriptions | `platform/contracts/src/describe.rs`: a `pub const` per tool and `BROKER_TOOLS` pairs; `system/tests.rs` checks `BROKER_TOOLS` covers `REQUEST_METHODS` | Nine constants, nine pairs |
| Exporter and generated files | `platform/contracts/src/bin/export-contracts.rs` (`BrokerContracts`); `node scripts/generate-contracts.cjs` writes three files; `--check` is run by hand, no workflow runs it | Add every type; regenerate; run `--check` |
| Broker dispatch | `Broker::handle` (`engine/machine-engine/src/broker.rs`), G5 tables `mutation()` and `answer()` (`broker/files.rs`), `on_system`, the hub's `Links::jobs_saw` (`engine/hub/src/machines/link/calls.rs`) | A dispatcher `on_documents` and a row in each table |
| Paths and grants | `files/given.rs::absolute`, then `Scope::resolve`; `Scope` carries the grant | Every path a job names is resolved this way, before the job runs |
| Atomic write | `files/write/mod.rs`: private `replace()`, `Scope::write` capped at `MAX_FILE_WRITE_BYTES` (32 KiB), `expected_sha256` refusing `changed_since_read` | Factor out a `pub(crate)` put-bytes helper with no 32 KiB cap |
| Mutation gate (P11) | `MutationGate`, `MUTATION_WAIT = IO_TIMEOUT - 2 s` (`broker/files.rs`) | Never held while rendering; taken only to check the sha and commit |
| Deadlines | `IO_TIMEOUT` 5 s (`platform/ipc/src/lib.rs:24`); hub `CALL_TIMEOUT` 30 s (`machines/link/calls.rs:12`) plus `held_for()` | A document request holds for its render deadline, as `operation_wait` holds for its timeout |
| Size caps | request frame `MAX_FRAME_BYTES` 64 KiB (`contracts lib.rs:30`); answer `MAX_RESPONSE_BYTES` 256 KiB (`ipc lib.rs:21`) | Answers page; page images go to a file and `read_image` reads them |
| Broker settings | `BrokerConfig` (`broker.rs:51-63`), flat fields with `settings::default_*`, `deny_unknown_fields`; live changes only for flat keys (`CHANGEABLE_SETTINGS`, `SETTING_KEYS`) | One `#[serde(default)] documents: DocumentSettings` object; operator's, not changed live |
| Local tools | `interfaces/mcp/src/adapter/search_tools.rs` is the template; `pattern.rs` checks names and hints; `UNTRUSTED` lists tools whose answers are data | `documents_tools.rs`; `read_*` added to `UNTRUSTED` |
| Hub tools | `engine/hub/src/machines/searches/{mod.rs, mcp.rs}`: flat `*OnMachine` inputs, `self.call(...)` | `machines/documents/{mod.rs, mcp.rs}`; `machines/documents.rs` would break `naming.domain-role-files` |
| Scopes | `identity/accounts/api_keys/scope.rs::scope_for`; `identity/model.rs` `TOOLS` rows; `identity/tests/scopes.rs` | `FilesRead` / `FilesWrite`; a row per tool |
| Account hubs | `mcp/callers/start.rs`, `mcp/callers/files.rs::files_granted`; the closed `FileOperation` (`platform/contracts/src/grants/files/mod.rs`) with `paths()`, `action()`, `require_guard()`; `REMOTE_FILE_ACCESS_VERSION = 1`; receipts in `journal/files` | New operations, every path declared, guards, receipts, an additive link change; until then `not_granted`, as searches (P13) |
| Lists that name tools | `site/web/landing/popups.rs` `TOOLS` (exact-match test), `site.json` instructions, the machines skill and `mcp/tests/plugins.rs`, `machines/tests/parity.rs`, `tests/hub_probe.py`, `tests/mcp_protocol.py`, the parity doc, `CHANGELOG.md`, `.ai/lexicon.yaml` | Each updated in the same change |
| Child processes | Only `devagotchi start --background` and the link updater spawn the binary itself; Linux has a process group and pidfd, no rlimits or cgroups; Windows has a Job Object with `KILL_ON_JOB_CLOSE` only; `unsafe` is confined to `engine/machine-engine/src/execution/platform/*` | A new bounded-child primitive there: `RLIMIT_AS` and `RLIMIT_CPU` on Linux, `JOB_OBJECT_LIMIT_PROCESS_MEMORY` on Windows |
| The child's entry | `runtime/devagotchi/src/main.rs` dispatch (`Some("broker") => ...`) | `Some("render") => devagotchi_documents::render::cli(args)`, not in `USAGE`; the program path injectable for tests |
| Crate | Workspace `members` and `default-members`; crate name must match its folder; `deny.toml` already bans HTTP clients for any crate not on a wrappers list | `engine/documents`, named `devagotchi-documents`; a license outside the list goes in a per-crate exception |
| Font pack delivery | `dist-workspace.toml` has no `include`; `scripts/stage-downloads.sh` only copies finished archives; both installers copy binaries only; the image has `/usr/share/devagotchi/{downloads,ui}` with `BUILT_IN` consts | cargo-dist `include`; both installers copy `share/`; the Dockerfile copies the pack; a `BUILT_IN` const |
| Folder names | `naming.forbidden-folder-names` refuses `core`, `common`, `shared`, `utils`, `lib`, `base` (all paths); `naming.domain-role-files` covers `engine/hub/src/**` only | Font folders named by role; `read.rs`/`write.rs`/`edit.rs` are allowed in `engine/documents` |

## 2. The libraries

| Job | Crate | Version (date) | License | MSRV | Notes |
|---|---|---|---|---|---|
| PDF from markdown | `typst`, `typst-pdf` | 0.15.1 (2026-07-17) | Apache-2.0 | 1.92 | Embed by implementing `World`; skip `typst-kit` (its `system-downloader` pulls ureq and OpenSSL); packages answer `FileError`; untrusted text through `LibraryBuilder::with_inputs`, never spliced into markup. Typst follows symlinks out of the root (typst issue #5454): the `World` serves only bytes the broker passed in. No published compile time or memory figures: measure at DOC2 |
| Markdown events | `pulldown-cmark` | 0.13.6 | MIT | 1.71.1 | `default-features = false`; never `ENABLE_WIKILINKS` (RUSTSEC-2026-0414, -0433, fixed in 0.13.6). `comrak` is BSD-2-Clause, rejected. `cmarker` is a Typst package (WASM), not a crate |
| PDF pages and text | `lopdf` | 0.47.0 (2026-11-04) | MIT | 1.88 | `default-features = false` (defaults pull rayon and a clock). Delete pages, outlines, per-page text, decrypt, page images; `LoadOptions` caps decompressed size. No merge, insert or rotate methods (built on the page tree), no form API, no depth limit beyond RUSTSEC-2026-0187's fix |
| PDF page to PNG | `hayro` | 0.9.0 (2026-11-02) | Apache-2.0 OR MIT | 1.92 | Pure Rust, forbids unsafe; its README says timeouts and OOM are still possible, so only in the child. `typst-library` pins `hayro-syntax` 0.7, so the tree holds two versions |
| Excel read | `calamine` | 0.39.0 (2026-11-29) | MIT | 1.89 | No default features. xlsx, xlsm, xls, xlsb, ods; cached values and formula text; dates; merged cells. A hardening release (`MAX_CELLS`); RUSTSEC-2026-0436 fixed in 0.38 |
| Excel write | `rust_xlsxwriter` | 0.105.0 (2026-11-29) | MIT OR Apache-2.0 | 1.88 | No default features. Write only |
| Excel edit, Word read and edit | `zip` + `quick-xml` | 9.9.0; 0.42.0 | MIT; MIT | 1.89; 1.86 | `zip` defaults include `zstd` (C), `bzip2`, `lzma`: use `default-features = false, features = ["deflate"]`. GHSA-m665-v7pm-7grj affects zip 9.0.4 and older. quick-xml resolves only predefined entities (no billion laughs) and has no depth limit: count it. RUSTSEC-2026-0194/-0195 fixed in 0.41 |
| Word write | `ooxmlsdk` | 0.15.0 (2026-11-03) | MIT OR Apache-2.0 | 1.88 | Typed parts, untouched parts copied as they were, a 5,477-file round-trip corpus (project README). Pre-1.0: a spike at DOC4 decides between it and writing the parts with quick-xml |

Rejected: `umya-spreadsheet` (documented round-trip losses: comments, charts, themes; issues
#281, #283, #285, #289; stable line on zip 8), the `docx-rs` reader (drops content: #933, #937,
#941, #945), `docx-rust` (zip 4, stale), `pdfium-render` (native library), `mupdf` (AGPL-3.0),
`qpdf` (C++), `pdf-extract` (open panic issues, a second lopdf), `comrak` (BSD-2-Clause),
`woofwoof` (C++ build), typst-kit's download features (network, OpenSSL).

Excel range edits and Word edits patch only the parts they change (`xl/worksheets/sheetN.xml`,
`xl/sharedStrings.xml`, `word/document.xml`) and copy every other part byte for byte. No
source documents how established tools do this; it is the conclusion from the round-trip
losses above, and openpyxl warns the same ("shapes will be lost from existing files").

## 3. Fonts

typst-assets' NOTICE (v0.15.1) puts its fonts under OFL-1.1 (Libertinus), the GUST Font
License (New Computer Modern), GPL-3.0 with font exception (NewCM10-Regular) and the Bitstream
Vera license (DejaVu Sans Mono). The crate declares Apache-2.0 only, so `cargo deny` cannot see
them: the `fonts` and `embedded-fonts` features stay off, and the pack takes its fonts from
their own upstream releases instead, each with its license file:
- Text: Libertinus Serif (OFL-1.1). Math: Libertinus Math (OFL-1.1). Mono: DejaVu Sans Mono
  (Bitstream Vera). UI: Inter 4.1 (OFL-1.1) unless the operator picks another OFL family.
- New Computer Modern is left out (GUST/GPL). OFL allows bundling and embedding, not selling
  the fonts alone.
- The operator's `Fonts.zip` is a copy of a Windows Fonts folder (Microsoft and Adobe fonts, no
  license files): nothing from it ships.
- The UI's woff2 files are Inter's own, from its release (`web/`): no converter is needed, so
  `ttf2woff2` and a `devtool/font-pack` are not used (increment 322).
- Each font ships with its license file in `fonts/LICENSES/`; the pack's test checks that the
  committed pack loads and covers every role, nothing more (operator, 2026-12-01).

## 4. Running untrusted files

Every serious converter isolates the parser in its own process: Collabora Online (a Kit
process per document, chroot or namespaces or Landlock), Dangerzone (LibreOffice in gVisor, no
network), Chrome (PDFium in sandboxed renderers), Gotenberg (timeouts and restarts). Sources:
nextcloud.com/blog/collabora-landlock-adds-a-third-tougher-sandbox-tier,
gvisor.dev/blog/2024/09/23/safe-ride-into-the-dangerzone,
chromium.googlesource.com (docs/security/process-sandboxes-by-platform.md),
gotenberg.dev/docs/troubleshooting. The mechanisms: `setrlimit` with `RLIMIT_AS` and
`RLIMIT_CPU` (man7.org setrlimit(2)), cgroup v2 `memory.max` (docs.kernel.org cgroup-v2), and
Windows Job Objects with `JOB_OBJECT_LIMIT_PROCESS_MEMORY` (learn.microsoft.com,
JOBOBJECT_EXTENDED_LIMIT_INFORMATION).

## 5. What the tools must do

Desktop Commander (reference copy, v0.3.0) handles documents inside `read_file`, `write_file`,
`edit_block` and `get_file_info`, plus one tool of its own, `write_pdf`. The copy under
`reference/` is trimmed (no `utils/files/{excel,docx,pdf}.ts`), so its exact text formats come
only from its tool descriptions and schemas. The operator's Go bridge
(`agent-hub/bridge/{xlsx,docx,pdfdoc,markdown}`) implements the same tools with tests; its
behaviour is the spec, and its bugs are fixed, not copied.

Kept from the Go bridge: `sha256` on every read and `expected_sha256` on every write; exact
matching with a near-miss hint; refusing to overwrite an existing PDF unless asked; the
byte-lossless pretty and compact XML view of a Word file; the Excel edit that keeps every
other part, each overwritten cell's style, and drops `calcChain.xml`; operations applied in
order, each on the previous result; every source and image path checked against the grant.

Fixed, not copied:
- Excel: the sheet named inside a range was ignored; a sheet map wrote sheets in random order;
  `Sheet1` alone parsed as a cell; `<dimension>` was not updated; no column bound.
- PDF: a length of 1000 meant "the whole document"; characters outside Windows-1252 printed
  as `?`; title and author were missing.
- Word: a negative offset panicked; edits reached headers and footers the reader could not
  show; nothing checked the XML after a replace; the outline index skipped empty paragraphs.

Desktop Commander's `read_file` overloads `offset` (0 means the outline, 1 and up the XML),
and `write_pdf` sniffs whether `content` is a string or an array. The tools here take an
explicit `mode` and separate fields instead (the plan's schemas).
