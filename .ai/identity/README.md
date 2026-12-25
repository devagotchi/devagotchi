# Identity

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: Who people are and what they may do: accounts, sign-in, the claim, sessions, roles and permissions (for every screen, Cloud Admin's too).

Governs: [`apps/hub/src/identity`](../../apps/hub/src/identity), `apps/web/src/routes/(space)/apps`.

## Decisions

- [ADR 0006: One Shippin ID for every app, and every app its own sign-in](decisions/0006-one-shippin-id-every-app-its-own-sign-in.md): proposed. Nomen is the suite's one identity, and every app keeps its own sign-in in three postures, with identities for AIs.
- [ADR 0020: The built-in account returns, beside the person's own master account](decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md): accepted. The built-in account returns beside the person's own master account, with a one-hour single-use claim link and invite codes, and a commercial install starts with sign-ups closed; amended 2026-12-23, the claim page mails a fresh link to the owner address the install names; amended 2026-12-25, the claim makes the operator's sign-in, asks no customer field and lands in Cloud Admin.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name](../deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md): accepted. Every part answers under its path on every name and on the IP; names are aliases.
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word); the code grouped by service, ADR 0034's categories, by the amendment of 2026-12-25.
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0027: Who may, what is on, what the plan includes, and what we learn](../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md): accepted. Roles say who may, flags whether something is on, and the plan what is included, all decided in the engine; product analytics are pseudonymous.
- [ADR 0030: One edge routes every address to the cell that holds it, and a move changes no address](../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md): accepted. One edge routes every address to the cell that holds it, so a move changes no address.
- [ADR 0033: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan](../commercial/decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): accepted. The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan.
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.
- [ADR 0037: Two product repositories, one scaffold, and a workspace with one working checkout](../engine/decisions/0037-two-product-repositories-one-scaffold-and-a-workspace-with-one-working-checkout.md): proposed. Two product repositories and one scaffold, `apps/`, `services/`, `platform/` and `devtool/`; the screens and the site foldered by who uses them; and a workspace with one working checkout, its clones for reading and its runtime apart.
- [ADR 0038: Work goes straight to main, organized before it is compiled, and checked by hand until there is a product](../process/decisions/0038-work-goes-straight-to-main-organized-before-compiled-and-checked-by-hand-until-there-is-a-product.md): accepted. Work goes straight to `main` the same day; it is organized before it is compiled; and no CI runs until the operator says there is a real product, so the checks are run by hand and reported.
- [ADR 0039: A provider is data, permissions live in Postgres, and telemetry is OpenTelemetry](../ops/decisions/0039-a-provider-is-data-permissions-live-in-postgres-and-telemetry-is-opentelemetry.md): proposed. A provider is one file of data and a connected one is a row; permissions are `domain:action`, checked in Rust and in Postgres; and telemetry is OpenTelemetry, off until an endpoint is set.
- [ADR 0040: A business value is an input in Cloud Admin, never a file or a question](../ops/decisions/0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md): accepted. A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.
- [ADR 0042: Every hub has its own address, and a tier changes limits and features, never the architecture](../commercial/decisions/0042-every-hub-has-its-own-address-and-a-tier-changes-limits-and-features-never-the-architecture.md): accepted. Every customer's hub has an address of its own, random when free, chosen or their own domain when paid; a tier changes limits and features, never the architecture; and an email is never shown as a name.

## Plans

- [Claude works on the first try: an AI identity at connect](plans/ai-identity-at-connect.md): plan, active, updated 2026-12-13
- [API keys: granular control after the OAuth handshake](plans/api-keys.md): plan, implemented, updated 2026-12-25
- [Connecting an AI: checkable permissions, and moving a guest account into yours](plans/connect-scopes-and-guest-merge.md): plan, active, updated 2026-12-25
- [Dormant machines and signing back in by a link](plans/dormancy-and-reauth.md): plan, active, updated 2026-12-25
- [Hub auth and identity](plans/hub-auth-and-identity.md): plan, superseded, updated 2026-12-25
- [Identity: one Shippin ID for every app, and every app its own sign-in](plans/identity.md): plan, active, updated 2026-12-22
- [Sign-in and sessions to current practice](plans/sign-in-and-sessions.md): plan, active, updated 2026-12-15
- [Staff roles: one account, the roles it holds](plans/staff-roles.md): plan, implemented, updated 2026-12-25

## Research

- [Devagotchi identity](research/2026-11-01-identity-model.md): research, superseded, updated 2026-12-25
- [October principals: local human users](research/2026-11-20-october-local-users.md): research, active, updated 2026-12-25

## Patterns

- [Identity, sign-in and configuration](patterns/identity-and-config.md)

<!-- bebop:generated end -->
