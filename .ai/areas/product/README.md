# The product: editions, launch, roadmap

The area card for `product`: what it governs and where its plans and decisions are. Read it before changing the code it governs; keep it short.

Governs: `docs/product.md`, `engine/hub/site/`.

<!-- bebop:generated begin: the lists below come from each document's front matter; do not edit them by hand -->

## Live

- [The chat space: each customer's people and their AIs, frontier and local, in channels the service provides and channels they make](chat-space.md): plan, proposed, updated 2026-12-22
- [The cloud edition: a private repository with this one as a submodule](cloud-edition.md): plan, active, updated 2026-12-22
- [Devagotchi as a commercial product: the whole list](commercial-launch.md): work-order, active, updated 2026-12-22
- [Editions: what is core and what is cloud](editions.md): decision, active, updated 2026-12-22
- [Gates inventory, 2026-12-22: who may, what is on and what the plan includes, screen by screen and endpoint by endpoint](gates-inventory-2026-12-22.md): research, active, updated 2026-12-22
- [Organization audit, 2026-12-22 (main at bbfa7ab4)](organization-audit-2026-12-22.md): research, active, updated 2026-12-22
- [Plans recovered, 2026-12-22: every plan the operator stated, and where each lives now](plans-recovered-2026-12-22.md): research, active, updated 2026-12-22
- [The program: one structure, the operator's code absorbed into it, then the UI](program.md): work-order, active, updated 2026-12-04
- [Roadmap: the platform by domain, across its three builds](roadmap.md): work-order, active, updated 2026-12-12
- [Vision playback: your product, its people and the order to finish it, for you to correct](vision-playback.md): plan, proposed, updated 2026-12-22

## Decisions

- [ADR 0007: Devagotchi core and enterprise, two repositories in the devagotchi organisation, Shippin as the host](../../decisions/0007-core-and-enterprise-boundary.md): accepted
- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../../decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted
- [ADR 0010: devagotchi.com follows `main` while the release channels are built, and the operator chooses its channel from Cloud Admin](../../decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md): accepted
- [ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name](../../decisions/0011-paths-are-the-boundaries-names-are-aliases.md): accepted
- [ADR 0020: The built-in account returns, beside the person's own master account](../../decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md): accepted
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../../decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../../decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../../decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../../decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../../decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted
- [ADR 0027: Who may, what is on, what the plan includes, and what we learn](../../decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md): accepted

## Archive

Done, superseded and stale documents: [archive/product](../../archive/product/). Read one only when a live document points there.

<!-- bebop:generated end -->
