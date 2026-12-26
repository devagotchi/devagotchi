# Machines

Desktop Commander is the yardstick: everything it does, through the person's own hub, on Windows, Linux and macOS.

There is no live plan here today: the earlier plans are done and archived, and the work left is
in [the POA&M](../poam.md) (rows 61 and 80 among them). A new plan starts when a row needs one,
from [the template](../process/patterns/plan-template.md).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: The person's machines and their tools: the broker, the link, joining, documents, root steps, workflows and the desktop inspector (Desktop Commander parity).

Governs: [`apps/hub/src/machines`](../../apps/hub/src/machines), [`services/machines`](../../services/machines), [`apps/desktop`](../../apps/desktop), `apps/web/src/routes/(space)/machines`.

## Decisions

- [ADR 0045: One wrapper binary, a hub with spokes, and the broker alone runs commands](decisions/0045-one-wrapper-binary-a-hub-with-spokes-and-the-broker-alone-runs-commands.md): accepted. One binary wraps and supervises the product's processes; the hub coordinates and its capabilities are spokes; and only the broker on a machine runs commands there.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word); the code grouped by service, ADR 0034's categories, by the amendment of 2026-12-25.
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0028: Regions, servers and cells are data the operator enters, and every server joins as a machine](../deployment/decisions/0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md): accepted. Regions, servers and cells are data the operator enters in Cloud Admin, and every server joins the fleet as a machine.
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.
- [ADR 0037: Two product repositories, one scaffold, and a workspace with one working checkout](../engine/decisions/0037-two-product-repositories-one-scaffold-and-a-workspace-with-one-working-checkout.md): accepted. Two product repositories and one scaffold, `apps/`, `services/`, `platform/` and `devtool/`; the screens and the site foldered by who uses them; and a workspace with one working checkout, its clones for reading and its runtime apart.
- [ADR 0038: Work goes straight to main, organized before it is compiled, and checked by hand until there is a product](../process/decisions/0038-work-goes-straight-to-main-organized-before-compiled-and-checked-by-hand-until-there-is-a-product.md): accepted. Work goes straight to `main` the same day; it is organized before it is compiled; and no CI runs until the operator says there is a real product, so the checks are run by hand and reported.
- [ADR 0040: A business value is an input in Cloud Admin, never a file or a question](../ops/decisions/0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md): accepted. A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.

## Plans

- [AI sessions on your machines, from your phone](plans/ai-sessions.md): plan, active, updated 2026-12-25
- [Claude works on your own machine, as you](plans/claude-on-your-machine.md): plan, implemented, updated 2026-12-25
- [B1: Desktop Commander core follows its pattern](plans/desktop-commander-b1.md): plan, implemented, updated 2026-12-25
- [Desktop Commander parity: every capability working, traced, and better written](plans/desktop-commander-parity-plan.md): plan, implemented, updated 2026-12-25
- [Documents on a machine: PDF, Excel and Word (P10 and the documents part of D3)](plans/documents-plan.md): plan, implemented, updated 2026-12-25
- [A member that leaves the group does not hold settlement](plans/group-settlement.md): plan, implemented, updated 2026-12-25
- [B2: the machine link and join follow their pattern](plans/link-and-join-b2.md): plan, implemented, updated 2026-12-25
- [macOS machines: a Mac joins and works like a Linux or Windows machine](plans/macos.md): plan, implemented, updated 2026-12-25
- [Root steps: the AI asks, the person approves with a passkey, it runs once as root](plans/root-steps.md): plan, implemented, updated 2026-12-25
- [Spec: first connect (sign-in → this computer → machine online)](plans/spec-first-connect.md): plan, implemented, updated 2026-12-25
- [Spec: machines update themselves, and on request](plans/spec-machine-update.md): plan, implemented, updated 2026-12-25
- [PDF in Devagotchi: write_pdf, read_pdf and the shared font pack (spec, P10)](plans/write-pdf.md): plan, active, updated 2026-12-25

## Research

- [Desktop Commander user evidence and Devagotchi requirements](research/2026-10-17-desktop-commander-user-evidence.md): research, active, updated 2026-11-29
- [Desktop Commander (wonderwhy-er/DesktopCommanderMCP) — evidence-backed teardown](research/2026-11-03-desktop-commander-teardown.md): research, active, updated 2026-11-03
- [Documents: research notes (2026-11-30)](research/2026-11-30-documents-research.md): research, active, updated 2026-12-25
- [Desktop Commander parity](research/2026-12-05-desktop-commander-gaps.md): research, active, updated 2026-12-05

## Patterns

- [Documents: one format, three verbs, the same folders every time](patterns/documents.md)
- [Pattern: the machine link](patterns/link.md)
- [Pattern: a machine capability, end to end](patterns/machine-capability.md)
- [DG-RETRY-1: the broker's retry lifecycle](patterns/retry-lifecycle.md)

<!-- bebop:generated end -->
