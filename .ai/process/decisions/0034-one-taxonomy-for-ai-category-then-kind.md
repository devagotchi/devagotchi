---
status: accepted
categories: [every]
decides: Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
date: 2026-12-23
amended-by: "0035"
---

# ADR 0034: One taxonomy for `.ai/`: category first, then kind

Status: accepted on 2026-12-23 only for the principle the operator's own words state, quoted
under "Why": one taxonomy for `.ai/`, organized, nested and grouped by the product's major parts,
with standard, self-describing names and links that resolve. Points 1 to 9, and "What it
replaces", are proposed, enforced pending his word. Every choice made in writing it is listed
under "Chosen for the operator to confirm or reverse"; none of them is his decision until he says so. The files were
moved into this shape the same day, on his request. ADRs 0009, 0021 and 0025 keep their words;
their front matter says `amended-by: "0034"` and their `decides` lines say the amendment is
pending.

## Why

The operator, 2026-12-23, earlier in the day: "deployment, ops, site, should have folders under
the .ai ADR and then be clean organized links to the idividual ADRs that proprely first list all
scattered notes and docs in the codebase".

Later the same day, in his capitals, a repeated profanity left out: "I SAID .AI FOLDER I SAID THE
ARCHITECTURE SHOULD BE ORGANIZED TAXONOPMY LINKS STANDARDIZED NAMING SELF DESCRIBING HAVE ALL THE
MAJOR CATEGORIES COVERED AND GETTING THE PLUMBING STANDARDIZED ASND REAL WORLD PATTERNS THAT ARE
BORING AND PREDICTABLE TAXONOMY ALIGNED AND NESTED AND GROUPED ...".

Later still, restating what he wants: "the organizing of my ADRs and having them all properly
normalized in naming and patterns boring predictable and taxonomy aligned in properly created
nested folders, we want architecture.md properly linking with concise information for AI".

On 2026-12-23, before the move:
- the decisions were 32 files: 26 in `.ai/decisions/` and 6 in `.ai/decisions/deployment/`;
- the plans and research were in 14 areas named after code folders (`hub-identity`,
  `machine-engine`), and the archive in 21 more such folders (35 folders, 26 names);
- the patterns were one flat folder;
- 20 plans and specs were still in `docs/`.

[The inventory of that day](../../inventory.md) lists every one. Nothing said which part of the
product a document belonged to, so a reader had to know the code to find the plan.

## What it replaces (proposed, enforced pending his word)

Only these points, and only the parts named. In the points that stand, "area" now reads
"category" and "area card" reads "category card".
- **ADR 0009**:
  - point 2 in part: the decision log's folder (`.ai/decisions/`) and its key `areas`, now
    `categories`; its rule that an accepted decision is not edited is replaced by point 9 below,
    which writes down how the records were in fact changed;
  - point 3 (plans by area);
  - point 4 (the front-matter keys `area` and `kind`, now `category` and `type`, and their
    values, now the types of point 5);
  - point 5 (`.ai/archive/<area>/`);
  - point 6 in part (`.ai/patterns/` as one folder; the patterns now sit in each category);
  - point 7 in part (the instruction files route to the category card, not the area);
  - point 8 (the area cards).
- **ADR 0021**:
  - point 6 in part: a front door's line names its category's card, not an area card;
  - point 8 (an area card at `.ai/areas/hub-<domain>/README.md` for each domain): a domain's
    folder is named in its category's `code` instead (point 2 below).
- **ADR 0025**:
  - point 1: the homes in its table for decisions, patterns, plans and the archive, and the
    "Changes" cells of the decision ("never once accepted") and of the archive ("not edited"),
    which point 9 replaces;
  - point 2 in part: a boundary's router names its category card, not its area card;
  - point 3, whole: a card for every folder and every category, not one per domain or crate;
  - point 4 in part: a decision that governs every category says `categories: [every]`, and the
    cards are generated from `categories`;
  - point 5 in part: a plan in `docs/` moves to its category, not "to its area", and what stays
    says `type: reference`;
  - points 8 (step 4) and 9 in part: the categories block of `.ai/README.md`, not its areas.

## Decision

1. **One shape: `.ai/<category>/<kind>/<document>`.** It is written once, as data, in
   [taxonomy.toml](../../taxonomy.toml). bebop reads the categories, the kinds, the code units and
   the domain template from that file, and its code names none of them.
2. **A category is one of the product's major parts**, so that all of them are covered. Proposed,
   enforced pending his word, the list: product, site, deployment, ops, identity, commercial,
   engine, machines, clients, connections, ui, agenticff, testing, security and process. Each
   names the code it governs (its `code` list). Every code folder that the taxonomy's `units`
   match (each hub domain, each crate, `ui`, `deploy`, `plugins`, `tests` and the other root
   folders it lists) belongs to one category, or is split among the categories that name folders
   inside it, as `ui` is among the categories whose screens it holds. So a domain's code and its
   documents share one name: `apps/hub/src/commercial/tenancy/` is `.ai/commercial/`. A new hub domain's
   folder is added to its category's `code` in the commit that makes it; until then
   `docs.taxonomy` refuses it. ("Category" here is the taxonomy's word. ADR 0021 point 3 calls a
   domain "the major category" of its sub-domains: that is the code's nesting, not this.)
3. **A kind is one of the same sub-folders in every category** (proposed, enforced pending his
   word), and a category holds only the kinds it has documents of:
   - `decisions/`: the ADRs, numbered once across all categories;
   - `plans/`: proposed or active work;
   - `research/`: what was found, dated `YYYY-MM-DD-<subject>.md`;
   - `patterns/`: how this kind of code or work is done today, as prose;
   - `contracts/`: data that code or a check reads (schemas, evaluation sets, the domain template);
   - `archive/`: what is done, superseded or stale; nested folders are allowed.
4. **Names are kebab-case.** A decision is `NNNN-<what-was-decided>.md`. A research note carries
   its date in its name; any other new document does not. An archived document keeps the name it
   had, a date included. One category does not hold two files of one name in different kinds.
5. **Front matter routes** (proposed, enforced pending his word). A plan, research note or
   archived file says its `category`, its `type` (plan, work-order, decision, research, history,
   process, reference), its `status` and `updated`, and `superseded-by` when one replaces it. A
   decision says its `status`, `categories` and `decides`; `date` (records 0001 to 0008 carry
   none, and no rule asks for it); and, where they apply, `amended` (the date of an amendment
   written into it), `amended-by` (a later record that changes it in part), `superseded-by` and
   `supersedes`. Front matter, and the targets of a document's links, follow the files when they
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
   `.ai/` or `docs/` path a file mentions exists (`docs.mentions-resolve`). Left out of that check
   (proposed, enforced pending his word): the changelog, the inventory, every decision record,
   and each category's archive and research, as records of their date. Their link targets were
   still moved with the files, and their path mentions were moved too where they named this
   repository's own moved files; what is left in them may name a path as it was. What the check
   covers and still fails is on a shrink-only baseline, each group with its reason: migrations,
   recorded manifests, other repositories' paths, test data, and files another branch in flight
   changes.
9. **How a dated record changes** (proposed, enforced pending his word), as the records were in
   fact changed:
   - an accepted decision is changed by a new record that supersedes or amends it, or by an
     amendment written into it under its own dated heading, as ADRs 0001, 0003, 0011 and 0020 were
     (0020 also says `amended:` in its front matter);
   - a private name (a machine, a server, a local path, a private repository) may be replaced by a
     generic word in any dated record (a decision, an archived record, research, a recorded
     manifest, the changelog), with a dated note saying so, and nothing it decided or recorded
     changed; this was done on 2026-12-23 in accepted ADRs 0007 and 0012, the proposed 0008, and
     the archived records the inventory lists;
   - nothing else in a dated record changes. The names stay in the git history up to the
     redaction; whether to rewrite the history is the operator's call.

## Chosen for the operator to confirm or reverse

None of these is his decision until he says so; each is enforced meanwhile, and each may be
reversed:

1. Category first, then kind; the fifteen categories of point 2, `testing` and `security` among
   them.
2. Six kinds, `contracts` among them for data, so that `patterns/` holds only prose.
3. The front-matter keys `category`, `categories` and `type`, in place of `area`, `areas` and
   `kind`, so that one word names one idea.
4. A code unit split among categories where categories name folders inside it (`ui`, the hub
   crate), rather than one owner for each whole folder.
5. The dated records left out of the mentions check (point 8), and the baseline for what other
   branches own.
6. The way a dated record changes, the redaction of private names included (point 9).
7. The points of ADRs 0009, 0021 and 0025 listed under "What it replaces".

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

## What `taxonomy.toml` holds

- `root` (`.ai`), `files` (what sits directly in it), `own_shape` (`rules`), `template` (the domain
  template `bebop new domain` copies) and `verbatim` (other folders kept as they are), `every` (the
  word for every category) and `units` (the code folders that each belong to a category).
- Each kind: `folder`, `title`, `holds`, its `statuses`, the `types` its documents may say, and
  whether it is `numbered` (decisions), `dated` (research), `keeps_dates` and `nested` (archive).
- Each category: `name`, `title`, `holds` (what it keeps, and what a neighbouring category keeps)
  and `code`.

## Considered options

- **Kinds first, categories second** (`.ai/decisions/<category>/`, `.ai/plans/<category>/`). It
  keeps the decision log in one folder, but a reader working on one part of the product opens five
  trees. Not chosen: the reader's question is "what governs this code", answered by one folder.
  The operator's first message of the day ("deployment, ops, site, should have folders under the
  .ai ADR") reads, if anything, as this option; category first was chosen for him to confirm.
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
the in-place amendments of ADRs 0001, 0003, 0011 and 0020, [the inventory](../../inventory.md), and
[taxonomy.toml](../../taxonomy.toml).

## Amendment, 2026-12-24: nothing is archived

Amended by [ADR 0035](0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md), on the operator's words of 2026-12-24, "why is it in archives when you where told to have them organized by taxonomy first under .ai and then notes with clear self describing standardized patterns that are proven platform industry aligned": the `archive` kind leaves the taxonomy. A category's kinds are its decisions, plans, research, patterns and contracts, and a document's state is its `status`, never its folder.
