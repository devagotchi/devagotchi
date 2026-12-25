---
status: active
category: engine
type: plan
updated: 2026-12-21
---

# The authoring framework: one canonical shape, checked, scaffolded and mapped

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-12-09: "those caps should be properly authored so they
  ensure that files are properly getting authored to establish proper dev boring predictable
  patterns files and folders and canonical naming to establish an internal framework and
  development path for extending code and repeating patterns for mind mapping".
- PR: not_created
- Branch / baseline: `increment-368/authoring-framework` from `main` at `31c20e21`
- Objective: one canonical shape for a domain (its folder, its files, what each holds, its
  names), written once and used three ways: **checked** (bebop rules that say what a file must
  be, not only how big it may grow), **scaffolded** (a new domain or endpoint starts in the
  shape, so extending the code is a path, not a guess) and **mapped** (a generated map of every
  domain, its files, endpoints, tools, tables and pages, that a person or an AI reads first).
- Non-goals: moving code to the shape here (each domain's own pull request does that, program
  step 7, with its baselines going to zero); rules for the UI (`apps/web/`, bebop B4, later).

## Where it stands (main, `31c20e21`)

[layout.md](../patterns/layout.md) writes the shape down in nine rules (0 to 8), and
[api.md](../patterns/api.md) the typed API. bebop holds some of them; the rest are only
written:

| Layout rule | What it says | Held by | Open violations |
|---|---|---|---|
| 0 | the top level is the layers | `naming.layer-folders` | 1 |
| 1 | a crate per boundary | nothing | |
| 2 | a folder per domain, one home | `layout.module-home` | 18 |
| 3 | tests sit with their domain | `layout.tests-with-their-domain` | 30 |
| 4 | the crate's top level is wiring only | nothing | |
| 5 | re-exports only at a domain's front door | nothing | |
| 6 | a file holds at most 500 lines | `layout.file-size-cap` | 40 |
| 7 | the front door says *Owns*, *Serves*, *Settings*, *Depends on* | nothing | 15 of the hub's 26 folders lack a section |
| 8 | tables carry their domain's prefix | a test (free-edition R0), not bebop | |
| N5 | a domain holds only its role files | `naming.domain-role-files` | 260: machines 75, agenticff 40, identity 36, site 21, config 15, tenancy 13, mcp 13, catalog 12, the rest under 10 |
| api.md | wire types in `model.rs`, endpoints declared in `http.rs` and listed in `api::domains()` | the API tests, partly | |

A cap says a file is too big after it grew; nothing says what a new file is for before it is
written. So the shape drifts and is fixed after the fact.

## The framework

1. **The template: the shape, once, as files.** `.ai/engine/contracts/domain-template/` holds a domain
   as a new one starts: `mod.rs` (the front door with its four sections), `model.rs`,
   `store.rs`, `service.rs`, `http.rs` (`ENDPOINTS` and `routes()`), `mcp.rs`, `cli.rs`,
   `web/mod.rs`, `tests/mod.rs`, each with the one paragraph that says what goes in it and what
   never does. Every other use reads this folder, so the shape has one source.
2. **Checked: rules that say what a file is.** New bebop rules, each with its examples and a
   shrink-only baseline of today's violations:
   - `shape.front-door` (rule 7): every domain's `mod.rs` docs carry *Owns*, *Serves*,
     *Settings*, *Depends on*, in that order; a wiring folder (`serve`, `cli`, `api`, `store`,
     `web`) says *Wires* instead.
   - `shape.tests-per-subject` (rules 3 and 6): a domain's tests are `tests/`, a file per
     subject; a single `tests.rs` is for a domain with one subject.
   - `shape.typed-api` (api.md): a domain with `http.rs` declares `ENDPOINTS`, and
     `api::domains()` and api-codegen list it.
   - `naming.table-prefix` (rule 8): the existing test becomes a rule, so every shape check is
     in one place with one report.
   - `shape.top-level-wiring` and `shape.front-door-exports` (rules 4 and 5).
   bebop needs one new engine for these, `required_text` (a file in scope holds these texts, in
   this order), beside `forbidden_text` (#365).
3. **Scaffolded: the path for extending.** `bebop new domain <name> --prefix <table_prefix>`
   writes the template into `apps/hub/src/<name>/`, adds its `mod` line, its table prefix to
   layout rule 8, and its line in the map; `bebop new endpoint <domain> <verb_noun>` adds the
   `Endpoint` constant, its handler, its route and its wire types in the right files, and its
   line in api-codegen's registry. What a new piece of code is, and where it goes, is then
   decided by the tool, the same way every time.
4. **Mapped: one place to see the whole.** `bebop map` writes `docs/map.md` from the tree:
   each domain, its front door's first line, its role files, its endpoints (read from
   `ENDPOINTS`), its MCP tools, its tables (by prefix), its pages, its plan, and its open
   baseline entries. CI checks it is current (`bebop map --check`), as it checks the UI's API
   client. Each category's card links the domains it governs to their documents
   ([the taxonomy](../../taxonomy.toml)).
5. **The ratchets reach zero, domain by domain.** Each domain's pull request in program step 7
   takes its own baseline entries to zero; the map shows each domain's count, so what is left
   is visible where the domain is described.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| F1 | The template folder (`.ai/engine/contracts/domain-template/`); the engine `required_text`; `shape.front-door`, proposed, with its examples and its seeded baseline | none | `bebop rule test shape.front-door`: bad flagged, good clean; the baseline lists the 9 domains without all four sections, and no wiring folder | done: #369 (PR), landed with #372 |
| F1b | The four sections written for those 9 domains (agenticff, client_catalog, config, kernel, knowledge, login, offers, site, workflows), each true of its code, and the baseline tightened to zero; then the operator's word to enforce the rule | F1 | an empty baseline | done: #370 (PR), landed with #372: all nine written, `workflows`' logic moved to `service.rs` so its `mod.rs` is a front door; the baseline is empty. Enforcing the rule waits on the operator |
| F2 | `bebop map` and `docs/map.md`, with `--check` in CI | F1 | the map lists every domain with its files, endpoints, tools, tables, pages and counts | done: #371 (PR), landed with #372: `bebop map [--check]`, `devtool/bebop/src/map/`, `docs/map.md`, held current by `the_map_is_current` |
| F3 | `bebop new domain <name> --prefix <p>`: the template's files, the `mod` line, the prefix in rule 8 and its test, the map | F1, F2 | a scaffolded test domain builds, passes bebop and appears in the map | done: #372 |
| F3b | `bebop new endpoint <domain> <verb_noun>`: the `Endpoint` constant, its handler and route, its wire type, `api::domains()` and api-codegen's registry | F3 | a scaffolded endpoint builds, its generated client is current, its `Ai::Later` names a plan row | done (increment 374, absorbed 2026-12-13): a probe domain's GET and POST built, passed the API's tests, generated its client and `--check`, passed bebop and the map; pageless domains are now mounted from `web/http.rs`, so `web/routes.rs` drops to 619 lines |
| F4 | `shape.tests-per-subject`, `shape.typed-api`, `shape.typed-api-listed`, `naming.table-prefix`, all proposed; the engines `listed_in` and `table_prefix` | F1 | each rule's examples; baselines of today's violations | done, all four proposed (increment 374, absorbed 2026-12-13): the 15 rules' examples pass; baselines: `shape.tests-per-subject` 11 (the hub's top-level `tests.rs`), the other three none. The migrations' reader gives the 96 tables a migrated schema holds, no more and no fewer (migration 0007's renaming loop read too); `[check.prefixes]` is now the one list of prefixes, which the Postgres test and `bebop new domain` read and write; the map reads the same three migration folders. Enforcing each waits on the operator |
| F5 | `shape.top-level-wiring`, `shape.front-door-exports` | F4 | the same | pending |
| F6 | The docs rules ([ADR 0009](../../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md), point 8): `docs.front-matter`, `docs.decision-records`, `docs.links-resolve`, `docs.area-cards-current` (errors) and `docs.live-not-on-archive` (a warning); the engines `front_matter`, `decision_records`, `links_resolve`, `area_cards_current` and `no_links_into`; the `warning` severity; `bebop map` writes the area cards' blocks and `.ai/README.md`'s | F2 | each rule's examples; the tree keeps the four errors with no baseline; the generated cards are byte for byte the ones committed with ADR 0009 | done, enforced on ADR 0009's point 8 (not yet on the operator's own word, unlike the rules above; 2026-12-21): 12 live plans still link into the archive (the warning) |

## Risks and approved decisions

- **Every rule is the operator's to approve** (bebop's own process). Each new rule lands as
  `status = "proposed"`, which reports but never fails a check, and is enforced only on the
  operator's word.
- New rules start with a baseline of today's violations, so nothing has to move before it can
  merge; the baselines only shrink.

## Verification receipts

Recorded in each pull request.

## Delivery

Implementation: the plan (#368, merged as `b6101dcd`); F1, F1b, F2 and F3 (#369, #370, #371,
#372, landed together by #372 with their commits kept, 2026-12-10, so the stack took one CI run
after main moved). F3b and F4 are built on `increment-373/new-endpoint` and
`increment-374/shape-rules`, not pushed: the operator put the commercial cloud first
(2026-12-10). Validation: per PR; CI is the full gate. Main: the plan; F1 to F3 when #372 merges.
**DELIVERY INCOMPLETE: F3b, F4 and F5 NOT PUSHED / NOT MERGED TO MAIN**
