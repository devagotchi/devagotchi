# AgenticFF

AgenticFF is its own repository, pulled in as the `agenticff` submodule; its board contract is [docs/agent-board.md](../../docs/agent-board.md).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: The Agentic Factory Flow: the board agents share, tickets, notes, handoffs, approvals and what an AI asks of its person.

Governs: [`services/agenticff`](../../services/agenticff), [`apps/hub/src/agenticff`](../../apps/hub/src/agenticff), `apps/web/src/routes/(space)/agenticff`, `apps/web/src/routes/(space)/input`, `apps/web/src/routes/(space)/asks`.

## Decisions

- [ADR 0001: authoritative hosted boards in Postgres, analytics in ClickHouse](decisions/0001-hosted-board-postgres-and-clickhouse.md): accepted. Hosted boards are kept in Postgres, and their statistics in ClickHouse.
- [ADR 0002: bound-board offline cache and explicitly pending operations](decisions/0002-bound-board-offline-cache-and-queued-drafts.md): accepted. Offline, a bound board's reads are kept, and only discovery results, proposals, notes and drafts wait as pending until the hub accepts them; claims, leases, handoffs and completion never do.
- [ADR 0005: AgenticFF runs on Postgres everywhere, as a library, a binary or a container](decisions/0005-agenticff-postgres-everywhere.md): accepted. AgenticFF runs on Postgres everywhere, as a library, a binary or a container.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word); the code grouped by service, ADR 0034's categories, by the amendment of 2026-12-25.
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.
- [ADR 0037: Two product repositories, one scaffold, and a workspace with one working checkout](../engine/decisions/0037-two-product-repositories-one-scaffold-and-a-workspace-with-one-working-checkout.md): accepted. Two product repositories and one scaffold, `apps/`, `services/`, `platform/` and `devtool/`; the screens and the site foldered by who uses them; and a workspace with one working checkout, its clones for reading and its runtime apart.
- [ADR 0038: Work goes straight to main, organized before it is compiled, and checked by hand until there is a product](../process/decisions/0038-work-goes-straight-to-main-organized-before-compiled-and-checked-by-hand-until-there-is-a-product.md): accepted. Work goes straight to `main` the same day; it is organized before it is compiled; and no CI runs until the operator says there is a real product, so the checks are run by hand and reported.
- [ADR 0040: A business value is an input in Cloud Admin, never a file or a question](../ops/decisions/0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md): accepted. A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.

## Plans

- [Complete preserved-source absorption before the self-hosted prerelease](plans/absorb-preserved-sources.md): work-order, superseded, updated 2026-12-25
- [AgenticFF benchmark plan](plans/agenticff-benchmark-plan.md): plan, active, updated 2026-12-25
- [AgenticFF as its own crate, on your Postgres and your ClickHouse](plans/agenticff-crate.md): plan, active, updated 2026-12-25
- [Plan: AgenticFF as an AI factory board — boundary, hooks, importers, UI](plans/agenticff-factory-board-plan.md): plan, superseded, updated 2026-12-25
- [Agentic Factory Flow: the visual factory, and one set of actions the person and any AI share](plans/agenticff-factory-flow.md): plan, active, updated 2026-12-19
- [AgenticFF as a software factory](plans/agenticff-factory.md): plan, active, updated 2026-12-25
- [AgenticFF issue lifecycle and WardenMesh product plan](plans/agenticff-issue-lifecycle-and-wardenmesh-plan.md): plan, active, updated 2026-12-25
- [AgenticFF in one place](plans/agenticff-module.md): plan, superseded, updated 2026-12-25
- [B3: AgenticFF board operations follow their pattern](plans/board-operations-b3.md): plan, implemented, updated 2026-12-25
- [Notes that reach who they are for, and landing search basics](plans/notes-that-reach-them.md): plan, implemented, updated 2026-12-25
- [Spec P2: tickets tied to machine, project + repo, environment, agent + session](plans/spec-ticket-anchors.md): plan, implemented, updated 2026-12-25
- [Devagotchi task graphs, mesh, and public contracts](plans/task-graph-and-mesh-contract.md): plan, proposed, updated 2026-12-25

## Research

- [The preserved AgenticFF design and implementation coverage](research/2026-10-24-preserved-design-coverage.md): research, active, updated 2026-12-25
- [A01 source comparison and authored changes](research/2026-11-20-absorption-a01-review.md): research, superseded, updated 2026-12-25
- [A02 source comparison and authored changes](research/2026-11-20-absorption-a02-review.md): research, superseded, updated 2026-12-25
- [A03 CLI retry implementation handoff](research/2026-11-20-absorption-a03-cli-retries.md): research, superseded, updated 2026-12-25
- [A03 HTTP source mapping and authoring](research/2026-11-20-absorption-a03-http.md): research, superseded, updated 2026-12-25
- [A03 mutation receipts and surface comparison](research/2026-11-20-absorption-a03-review.md): research, superseded, updated 2026-12-25
- [Preserved-source execution instructions](research/2026-11-20-absorption-implementation.md): research, superseded, updated 2026-12-25
- [2026-11-20-october-audit-history.md](research/2026-11-20-october-audit-history.md): research, active, updated 2026-12-25
- [Restore board configuration from the oldest October source](research/2026-11-20-october-board-configuration.md): research, active, updated 2026-12-25
- [Restore registered API-key agents from the oldest AgenticFF source](research/2026-11-20-october-registered-agents.md): research, superseded, updated 2026-12-25
- [Restore shared-workflow browser management](research/2026-11-20-october-shared-workflows.md): research, active, updated 2026-12-25
- [October baseline: restore task search across the app, MCP and CLI](research/2026-11-20-october-task-search.md): research, active, updated 2026-12-25
- [Task selection and reaper source comparison](research/2026-11-21-absorption-a01-selection.md): research, superseded, updated 2026-12-25
- [Aggregate configuration source mapping](research/2026-11-21-absorption-a03-aggregate.md): research, superseded, updated 2026-12-25
- [Workflow and board configuration adapter review](research/2026-11-21-absorption-a03-configuration.md): research, superseded, updated 2026-12-25
- [Principal administration source review](research/2026-11-21-absorption-a03-principals.md): research, superseded, updated 2026-12-25
- [Project lifecycle source comparison](research/2026-11-21-absorption-a03-projects.md): research, superseded, updated 2026-12-25
- [Machine access execution detail](research/2026-11-21-absorption-a04-access.md): research, superseded, updated 2026-12-25
- [Catalog execution detail](research/2026-11-21-absorption-a05-catalog.md): research, superseded, updated 2026-12-25
- [Branch execution detail, 2026-11-21](research/2026-11-21-absorption-branch-execution.md): research, superseded, updated 2026-12-25
- [Preserved-source inventory](research/2026-12-04-preserved-source-inventory.md): research, superseded, updated 2026-12-25

## Patterns

- [Pattern: a board operation](patterns/board-operations.md)

## Contracts

- [absorption/](contracts/absorption/README.md): a folder of 10 files

<!-- bebop:generated end -->
