# Clients

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: How AI clients and people reach the hub: the MCP surfaces, the client catalog, the plugins and notifications.

Governs: [`engine/hub/src/mcp`](../../engine/hub/src/mcp), [`engine/hub/src/client_catalog`](../../engine/hub/src/client_catalog), [`engine/hub/src/notify`](../../engine/hub/src/notify), [`engine/connectors`](../../engine/connectors), [`interfaces/mcp`](../../interfaces/mcp), [`plugins`](../../plugins), [`.claude-plugin`](../../.claude-plugin), [`.codex`](../../.codex), [`.agents/plugins`](../../.agents/plugins), `ui/src/routes/(app)/notify`.

## Decisions

- [ADR 0036: The plugin carries the UI, and lightweight signals trigger it locally](decisions/0036-the-plugin-carries-the-ui-and-lightweight-signals-trigger-it-locally.md): accepted. The plugin carries ColdLight and every view on the person's machine; the hub, the AI, hooks and local code send typed signals that name what to show and carry its data, never the UI itself.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.

## Plans

- [Mail is one native domain: every sender through it, SMTP built in, every big sender's API, and Settings › Email](plans/mail.md): plan, active, updated 2026-12-23
- [Devagotchi as a plugin for Claude, Codex and Grok](plans/plugins.md): plan, active, updated 2026-12-22

## Research

- [Which AI clients can show a live view from an MCP server, and how (read 2026-12-23)](research/2026-12-23-ai-clients-and-live-views.md): research, active, updated 2026-12-23
- [What AI assistants decline or ask about in deployment work, and how the deploy run meets it (read 2026-12-23)](research/2026-12-23-ai-deployment-guardrails.md): research, active, updated 2026-12-23

## Patterns

- [Pattern: a connector is data](patterns/connectors.md)
- [Pattern: an MCP tool is a typed, audited, self-describing call](patterns/mcp-tools.md)

## Archive

- [archive/](archive/README.md): 3 files. Done, superseded and stale documents, kept as history; read one only when a live document points there.

<!-- bebop:generated end -->

## Decided in plans, not yet as a decision record

- [Plugins](plans/plugins.md), "Risks and approved decisions": two kinds of plugin, the plugin's local copy, the marketplaces.
- [Editions](../commercial/plans/editions.md), "How the plugin tells them apart".
