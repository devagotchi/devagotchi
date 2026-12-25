---
status: active
category: engine
type: research
updated: 2026-12-22
---

# Organization audit, 2026-12-22 (main at bbfa7ab4)

The operator, 2026-12-22: "audit the existing code as i guarantee shit is not getting nested/organized
properly at all ... normalized naming that establishes clear patterns, folders and files that are
boring and predictable". A read-only audit against `.ai/engine/patterns/layout.md`, the bebop rules and
ADRs 0007, 0009 and 0011. Counts are from `find`/`grep`/`wc` on that tree and the bebop baselines.

## Verdict

The written rules and the rule engine (bebop) are good; the code half follows them, and the checks
let it pass without following them: bebop does not look inside `web/` or `tests/`, any folder with
a `mod.rs` passes as a sub-domain, the UI structure check U21 describes does not exist, and the
renames agreed on 2026-11-25 (program.md §5 step 6) were never done while new names kept arriving.
There is no single source of truth for the UI: four UIs with four style sources.

## Findings, by impact

1. **Four UIs, four style sources.** Rust-rendered pages in `engine/hub/src/**/web/` (27,490 lines
   non-test, 100+ routes: `/app/*`, `/admin/*`, `/operator/*`, `/orgs/*`, `/approvals*`, `/account`,
   `/claim`, `/device`, `/go/*`) with their own CSS/JS (`web/hub.css`, `site/web/landing/landing.css`,
   `web/assets/*.js`, `agenticff/web/*.css`, `web/style/primitives.css`, 2,441 lines) and tokens
   (`engine/hub/site/default/tokens.json`, flat, not DTCG); ColdLight in `ui/`; `apps/website`
   (Next.js, its own tokens); the MCP chat cards (`engine/hub/src/mcp/apps/{card.css,*.html}`). The
   same screen often exists twice (approvals at `/approvals` in Rust and `/agenticff/approvals` in
   Svelte; machines only in Rust). Breaks ui.md U1. Target: one UI (`ui/`); each Rust page deleted when
   its Svelte route ships, frozen on a baseline until then; tokens only from `ui/src/coldlight/tokens/`,
   the site's and the cards' generated from them; `apps/website` archived.
2. **Inside `ui/`, ColdLight is not the source of truth.** Pages hold 3,519 lines of CSS in their own
   `<style>`; ColdLight 3,520. Repeated local classes drift (`.note` 17x, `.muted` 14x, `.actions`
   14x, `.link` 13x, `.intro` 12x, `.help` 12x); 228 hand-written flex/grid; no layout or text
   primitives; two app shells in routes (`(app)/AppNav.svelte` 621 lines, `(cloud)/CloudNav.svelte`);
   nine page-local components that should be blocks (AheadOfTime, ApprovalCard, AsksList, AppGuide,
   Checklist, ConnectGuide, DevStatsDrawer, Health, DnsSteps). Recipes (U23) do not exist: no section
   recipe as data, `data-surface` once, no `data-hue`/`data-mode` set, **0 `backdrop-filter`** (no
   glass anywhere), 2 of 43 components with component tokens, no `templates/` (U5), motion split
   between `motion/springs.ts` and a size token file. Components plan D1/D2 libraries not installed.
   Target: tokens `primitive → semantic → composite → component → recipe`; primitives Stack, Cluster,
   Grid, Text, Heading; blocks Note, Facts, Steps, ActionBar, EmptyState, Skeleton, Toast; templates
   OverviewPage, ListPage, DetailPage, SettingsPage; `patterns/AppShell/`; a rule against `<style>` in
   `routes/` beyond layout through primitives.
3. **ADR 0007's boundary is going backwards.** `tenancy/` 19,285 lines and `offers/` 2,023 (21.3K vs
   11.8K counted on 2026-12-07); 129 files in 24 domains import `crate::tenancy`; Shippin/Nomen code in
   core (`config/shippin.rs`, `identity/nomen/`, `offers/nomen.rs`, `identity/connect/`,
   `deploy/shippin/`; 79 files name them); tenant-only pieces in identity and the core migration chain;
   tenant UI in core routes. Target: the private repo, slices M2b-M2h; a shrink-only bebop boundary
   baseline on `crate::tenancy` imports now, so the count cannot grow.
4. **One concept, several owners**: sessions (`identity/accounts/sessions`, `identity/web/sessions.rs`
   with its own table, `identity/security`, `events`, `mcp/hub.rs`); host names (`hosts`,
   `tenancy/hosts`, `config/hosts`, `dns`, `tenancy/address`, `identity/names`); mail
   (`notify/mail.rs` over the cap, `settings/web/mail*`, `identity/web/email.rs` re-exporting
   settings', `connections/email`, providers); signals (`notify/signals`, `notify/signal_sinks.rs`,
   `config/signals.rs`, `settings/web/sinks.rs`, `docs/signals*`); settings (`settings`, `config/live`,
   13 `config/<domain>.rs`, `identity/preferences`, more); roles (`authz`, `identity/accounts/roles`,
   `tenancy/orgs/*roles`, `tenancy/web/roles.rs`); profile (two); catalogs (five in the hub, two
   crates); analytics (`ops/{analytics,telemetry,warehouse,diagnostics}`, `config/telemetry`,
   `settings/web/analytics.rs`, `tenancy/web/analytics`, `site/analytics_copy.rs`); plans (four);
   approvals (three); machine tools over MCP split between `machines/` and `mcp/`, with two listing
   tools (`machines`, `machines_list`); sign-in (`login/` and `identity/`); words (`kernel`,
   `knowledge`); input (several). Breaks layout rule 2. Target: one domain per concept; others call its
   `service`.
5. **The role-file check has holes**: `web/` and `tests/` unchecked; role names used as sub-domain
   folders (`agenticff/http/`, `agenticff/mcp/`, `tenancy/service/`, `identity/cli/`,
   `tenancy/orgs/api/`); role-like files under other names (`stored.rs`, `schema.rs`, `routes.rs`,
   `mutations.rs`); SQL in 96 non-test files outside `store.rs` (19 `store.rs`); 71 of 164 `mod.rs` over
   200 lines; 63 of 103 sub-domain front doors lack the four sections; other crates unchecked.
6. **`machines/access/` flattens six-plus sub-domains** into 58 files (admission*, grant*, resume*,
   maintenance, reads, policies, decisions, requests, reaper, renewal, notifications, observation,
   runtime, current, terms; 27 `*_tests.rs`); `machines/` root has 9 non-role files; join templates
   (`.ps1`, `.sh`, `.yml`) inside the Rust tree; no `hub-machines` area card (26.8K lines).
7. **`identity/` is organized two ways at once** (157 files, 41.5K lines, 11 over the cap;
   `web/passkeys.rs` 1,039): storage under `accounts/<x>/`, APIs under `identity/<x>/`, pages under
   `web/<x>.rs`. Target: `identity/<sub>/{model,store,service,http}.rs` per concept; `login/` absorbed;
   roles to `authz`; tenants and names to the private repo.
8. **The agreed renames were never done** (program.md §5 step 6): `interfaces`→`interface`,
   `store`→`postgres-store`, `ipc`→`local-ipc`, `machine-engine`→`machine-broker`, `kernel`→`lexicon`,
   `connectors`→`client-catalog`, `runtime/devagotchi`→`supervisor`, `link`→`machine-link`; hub
   domains `ops`→`audit`+`analytics`, `notify`→`notifications`, `catalog`→`capability_catalog`,
   `serve`→`http_server`, `site`→`site_content`, `config`→`deploy_config`, `connections`→`connectors`,
   `mcp`→`mcp_server`, `store`→`database`, `tests`→`source_checks`, `web`→`web_shell`. Words with
   several meanings: connector, provider, grant. MCP tool names off N2; tables with other domains'
   prefixes; the prefix rule covers 16 of 26 domains.
9. **The hub's top level is not wiring only**: `extensions.rs` (485 lines, the ADR 0007 seam),
   `test_keys.rs`; whole crates glob re-exported (`agenticff/mod.rs`, `store/mod.rs`,
   `ops/warehouse/mod.rs`); 17 `pub use` outside `mod.rs`; AGENTS.md's "re-exported from lib.rs" for
   contracts contradicts layout rule 5.
10. **`config/` cuts across the domains** and `config/live` is a second home for settings beside
    `settings/` (both claim `hub_settings`). Target: each domain reads its own section; `config/` the
    loader only; `config/live` into `settings/`.
11. **UI routes do not mirror the engine's domains**: 10 of 32 page folders match U21; pages import
    each other and across groups; folder names are not domain names (`asks` and `input` both the input
    domain); 0 `[id]` detail routes, 0 per-domain settings pages; the U21 structure test does not exist.
12. **Rules contradict each other**: three test layouts in the hub (61 `tests.rs`, 45 `tests/`, 28
    `*_tests.rs`) with rules allowing and forbidding `tests.rs`; stale tables in layout.md and ui.md.
13. **Plans in two homes**: about 18 of 33 files in `docs/` are plans, specs or research (ADR 0009 puts
    them in `.ai/`); two superseded; AGENTS.md points at `docs/` plans; Desktop Commander in five
    places; October evidence at the top level (`.ai/product/research/2026-10-17-desktop-bridge-audit-and-foundation.md`, `audit/`,
    `verification/`); committed screenshots under `apps/desktop/qa-output/`.
14. **No ADR for the architecture**: none on layers and role files, the design system, the component
    library, the typed API and signal contracts, or tool naming; ADR 0008 still proposed; 17 of 26 hub
    domains have no area card.
15. **`tests/` is a flat dump** (56 scripts; fakes, fixtures and shell helpers mixed); codegen in two
    homes; schemas in three; `apps/turnkey-video` not in the layout table.

Lower impact: 18 module-home violations (machine-engine, interfaces/mcp, contracts, ipc); generic file
names (`current.rs`, `runtime.rs`, `records.rs`, `front.rs`, `kept.rs`, `soft.rs`; `domain.ts`,
`shell.ts`, `send.ts`); `site/*_copy.rs` holding other domains' words; migration names without their
domain; `ui/api/knowledge.ts` hand-written beside the generated one; `.ai/ui/patterns/hub-pages.md` still
live.

## Keep

`.ai/` under ADR 0009; bebop (rules as data, baselines, `map`, `new domain`); the 26 top-level front
doors; the newer domains built to the template (authz, connections, dns with its conformance suite,
events, hosts, input, knowledge, providers, updates); the typed API with codegen and one `call`; the
ColdLight component folder shape (43/43); the token pipeline (DTCG, OKLCH ramps, contrast in the
build, generated catalog); the 10 conforming page folders.

## Order of the fix

1. Close the holes in the checks first, each with a shrink-only baseline, so nothing drifts back:
   look inside `web/` and `tests/`; refuse role-named sub-domain folders; front door on every
   sub-domain and a `mod.rs` line cap; SQL only in `store.rs`; a boundary check on `crate::tenancy`;
   bebop UI rules (page-folder shape, no cross-page imports, no `<style>` in routes).
2. Program step 6, the renames, as one mechanical batch.
3. One UI: the design system as the single source (finding 2), the original ColdLight's visual
   language absorbed (see the UI audit and its ADRs), the Rust pages retired route by route.
4. One concept, one domain (findings 4, 6, 7, 10), domain by domain.
5. ADR 0007 M2: tenancy to the private repo.
