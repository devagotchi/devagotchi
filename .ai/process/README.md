# Process

Who reads what, in which order: [ADR 0025](decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md) point 8. The operator's own rules hold over every file: [operator-rules.md](../operator-rules.md).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: How the work is done: the lifecycle, delivery, capture, the agents' adapters and skills, where documents live and the work order's rules.

Governs: [`AGENTS.md`](../../AGENTS.md), [`CLAUDE.md`](../../CLAUDE.md), [`.claude`](../../.claude), [`.agents/skills`](../../.agents/skills).

## Decisions

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.
- [ADR 0038: Work goes straight to main, organized before it is compiled, and checked by hand until there is a product](decisions/0038-work-goes-straight-to-main-organized-before-compiled-and-checked-by-hand-until-there-is-a-product.md): accepted. Work goes straight to `main` the same day; it is organized before it is compiled; and no CI runs until the operator says there is a real product, so the checks are run by hand and reported.

Recorded in other categories, and governing this one too:

- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word); the code grouped by service, ADR 0034's categories, by the amendment of 2026-12-25.
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0037: Two product repositories, one scaffold, and a workspace with one working checkout](../engine/decisions/0037-two-product-repositories-one-scaffold-and-a-workspace-with-one-working-checkout.md): accepted. Two product repositories and one scaffold, `apps/`, `services/`, `platform/` and `devtool/`; the screens and the site foldered by who uses them; and a workspace with one working checkout, its clones for reading and its runtime apart.
- [ADR 0040: A business value is an input in Cloud Admin, never a file or a question](../ops/decisions/0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md): accepted. A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.

## Plans

- [AI development contracts and local session capture](plans/ai-development-capture.md): plan, implemented, updated 2026-12-25
- [Make alpha = pre-release obvious, and undo the tagged-release default](plans/alpha-stage-obvious.md): plan, implemented, updated 2026-12-25

## Research

- [Cross-project AI engineering data standard: research and implementation roadmap](research/2026-11-10-cross-project-training-standard.md): research, proposed, updated 2026-12-21
- [Documentation map](research/2026-11-19-documentation-map.md): research, superseded, updated 2026-12-25
- [What the 103 archived documents promised, and where each promise stands](research/2026-12-24-what-the-archived-documents-promised.md): research, active, updated 2026-12-25

## Patterns

- [DG-ADAPTER-1: harness capability matrix](patterns/adapters.md)
- [DG-CAPTURE-1: private capture and evidence](patterns/capture.md)
- [Pattern: a decision record](patterns/decision-record.md)
- [DG-LIFECYCLE-1: lifecycle contract](patterns/lifecycle.md)
- [plan-template.md](patterns/plan-template.md)
- [DG-DELIVERY-1: plan, implement, verify, deliver](patterns/workflow.md)

## Contracts

- [capture-event.schema.json](contracts/capture-event.schema.json): data
- [evaluations.json](contracts/evaluations.json): data

<!-- bebop:generated end -->
