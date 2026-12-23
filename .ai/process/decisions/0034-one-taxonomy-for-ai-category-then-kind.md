---
status: accepted
categories: [every]
decides: Every document in `.ai/` lives at `.ai/<category>/<kind>/`, with the categories, kinds and code units written once as data in `.ai/taxonomy.toml`, which bebop reads.
date: 2026-12-23
---

# ADR 0034: One taxonomy for `.ai/`: category first, then kind

Status: accepted on 2026-12-23, under the operator's standing rule of 2026-12-22 ("we are in
pre-release just build it if its wrong we fix it but most of it appeared correct"), with the
choices listed under "Accepted with"; each may be reversed. The files were moved into this shape
the same day, on his instruction (quoted under "Why"). ADRs 0009, 0021 and 0025 keep their words;
their front matter says `amended-by: "0034"`, and the points this record replaces are listed
below.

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
  `machine-engine`), and the archive in 21 more such folders (35 folders, 26 names);
- the patterns were one flat folder;
- 20 plans and specs were still in `docs/`.

[The inventory of that day](../../inventory.md) lists every one. Nothing said which part of the
product a document belonged to, so a reader had to know the code to find the plan.

## What it replaces

Only these points, and only the parts named; every other point of these decisions stands.
- **ADR 0009**:
  - point 2 in part: the decision log's folder (`.ai/decisions/`) and its key `areas`, now
    `categories`; its rule that an accepted decision is not edited stands, with the one
    exception of point 9 below;
  - point 3 (plans by area);
  - point 4 (the front-matter keys `area` and `kind`, now `category` and `type`);
  - point 5 (`.ai/archive/<area>/`);
  - point 6 in part (`.ai/patterns/` as one folder; the patterns now sit in each category);
  - point 8 (the area cards).
- **ADR 0021**:
  - point 6 in part: a front door's line names its category's card, not an area card;
  - point 8 (an area card at `.ai/areas/hub-<domain>/README.md` for each domain): a domain's
    folder is named in its category's `code` instead (point 2 below).
- **ADR 0025**:
  - point 1 (the homes in its table for decisions, patterns, plans and the archive);
  - point 3, whole: a card for every folder and every category, not one per domain or crate;
  - point 4 in part: a decision that governs every category says `categories: [every]`, and the
    cards are generated from `categories`;
  - point 5 in part: a plan in `docs/` moves to its category, not "to its area", and what stays
    says `type: reference`.

## Decision

1. **One shape: `.ai/<category>/<kind>/<document>`.** It is written once, as data, in
   [taxonomy.toml](../../taxonomy.toml). bebop reads the categories, the kinds, the code units and
   the domain template from that file, and its code names none of them.
2. **A category is one of the product's major parts**: product, site, deployment, ops, identity,
   commercial, engine, machines, clients, connections, ui, agenticff, testing, security and
   process. Each names the code it governs (its `code` list). Every code folder that the
   taxonomy's `units` match (each hub domain, each crate, `ui`, `deploy`, `plugins`, `tests` and
   the other root folders it lists) belongs to one category, or is split among the categories that
   name folders inside it, as `ui` is among the categories whose screens it holds. So a domain's
   code and its documents share one name: `engine/hub/src/tenancy/` is `.ai/commercial/`. A new
   hub domain's folder is added to its category's `code` in the commit that makes it; until then
   `docs.taxonomy` refuses it. ("Category" here is the taxonomy's word. ADR 0021 point 3 calls a
   domain "the major category" of its sub-domains: that is the code's nesting, not this.)
3. **A kind is one of the same sub-folders in every category**, and a category holds only the
   kinds it has documents of:
   - `decisions/`: the ADRs, numbered once across all categories, with `status`, `categories`
     (category names, or `every`) and the one sentence each `decides`;
   - `plans/`: proposed or active work;
   - `research/`: what was found, dated `YYYY-MM-DD-<subject>.md`;
   - `patterns/`: how this kind of code or work is done today, as prose;
   - `contracts/`: data that code or a check reads (schemas, evaluation sets, the domain template);
   - `archive/`: what is done, superseded or stale; nested folders are allowed.
4. **Names are kebab-case.** A decision is `NNNN-<what-was-decided>.md`. A research note carries
   its date in its name; any other new document does not. An archived document keeps the name it
   had, a date included. One category does not hold two files of one name in different kinds.
5. **Front matter routes.** A plan, research note or archived file says its `category`, its
   `type` (plan, work-order, decision, research, history, process, reference), its `status` and
   `updated`, and `superseded-by` when one replaces it. A decision says its `status`,
   `categories`, `decides` and `date`, and `amended-by` or `superseded-by` when a later one
   changes it. Front matter, and the targets of a document's links, follow the files when they
   move, in an accepted decision too.
6. **Every folder has a card**, `README.md`, whose lists `bebop map` generates. A category's card
   says what it holds, links the code it governs, and lists its decisions (and those of other
   categories that govern it), plans, research, patterns, contracts and the way into its
   archive. A sub-folder's card lists every file in it. `.ai/README.md` lists the categories and
   every decision by number: the one decision log.
7. **Directly in `.ai/` sit only** the router, the work order, the inventory, the taxonomy, the
   lexicon, the operator rules and the project file. `.ai/rules/` keeps its own shape (one folder
   per rule).
8. **A path written out to a document is checked.** Links in `.ai/` and `docs/` resolve, and every
   `.ai/` or `docs/` path a file mentions exists (`docs.mentions-resolve`). Left out of that check,
   because each keeps the words of its date: the changelog, the inventory, every decision record,
   and each category's archive and research. What the check covers and still fails is on a
   shrink-only baseline, each group with its reason: migrations, recorded manifests, other
   repositories' paths, test data, and files another branch in flight changes.
9. **The one edit an accepted record takes** is a dated redaction of a private name (a machine, a
   server, a local path, a private repository), replaced by a generic word and noted at the
   record's foot, with nothing decided changed. Any other change is a new record.

## What `taxonomy.toml` holds

- `root` (`.ai`), `files` (what sits directly in it), `own_shape` (`rules`), `template` (the domain
  template `bebop new domain` copies) and `verbatim` (other folders kept as they are), `every` (the
  word for every category) and `units` (the code folders that each belong to a category).
- Each kind: `folder`, `title`, `holds`, its `statuses`, the `types` its documents may say, and
  whether it is `numbered` (decisions), `dated` (research), `keeps_dates` and `nested` (archive).
- Each category: `name`, `title`, `holds` (what it keeps, and what a neighbouring category keeps)
  and `code`.

## Accepted with

The choices taken under the operator's standing rule; each may be reversed:

1. Category first, then kind; the fifteen categories of point 2, `testing` and `security` among
   them.
2. Six kinds, `contracts` among them for data, so that `patterns/` holds only prose.
3. The front-matter keys `category`, `categories` and `type`, in place of `area`, `areas` and
   `kind`, so that one word names one idea.
4. A code unit split among categories where categories name folders inside it (`ui`, the hub
   crate), rather than one owner for each whole folder.
5. The dated records left out of the mentions check (point 8), and the baseline for what other
   branches own.
6. The redaction of private names in accepted records (point 9), done on 2026-12-23 in ADRs 0007,
   0008 and 0012.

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
- **Folders named after code folders** (ADR 0009's areas): 35 folders under 26 names, many holding
  one file, none naming a part of the product a person knows. Replaced.
- **A category per hub domain** (26, and growing): the domains change with the code. The
  categories are the product's parts, and each names its domains as data.

## Confirmation

| Rule | Holds |
|---|---|
| `docs.taxonomy` (new) | points 1 to 4 and 7: every document in its place, every folder with its card, every code unit in a category, every path a category names present |
| `docs.cards-current` (was `docs.area-cards-current`) | point 6 |
| `docs.decision-records` (version 2) | point 3's decisions and point 5: one numbering, `status`, `categories`, `decides` |
| `docs.front-matter` (version 2) | point 5: `category`, `type`, `status`, `updated` |
| `docs.live-not-on-archive` (version 2) | a live document does not lean on any category's `archive/` |
| `docs.links-resolve` (now `docs/` too), `docs.mentions-resolve` (new) | point 8 |

## Sources

Read 2026-12-23: [ADR 0009](0009-plans-decisions-and-agent-context-live-in-ai-by-area.md),
[ADR 0021](../../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md),
[ADR 0025](0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md),
[ADR 0027](../../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md)
(the standing rule, as it recorded it), [the inventory](../../inventory.md), and
[taxonomy.toml](../../taxonomy.toml).
