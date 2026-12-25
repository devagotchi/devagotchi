---
status: accepted
categories: [every]
decides: Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.
date: 2026-12-24
---

# ADR 0035: Every document stays in its category and says its state; nothing is archived

## Context and problem statement

ADR 0009 (accepted 2026-12-21) moved done, superseded and stale documents out of the agents'
default reading into an archive, and ADR 0034 made `archive` a kind of every category. On
2026-12-24, at main 6275e216, 103 documents sat in `.ai/*/archive/` (47 marked `done`, 29
`superseded`, 12 `stale`): AgenticFF 32, product 14, machines 13, deployment 8, identity 7, ops 6,
UI 6, commercial 4, engine 4, clients 3, process 3, site 2, security 1. Running code cited 22 of
them as its plan or spec (the kernel, root steps, diagnostics, machine updates among them) and
live plans, patterns, decisions and `docs/` cited 25. They were filed as history while the product
is still built to them.

The archive was a reading of the operator's 2026-12-21 instruction to organize `.ai` and prevent
rot, not his words. His words, 2026-12-24: "why is it in archives when you where told to have them
organized by taxonomy first under .ai and then notes with clear self describing standardized
patterns that are proven platform industry aligned. Plumbing that is proven we do not need to go
crazy re-inventing but work with it and just adapt for our implementation"; and the same day,
"nothing should of been assumed legacy as it was suppose to all be one true platform service we
are offering". He asks for the operator's notes organized "based on the layer,
classification/taxonomy/prvonenance".

This record changes ADR 0009 points 5 and 8, ADR 0025 points 1 and 7, and ADR 0034's `archive`
kind; each gains `amended-by: "0035"` and an amendment heading.

## Decision drivers

- The operator's words above: taxonomy first, then notes as self-describing patterns; nothing is
  legacy.
- Proven practice, adapted rather than invented: the projects that keep decision documents longest
  keep them in place.
- ADR 0009's aim stays: what an agent reads first is current.
- A reader can tell where every fact came from (provenance).

## Decision

1. **There is no archive.** Every document lives in `.ai/<category>/<kind>/` for good. The
   `archive` kind leaves `.ai/taxonomy.toml`, and bebop refuses an `archive/` folder under `.ai/`.
   (Accepted, the operator's words of 2026-12-24.)
2. **A document's state is its front matter's `status`,** as a PEP's `Status:`, a KEP's `status`
   and an ADR's status are. Decisions keep MADR's five. Plans: `proposed`, `active`,
   `implemented`, `superseded`, `withdrawn`. Research: `active`, `superseded`. A replaced document
   names its successor in `superseded-by:`, and the successor names it in `supersedes:` (PEP 1's
   `Superseded-By` and `Replaces`). (Proposed, for the operator to confirm or reverse.)
3. **Each of the 103 goes back to its category, read whole first.** It is read, never sorted by a
   search for words, and a `superseded`, `stale` or `done` mark is a claim to check, not a fact.
   For each document the reader says what it promised (each capability, feature, screen and piece
   of code), what replaced it, named by path, and where each promise stands now, checked in the
   code: built (with the file or test), carried into the replacement, or not carried. A promise not
   carried becomes a POA&M row; it is never dropped by a move. The operator hears what each
   document was superseded with (his words, 2026-12-24: "anything considered superseeded or stale
   need to be actually read not just blind tool grabbing and i need to hear what you superseded
   with"). Then what code is still built to becomes its category's plan (`implemented` or
   `active`), or its rules move into the category's pattern; an audit or design history becomes
   dated research; a `stale` one becomes `active` if it still holds, else `superseded` by what
   replaced it or `withdrawn` with the reason. Nothing is deleted. (The reading and the report:
   accepted, his words; the placement: proposed.)
4. **A note is folded into its category's live document.** A fact about how code is written today
   moves into that category's pattern, a choice into a decision, a step into a plan, each with a
   line naming its source and date; the note itself then says `superseded-by:` that document.
   (Proposed.)
5. **Provenance is front matter.** Every plan, pattern and research note lists in `sources:` what
   its content came from: the operator's words with their date, a transcript's date, the documents
   folded into it. A decision keeps its *Context* and *Sources* sections for this. (Proposed.)
6. **What an agent reads first stays current by status, not by folder.** The cards and skills list
   `proposed`, `active` and `implemented` documents; `superseded` and `withdrawn` ones are listed
   apart and read when a live document points to them. `docs.live-not-on-archive` becomes "a live
   document does not lean on a superseded one". (Proposed.)

## Considered options

1. **Keep the archive, and move the 22 still cited back out.** The least work, but the archive
   stays a folder of "legacy" the operator rejected, and the next document to finish moves there
   again.
2. **Status in place (chosen).** PEP 1 keeps every PEP in one repository with a `Status:` header
   (Draft to Final, Superseded, Withdrawn) and links a superseded one to its successor; Kubernetes
   keeps every KEP in its SIG's folder with a `status` (provisional to implemented, replaced,
   withdrawn) and keeps a rejected one "around as a historical document"; Rust keeps every accepted
   RFC in `text/`; Nygard keeps a superseded ADR "around, but mark it as superseded". None has an
   archive folder.
3. **Delete what is done, leave its history to git.** Loses the operator's notes from the tree a
   reader and an AI search, and the provenance with them.

## Consequences

- Good: no note is filed as legacy; a document's place says what it is about, its status says
  where it stands, and its sources say where it came from.
- Good: the code that cites 22 archived documents, and the live documents that cite 25, point into
  their categories again.
- Bad: 103 moves and the front matter of each, and the links that point to them, in one pass per
  category; bebop's rules change with them.
- The cards, the skills (POA&M 266) and `docs/map.md` group documents by status.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `docs.taxonomy`: no `archive/` folder under `.ai/` | changed | point 1 |
| `docs.front-matter`: each kind's statuses, `superseded-by` and `supersedes` resolve, `sources` present | changed | points 2, 5 |
| `docs.live-not-on-superseded` (was `docs.live-not-on-archive`) | changed | point 6 |
| `docs.cards-current`: cards and skills list documents by status | changed | point 6 |
| `docs.links-resolve`: every link to a moved document follows it | exists | point 3 |

## The work it creates

Proposed as POA&M items:

- bebop: the taxonomy without `archive`, the statuses per kind, `sources`, the renamed rule, the
  cards and skills by status.
- The 103 documents returned to their categories, one category at a time, each read whole, its
  notes folded per point 4, its links followed.

## For the operator to decide

1. The statuses of plans and research (point 2). Recommended: as written.
2. Whether a folded note stays as `superseded` research (recommended, so nothing is lost from the
   tree) or leaves the tree for git's history.
3. The field name for provenance. Recommended: `sources:`.

## Accepted with

The operator's words of 2026-12-24, quoted in the context, accept point 1: no archive; documents
organized by taxonomy, then notes as self-describing standardized patterns; nothing assumed legacy.
His words later that day accept point 3's reading and report: every superseded or stale document
read, and what replaced it told to him. Points 2, 4, 5 and 6, and point 3's placement, are
proposed, for the operator to confirm or reverse.

## Sources

Read 2026-12-24:

- PEP 1, statuses and `Superseded-By`/`Replaces`: https://peps.python.org/pep-0001/
- Rust RFCs, accepted RFCs in `text/`, amendments: https://github.com/rust-lang/rfcs
- KEP process, `status`, `replaces`, `superseded-by`, rejected KEPs kept:
  https://github.com/kubernetes/enhancements/blob/master/keps/sig-architecture/0000-kep-process/README.md
- MADR, status in front matter: https://adr.github.io/madr/
- Nygard, a superseded record kept and marked:
  https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions

## Amendment, 2026-12-25: the documents are back in their categories

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined
clearly". The `archive` kind left the taxonomy and all 103 documents went back to their categories, each
by the verdict of [the reading of 2026-12-24](../research/2026-12-24-what-the-archived-documents-promised.md),
not by its old mark: 39 plans are `implemented`, 13 plans marked done, stale or superseded are open work and
so `active`, 8 finished readings are current research, one plan waits on his ruling (`proposed`), and
42 documents are `superseded`. Point 2's statuses are in use from today, enforced pending his word; points 4 to 6 are as
they were. What the notes had decided and no record held is ADRs 0037 to 0045.
