# Clients

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: How AI clients and people reach the hub: the MCP surfaces, the client catalog, the plugins and notifications.

Governs: [`apps/hub/src/clients`](../../apps/hub/src/clients), [`services/clients`](../../services/clients), [`.claude-plugin`](../../.claude-plugin), [`.codex`](../../.codex), [`.agents/plugins`](../../.agents/plugins), `apps/web/src/routes/(space)/notify`.

## Decisions

- [ADR 0036: The plugin carries the UI, and lightweight signals trigger it locally](decisions/0036-the-plugin-carries-the-ui-and-lightweight-signals-trigger-it-locally.md): accepted. The plugin carries ColdLight and every view on the person's machine; the hub, the AI, hooks and local code send typed signals that name what to show and carry its data, never the UI itself.
- [ADR 0044: Plugins for AI clients and plugins for Devagotchi are two kinds, and the hub gives its own address](decisions/0044-plugins-for-ai-clients-and-plugins-for-devagotchi-are-two-kinds-and-the-hub-gives-its-address.md): accepted. There are plugins for AI clients and plugins for Devagotchi itself; one client plugin serves both editions, and the hub tells it which it is and where to connect.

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

- [Connectors: every major AI client, from one catalog](plans/connectors-plan.md): plan, implemented, updated 2026-12-25
- [B4: the rest of the hub MCP surface follows its pattern](plans/hub-mcp-surface-b4.md): plan, implemented, updated 2026-12-25
- [Mail is one native domain: every sender through it, SMTP built in, every big sender's API, and Settings › Email](plans/mail.md): plan, active, updated 2026-12-23
- [Devagotchi as a plugin for Claude, Codex and Grok](plans/plugins.md): plan, active, updated 2026-12-22
- [Token economy: every answer worth its tokens (ROTI)](plans/token-economy.md): plan, implemented, updated 2026-12-25

## Research

- [Which AI clients can show a live view from an MCP server, and how (read 2026-12-23)](research/2026-12-23-ai-clients-and-live-views.md): research, active, updated 2026-12-23
- [What AI assistants decline or ask about in deployment work, and how the deploy run meets it (read 2026-12-23)](research/2026-12-23-ai-deployment-guardrails.md): research, active, updated 2026-12-23

## Patterns

- [Pattern: a connector is data](patterns/connectors.md)
- [Pattern: an MCP tool is a typed, audited, self-describing call](patterns/mcp-tools.md)

<!-- bebop:generated end -->
