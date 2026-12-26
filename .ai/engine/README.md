# Engine

How code is written here starts with [the shared rules](patterns/shared-rules.md) and [layout](patterns/layout.md).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: The shared plumbing: layers and domains, configuration, data, typed contracts, the event stream, the kernel and the devtools that hold the code to its shape.

Governs: [`apps/hub/src/engine`](../../apps/hub/src/engine), [`apps/hub/src/tests`](../../apps/hub/src/tests), [`platform/kernel`](../../platform/kernel), [`platform/contracts`](../../platform/contracts), [`platform/store`](../../platform/store), [`devtool`](../../devtool).

## Decisions

- [ADR 0004: an optional cache, Dragonfly by default, off unless configured](decisions/0004-optional-cache-dragonfly.md): accepted. An optional cache, Dragonfly by default, is off unless configured and is never the record.
- [ADR 0008: One account, one list of its sessions, one stream of what happened: every surface a view](decisions/0008-one-account-one-session-list-one-event-stream.md): proposed. One account has one list of its sessions and one stream of what happened, and every surface is a view of them.
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word); the code grouped by service, ADR 0034's categories, by the amendment of 2026-12-25.
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0037: Two product repositories, one scaffold, and a workspace with one working checkout](decisions/0037-two-product-repositories-one-scaffold-and-a-workspace-with-one-working-checkout.md): accepted. Two product repositories and one scaffold, `apps/`, `services/`, `platform/` and `devtool/`; the screens and the site foldered by who uses them; and a workspace with one working checkout, its clones for reading and its runtime apart.
- [ADR 0046: A capability is a module, declared in its own front door](decisions/0046-a-capability-is-a-module-declared-in-its-own-front-door.md): accepted. A capability of the hub is a module that declares itself once in its own front door; the hub plugs in what it declares and names nothing inside it; and staff see every module, its health and its switch on one page.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.
- [ADR 0038: Work goes straight to main, organized before it is compiled, and checked by hand until there is a product](../process/decisions/0038-work-goes-straight-to-main-organized-before-compiled-and-checked-by-hand-until-there-is-a-product.md): accepted. Work goes straight to `main` the same day; it is organized before it is compiled; and no CI runs until the operator says there is a real product, so the checks are run by hand and reported.
- [ADR 0039: A provider is data, permissions live in Postgres, and telemetry is OpenTelemetry](../ops/decisions/0039-a-provider-is-data-permissions-live-in-postgres-and-telemetry-is-opentelemetry.md): accepted. A provider is one file of data and a connected one is a row; permissions are `domain:action`, checked in Rust and in Postgres; and telemetry is OpenTelemetry, off until an endpoint is set.
- [ADR 0040: A business value is an input in Cloud Admin, never a file or a question](../ops/decisions/0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md): accepted. A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.
- [ADR 0045: One wrapper binary, a hub with spokes, and the broker alone runs commands](../machines/decisions/0045-one-wrapper-binary-a-hub-with-spokes-and-the-broker-alone-runs-commands.md): accepted. One binary wraps and supervises the product's processes; the hub coordinates and its capabilities are spokes; and only the broker on a machine runs commands there.

## Plans

- [The authoring framework: one canonical shape, checked, scaffolded and mapped](plans/authoring-framework.md): plan, active, updated 2026-12-21
- [The kernel: Devagotchi's AI code in one crate, with a working lexicon and dictionary](plans/kernel.md): plan, implemented, updated 2026-12-25
- [Devagotchi performance and workstation experience specification](plans/performance-and-experience.md): plan, proposed, updated 2026-10-17
- [The rewrite: every major area on its golden pattern](plans/rewrite.md): work-order, superseded, updated 2026-12-25
- [One account, one list of its sessions, one stream of what happened](plans/sessions-and-events.md): plan, active, updated 2026-12-15
- [Structure cleanup: one boundary, one home, one test convention](plans/structure-cleanup.md): plan, superseded, updated 2026-12-25

## Research

- [Structure cleanup: the file-by-file map](research/2026-11-16-structure-cleanup-map.md): research, superseded, updated 2026-12-25
- [Organization audit, 2026-12-22 (main at bbfa7ab4)](research/2026-12-22-organization-audit.md): research, active, updated 2026-12-22

## Patterns

- [Pattern: a typed API, from Rust to the dumb UI](patterns/api.md)
- [Pattern: one boundary, one home](patterns/layout.md)
- [Pattern: persistence (Postgres through `devagotchi-store`)](patterns/persistence.md)
- [Shared rules, and the index of every pattern](patterns/shared-rules.md)

## Contracts

- [domain-template/](contracts/domain-template/README.md): a folder of 9 files

<!-- bebop:generated end -->
