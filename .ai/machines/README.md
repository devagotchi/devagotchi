# Machines

Desktop Commander is the yardstick: everything it does, through the person's own hub, on Windows, Linux and macOS.

There is no live plan here today: the earlier plans are done and archived, and the work left is
in [the POA&M](../poam.md) (rows 61 and 80 among them). A new plan starts when a row needs one,
from [the template](../process/patterns/plan-template.md).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: The person's machines and their tools: the broker, the link, joining, documents, root steps, workflows and the desktop inspector (Desktop Commander parity).

Governs: [`engine/hub/src/machines`](../../engine/hub/src/machines), [`engine/hub/src/workflows`](../../engine/hub/src/workflows), [`engine/hub/src/catalog`](../../engine/hub/src/catalog), [`engine/machine-engine`](../../engine/machine-engine), [`engine/documents`](../../engine/documents), [`platform/ipc`](../../platform/ipc), [`runtime/link`](../../runtime/link), [`runtime/root-helper`](../../runtime/root-helper), [`apps/desktop`](../../apps/desktop), [`config`](../../config), `ui/src/routes/(app)/machines`.

## Decisions

- None recorded in this category yet.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0028: Regions, servers and cells are data the operator enters, and every server joins as a machine](../deployment/decisions/0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md): accepted. Regions, servers and cells are data the operator enters in Cloud Admin, and every server joins the fleet as a machine.
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.

## Research

- [Desktop Commander user evidence and Devagotchi requirements](research/2026-10-17-desktop-commander-user-evidence.md): research, active, updated 2026-11-29
- [Desktop Commander (wonderwhy-er/DesktopCommanderMCP) — evidence-backed teardown](research/2026-11-03-desktop-commander-teardown.md): research, active, updated 2026-11-03
- [Desktop Commander parity](research/2026-12-05-desktop-commander-gaps.md): research, active, updated 2026-12-05

## Patterns

- [Documents: one format, three verbs, the same folders every time](patterns/documents.md)
- [Pattern: the machine link](patterns/link.md)
- [Pattern: a machine capability, end to end](patterns/machine-capability.md)
- [DG-RETRY-1: the broker's retry lifecycle](patterns/retry-lifecycle.md)

## Archive

- [archive/](archive/README.md): 13 files. Done, superseded and stale documents, kept as history; read one only when a live document points there.

<!-- bebop:generated end -->

## Decided in plans, not yet as a decision record

- [AGENTS.md](../../AGENTS.md), Implementation: the broker owns execution and the hub coordination; unsafe code only in the platform backends.
- [The operator rules](../operator-rules.md), "What is being built" 3 and 4: Desktop Commander's capabilities are one spoke of the hub; one binary wraps the sub-processes.
