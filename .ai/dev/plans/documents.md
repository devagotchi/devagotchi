# Documents on a machine: PDF, Excel and Word (P10 and the documents part of D3)

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-11-30: F5, Desktop Commander parity, as the first solo
  release. The documents gap is the largest one left ([parity](../../docs/desktop-commander-parity.md)).
- PR: not_created
- Branch / baseline: `increment-314/documents-pattern` from main `b2ddef1`
- Objective: an AI reads, writes and edits PDF, Excel and Word files on a connected machine,
  through the broker and its grants, with nothing downloaded at run time.
- Non-goals: OCR; converting between formats through outside programs (LibreOffice, pandoc;
  write-pdf.md §10 keeps a slot for them later); legacy `.doc`; macros; anything in the UI
  beyond what a document job's answer needs.
- Canonical architecture: [the documents pattern](../../patterns/documents.md); PDF detail in
  [write-pdf.md](write-pdf.md), whose revision 2 this plan builds.

## Decisions

- **The pattern first** (operator, 2026-11-30): the golden pattern, the lexicon and this plan
  land before any document code, so every format is built the same way.
- **One crate, `engine/documents`,** for all three formats: bytes in, bytes out, no machine
  policy (pattern D2). The broker owns paths, grants and writes.
- **Every job runs in the render child** (`devagotchi render`), with a deadline and a memory
  cap (pattern D3).
- **PDF:** write-pdf.md revision 2, approved by the operator on 2026-11-30, with the fonts
  included in the package: Typst linked in, `lopdf` for page edits, `hayro` for reading.
- **Excel:** `calamine` reads (xlsx, xlsm, xls, ods); `rust_xlsxwriter` writes;
  `umya-spreadsheet` edits a range in place. Each crate passes `cargo deny` before it lands.
- **Word:** `docx-rs` writes from the same markdown model as PDF; reading and editing go
  through the document's XML (`quick-xml` over `zip`), the way Desktop Commander's DOCX edit
  mode does.
- **Behaviour spec, not code:** the operator's Go bridge's xlsx and docx handling says what
  the tools must do; it is ported by behaviour, not translated line by line.
- **Fonts:** the font pack of write-pdf.md §5, in every release archive, installer and image.
  A font from the operator's own collection joins the pack only with its license file and an
  allowed license (pattern D8).

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| DOC0 | The documents pattern, the lexicon (`.ai/lexicon.yaml`) and this plan | none | `ai_lexicon` test green; patterns index lists pattern 14 | in progress |
| DOC1 | `engine/documents` crate skeleton (the format folders, `limits/`, `fonts/`), `devagotchi render` child with deadline and memory cap, the font pack staged into releases, the `fonts.json` license test, `deny.toml` entries | DOC0 | a render job past its deadline refuses with `render_timeout` and the broker answers the next call; release archive lists `share/devagotchi/fonts/fonts.json` | pending |
| DOC2 | PDF: `read_pdf`, `write_pdf`, `edit_pdf` | DOC1 | round-trip, bound and damage tests per verb; probes on Linux and Windows | pending |
| DOC3 | Excel: `read_xlsx`, `write_xlsx`, `edit_xlsx` | DOC1 | the same three tests per verb; a range edit keeps the other cells and formulas | pending |
| DOC4 | Word: `read_docx`, `write_docx`, `edit_docx` | DOC1 | the same three tests per verb; an edit keeps styles it did not touch | pending |
| DOC5 | The nine tools on both surfaces (local and hub), the served-tool test, the plugin's machines skill, the parity doc's rows | DOC2 to DOC4 | served-tool test lists the nine; parity rows say done with receipts | pending |

## Risks

- **Size:** the PDF engine adds about 10 MB to the download (write-pdf.md §4). Approved.
- **Hostile files:** zip bombs and deep nesting; held by pattern D3 (the child) and D4 (bounds
  before trust), each with a test.
- **Font licenses:** a large personal collection mixes licenses; only allowed licenses ship,
  held by the `fonts.json` test, never by review alone.

## Verification receipts

None yet.

## Delivery

DOC0: implementation in progress on `increment-314/documents-pattern`.
