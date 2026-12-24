# Ops

Cloud Admin is the operator's and staff's console: its screens are under `ui/src/routes/(cloud)/`.

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: Running the service: Cloud Admin and its staff screens, measurement, diagnostics, feature flags, settings, the operator's providers and feedback. Who may open a staff screen is identity's.

Governs: [`engine/hub/src/ops`](../../engine/hub/src/ops), [`engine/hub/src/flags`](../../engine/hub/src/flags), [`engine/hub/src/settings`](../../engine/hub/src/settings), [`engine/hub/src/feedback`](../../engine/hub/src/feedback), [`engine/hub/src/providers`](../../engine/hub/src/providers), [`engine/providers`](../../engine/providers), [`platform/diagnostics`](../../platform/diagnostics), `ui/src/routes/(cloud)`, `ui/src/routes/(app)/ops`, `ui/src/routes/(app)/feedback`.

## Decisions

- [ADR 0027: Who may, what is on, what the plan includes, and what we learn](decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md): accepted. Roles say who may, flags whether something is on, and the plan what is included, all decided in the engine; product analytics are pseudonymous.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0033: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan](../commercial/decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): accepted. The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan.
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.

## Plans

- [The operator console, and the app's navigation](plans/operator-console.md): plan, active, updated 2026-12-22
- [Platform foundations: one provider registry, full RBAC on Postgres, true telemetry](plans/platform-foundations.md): plan, active, updated 2026-12-22

## Research

- [Gates inventory, 2026-12-22: who may, what is on and what the plan includes, screen by screen and endpoint by endpoint](research/2026-12-22-gates-inventory.md): research, active, updated 2026-12-22
- [Mail providers, 2026-12-23: the mailbox providers' SMTP and the big senders' APIs, from their own pages](research/2026-12-23-mail-providers.md): research, active, updated 2026-12-23

## Patterns

- [Pattern: an integration with a third-party service](patterns/integration.md)
- [Pattern: measurement, diagnostics and feature flags](patterns/measurement.md)

## Archive

- [archive/](archive/README.md): 6 files. Done, superseded and stale documents, kept as history; read one only when a live document points there.

<!-- bebop:generated end -->

## Decided in plans, not yet as a decision record

- [Platform foundations](plans/platform-foundations.md) D1 to D10: one provider registry, permissions in Postgres, true telemetry, the referral link.
