# Engine

How code is written here starts with [the shared rules](patterns/shared-rules.md) and [layout](patterns/layout.md).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: The shared plumbing: layers and domains, configuration, data, typed contracts, the event stream, the kernel and the devtools that hold the code to its shape.

Governs: [`engine/hub/src/api`](../../engine/hub/src/api), [`engine/hub/src/cli`](../../engine/hub/src/cli), [`engine/hub/src/config`](../../engine/hub/src/config), [`engine/hub/src/database`](../../engine/hub/src/database), [`engine/hub/src/events`](../../engine/hub/src/events), [`engine/hub/src/kernel`](../../engine/hub/src/kernel), [`engine/hub/src/store`](../../engine/hub/src/store), [`engine/hub/src/tests`](../../engine/hub/src/tests), [`engine/kernel`](../../engine/kernel), [`platform/contracts`](../../platform/contracts), [`platform/store`](../../platform/store), [`devtool`](../../devtool), [`schemas`](../../schemas).

## Decisions

- [ADR 0004: an optional cache, Dragonfly by default, off unless configured](decisions/0004-optional-cache-dragonfly.md): accepted. An optional cache, Dragonfly by default, is off unless configured and is never the record.
- [ADR 0008: One account, one list of its sessions, one stream of what happened: every surface a view](decisions/0008-one-account-one-session-list-one-event-stream.md): proposed. One account has one list of its sessions and one stream of what happened, and every surface is a view of them.
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.

## Plans

- [The authoring framework: one canonical shape, checked, scaffolded and mapped](plans/authoring-framework.md): plan, active, updated 2026-12-21
- [Devagotchi performance and workstation experience specification](plans/performance-and-experience.md): plan, proposed, updated 2026-10-17
- [One account, one list of its sessions, one stream of what happened](plans/sessions-and-events.md): plan, active, updated 2026-12-15

## Research

- [Organization audit, 2026-12-22 (main at bbfa7ab4)](research/2026-12-22-organization-audit.md): research, active, updated 2026-12-22

## Patterns

- [Pattern: a typed API, from Rust to the dumb UI](patterns/api.md)
- [Pattern: one boundary, one home](patterns/layout.md)
- [Pattern: persistence (Postgres through `devagotchi-store`)](patterns/persistence.md)
- [Shared rules, and the index of every pattern](patterns/shared-rules.md)

## Contracts

- [domain-template/](contracts/domain-template/README.md): a folder of 9 files

## Archive

- [archive/](archive/README.md): 4 files. Done, superseded and stale documents, kept as history; read one only when a live document points there.

<!-- bebop:generated end -->
