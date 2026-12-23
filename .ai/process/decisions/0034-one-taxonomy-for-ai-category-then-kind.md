---
status: proposed
categories: [every]
decides: Every document in `.ai/` lives at `.ai/<category>/<kind>/`, with the categories, kinds and code units written once as data in `.ai/taxonomy.toml`, which bebop reads.
date: 2026-12-23
---

# ADR 0034: One taxonomy for `.ai/`: category first, then kind

Status: proposed on 2026-12-23, for the operator to accept or change. The files were moved into
this shape on the same day, on his instruction (quoted under "Why"); this record says what the
shape is and which points of earlier decisions it replaces, so that nothing accepted is reopened
by editing it. Until he accepts it, ADRs 0009, 0021 and 0025 keep their words, and their front
matter says `amended-by: "0034 (proposed)"`.

## Why

The operator, 2026-12-23: "deployment, ops, site, should have folders under the .ai ADR and then
be clean organized links to the individual ADRs that properly first list all scattered notes and
docs in the codebase"; then: "I said .ai folder ... the architecture should be organized taxonomy
links standardized naming self describing ... have all the major categories covered and getting
the plumbing standardized and real world patterns that are boring and predictable taxonomy
aligned and nested and grouped".

On 2026-12-23, before the move:
- the decisions were 32 files: 26 in `.ai/decisions/` and 6 in `.ai/decisions/deployment/`;
- the plans and research were in 14 areas named after code folders (`hub-identity`,
  `machine-engine`), and the archive in 21 more such areas;
- the patterns were one flat folder;
- 20 plans and specs were still in `docs/`.

[The inventory of that day](../../inventory.md) lists every one. Nothing said which part of the
product a document belonged to, so a reader had to know the code to find the plan.

## What it replaces

Only these points; every other point of these decisions stands.
- **ADR 0009** point 2 (the decision log's folder), point 3 (plans by area), point 4 (the
  front-matter keys `area` and `kind`), point 5 (`.ai/archive/<area>/`), point 6
  (`.ai/patterns/` as one folder) and point 8 (the area cards).
- **ADR 0021** point 8 (an area card at `.ai/areas/hub-<domain>/README.md` for each domain).
- **ADR 0025** point 1 (the homes in its table for decisions, patterns, plans and the archive),
  point 3 (the card's path), and point 5 (a `docs/` plan moves "to its area"; `kind: reference`).

## Decision

1. **One shape: `.ai/<category>/<kind>/<document>`.** It is written once, as data, in
   [taxonomy.toml](../../taxonomy.toml). bebop reads the categories, the kinds and the code units
   from that file, and its code names none of them.
2. **A category is one of the product's major parts**: product, site, deployment, ops, identity,
   commercial, engine, machines, clients, connections, ui, agenticff, testing, security and
   process. Each names the code it governs (its `code` list). Every code folder that the
   taxonomy's `units` match (each hub domain, each crate, `ui`, `deploy`, `plugins`, `tests` and
   the other root folders it lists) belongs to exactly one category. So a domain's code and its
   documents share one name: `engine/hub/src/tenancy/` is `.ai/commercial/`.
3. **A kind is one of the same sub-folders in every category**, and a category holds only the
   kinds it has documents of:
   - `decisions/`: the ADRs, numbered once across all categories, with `status`, `categories`
     (category names, or `every`) and the one sentence each `decides`;
   - `plans/`: proposed or active work;
   - `research/`: what was found, dated `YYYY-MM-DD-<subject>.md`;
   - `patterns/`: how this kind of code or work is done today, as prose;
   - `contracts/`: data that code or a check reads (schemas, evaluation sets, templates);
   - `archive/`: what is done, superseded or stale; nested folders are allowed, and dated names
     are kept.
4. **Names are kebab-case.** Only research, and archived research, carries a date in its name. A
   decision is `NNNN-<what-was-decided>.md`. One category does not hold two files of one name in
   different kinds.
5. **Front matter routes.** A plan, research note or archived file says its `category`, its
   `type` (plan, work-order, research, history, process, reference), its `status` and `updated`.
   A decision says its `status`, `categories`, `decides` and `date`. Front matter, and the targets
   of a document's links, follow the files when they move, in an accepted decision too; an
   accepted decision's words do not change (ADR 0009 point 2 stands).
6. **Every folder has a card**, `README.md`, whose lists `bebop map` generates. A category's card
   says what it holds, links the code it governs, and lists its decisions (and those of other
   categories that govern it), plans, research, patterns, contracts and the way into its
   archive. A sub-folder's card lists every file in it. `.ai/README.md` lists the categories and
   every decision by number: the one decision log.
7. **Directly in `.ai/` sit only** the router, the work order, the inventory, the taxonomy, the
   lexicon, the operator rules and the project file. `.ai/rules/` keeps its own shape (one folder
   per rule).
8. **A path written out to a document is checked.** Links in `.ai/` and `docs/` resolve, and every
   `.ai/` or `docs/` path a file mentions exists. Only files whose words must not change (the
   changelog, accepted decisions, archived records, research) may keep a path as it was on their
   date; they are on a shrink-only baseline, each with its reason.

## The practices it follows

- **Diátaxis** sorts documentation by what each document is for (tutorials, how-to guides,
  reference, explanation) and keeps each kind apart. The kinds here are the same idea for a
  project's own documents: decisions and research explain, patterns guide, plans direct work,
  `docs/` is reference. https://diataxis.fr/
- **arc42** keeps architecture decisions and cross-cutting concepts as sections of their own,
  beside the building blocks they concern. https://arc42.org/overview
- **log4brains** keeps decision records per package of a monorepo, each beside its package, with
  one log over all of them. Here each category holds its decisions, and `.ai/README.md` is the one
  log. https://github.com/thomvaill/log4brains
- **MADR** names records `NNNN-<title>.md`, with their status in front matter.
  https://adr.github.io/madr/
- **A generated index checked in CI**, never a hand-kept one (ADR 0025 point 9).

## Considered options

- **Kinds first, categories second** (`.ai/decisions/<category>/`, `.ai/plans/<category>/`). It
  keeps the decision log in one folder, but a reader working on one part of the product opens five
  trees. Rejected: the reader's question is "what governs this code", answered by one folder.
- **Folders named after code folders** (ADR 0009's areas): 35 of them, many holding one file,
  none naming a part of the product a person knows. Replaced.
- **A category per hub domain** (26, and growing): the domains change with the code. The
  categories are the product's parts, and each names its domains as data.

## Confirmation

| Rule | Holds |
|---|---|
| `docs.taxonomy` (new) | points 1 to 4 and 7: every document in its place, every folder with its card, every code unit in one category, every path a category names present |
| `docs.cards-current` (was `docs.area-cards-current`) | point 6 |
| `docs.decision-records` (version 2) | point 3's decisions and point 5: one numbering, `status`, `categories`, `decides` |
| `docs.front-matter` (version 2) | point 5: `category`, `type`, `status`, `updated` |
| `docs.live-not-on-archive` (version 2) | a live document does not lean on any category's `archive/` |
| `docs.links-resolve` (now `docs/` too), `docs.mentions-resolve` (new) | point 8 |

## Sources

Read 2026-12-23: [ADR 0009](0009-plans-decisions-and-agent-context-live-in-ai-by-area.md),
[ADR 0021](../../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md),
[ADR 0025](0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md),
[the inventory](../../inventory.md), and [taxonomy.toml](../../taxonomy.toml).
