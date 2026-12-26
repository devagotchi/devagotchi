# Product

The one description of what is being built, its goals in the operator's words and every feature with its status, is [docs/product.md](../../docs/product.md). The work order is [the POA&M](../poam.md); the inventory of every document is [inventory.md](../inventory.md).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: What is being built, for whom and in what order: the operator's goals, the base camp devagotchi.com as a whole and the launch list. The editions' code and boundary are commercial's.

Governs: [`docs/product.md`](../../docs/product.md), [`docs/platform.md`](../../docs/platform.md).

## Decisions

- None recorded in this category yet.

Recorded in other categories, and governing this one too:

- [ADR 0007: Devagotchi core and enterprise, two repositories in the devagotchi organisation, Shippin as the host](../commercial/decisions/0007-core-and-enterprise-boundary.md): accepted. One organisation (devagotchi) holds two repositories: the public core, and the private enterprise one where all multi-tenancy code lives and nowhere public; Shippin hosts it from outside.
- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0010: devagotchi.com follows `main` while the release channels are built, and the operator chooses its channel from Cloud Admin](../deployment/decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md): accepted. devagotchi.com follows `main` until the operator moves it, and its update channel is chosen on a screen.
- [ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name](../deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md): accepted. Every part answers under its path on every name and on the IP; names are aliases.
- [ADR 0020: The built-in account returns, beside the person's own master account](../identity/decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md): accepted. The built-in account returns beside the person's own master account, with a one-hour single-use claim link and invite codes, and a commercial install starts with sign-ups closed; amended 2026-12-23, the claim page mails a fresh link to the owner address the install names; amended 2026-12-25, the claim makes the operator's sign-in, asks no customer field and lands in Cloud Admin.
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word); the code grouped by service, ADR 0034's categories, by the amendment of 2026-12-25.
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0027: Who may, what is on, what the plan includes, and what we learn](../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md): accepted. Roles say who may, flags whether something is on, and the plan what is included, all decided in the engine; product analytics are pseudonymous.
- [ADR 0028: Regions, servers and cells are data the operator enters, and every server joins as a machine](../deployment/decisions/0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md): accepted. Regions, servers and cells are data the operator enters in Cloud Admin, and every server joins the fleet as a machine.
- [ADR 0029: Placement: the region is chosen, the cell is assigned, nothing runs until it is used, and a move keeps the address](../deployment/decisions/0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md): accepted. A customer chooses the region, the service assigns the cell, nothing runs until it is used, and a move keeps the address.
- [ADR 0030: One edge routes every address to the cell that holds it, and a move changes no address](../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md): accepted. One edge routes every address to the cell that holds it, so a move changes no address.
- [ADR 0031: Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand](../deployment/decisions/0031-provisioning-is-a-resumable-job-of-idempotent-steps-run-through-the-cells-own-hub.md): accepted. Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand.
- [ADR 0032: A client's own hub is made by the same job and the same runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin](../deployment/decisions/0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md): accepted. A client's own hub is made by the same job and runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin.
- [ADR 0033: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan](../commercial/decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): accepted. The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan.
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.
- [ADR 0037: Two product repositories, one scaffold, and a workspace with one working checkout](../engine/decisions/0037-two-product-repositories-one-scaffold-and-a-workspace-with-one-working-checkout.md): accepted. Two product repositories and one scaffold, `apps/`, `services/`, `platform/` and `devtool/`; the screens and the site foldered by who uses them; and a workspace with one working checkout, its clones for reading and its runtime apart.
- [ADR 0038: Work goes straight to main, organized before it is compiled, and checked by hand until there is a product](../process/decisions/0038-work-goes-straight-to-main-organized-before-compiled-and-checked-by-hand-until-there-is-a-product.md): accepted. Work goes straight to `main` the same day; it is organized before it is compiled; and no CI runs until the operator says there is a real product, so the checks are run by hand and reported.
- [ADR 0040: A business value is an input in Cloud Admin, never a file or a question](../ops/decisions/0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md): accepted. A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.
- [ADR 0041: The public site shows the real product, is made to be found, and is run from Cloud Admin](../site/decisions/0041-the-public-site-shows-the-real-product-and-is-run-from-cloud-admin.md): accepted. The public site shows the product as it really looks, with recorded examples in plain words; it is made to be found by search; and its pages, posts and search settings are run from Cloud Admin.
- [ADR 0042: Every hub has its own address, and a tier changes limits and features, never the architecture](../commercial/decisions/0042-every-hub-has-its-own-address-and-a-tier-changes-limits-and-features-never-the-architecture.md): accepted. Every customer's hub has an address of its own, random when free, chosen or their own domain when paid; a tier changes limits and features, never the architecture; and an email is never shown as a name.
- [ADR 0044: Plugins for AI clients and plugins for Devagotchi are two kinds, and the hub gives its own address](../clients/decisions/0044-plugins-for-ai-clients-and-plugins-for-devagotchi-are-two-kinds-and-the-hub-gives-its-address.md): accepted. There are plugins for AI clients and plugins for Devagotchi itself; one client plugin serves both editions, and the hub tells it which it is and where to connect.

## Plans

- [The chat space: each customer's people and their AIs, frontier and local, in channels the service provides and channels they make](plans/chat-space.md): plan, proposed, updated 2026-12-23
- [Devagotchi as a commercial product: the whole list](plans/commercial-launch.md): work-order, active, updated 2026-12-22
- [The free edition: one developer's hub on their VM, hypermodular, Postgres, Desktop Commander parity first](plans/free-edition.md): plan, superseded, updated 2026-12-25
- [Devagotchi and WardenMesh: implementation and release plan](plans/implementation-and-release-plan.md): work-order, superseded, updated 2026-12-25
- [Devagotchi next execution guide](plans/implementation-guide.md): work-order, superseded, updated 2026-12-25
- [License and a public image](plans/license.md): plan, implemented, updated 2026-12-25
- [The self-hosted edition: every requested capability, in order (increments 208 to 269)](plans/one-user-edition.md): work-order, superseded, updated 2026-12-25
- [The path: every feature the operator asked for, in order, each proven on a real device](plans/path.md): work-order, superseded, updated 2026-12-25
- [Devagotchi architecture and growth plan](plans/product-and-platform-plan.md): plan, superseded, updated 2026-12-25
- [The program: one structure, the operator's code absorbed into it, then the UI](plans/program.md): work-order, superseded, updated 2026-12-25
- [Roadmap: the platform by domain, across its three builds](plans/roadmap.md): work-order, superseded, updated 2026-12-25
- [The solo release: every remaining item, built on one branch, tested once](plans/solo-release.md): work-order, implemented, updated 2026-12-25
- [The standalone build: what is left, in order, and where each piece lives](plans/standalone-build.md): work-order, superseded, updated 2026-12-25
- [Vibe coder quality of life: what makes Devagotchi the place a solo builder's AI work lives](plans/vibe-coder.md): plan, active, updated 2026-12-25
- [Vision playback: your product, its people and the order to finish it, for you to correct](plans/vision-playback.md): plan, proposed, updated 2026-12-23

## Research

- [Devagotchi audit and build foundation](research/2026-10-17-desktop-bridge-audit-and-foundation.md): research, superseded, updated 2026-12-25
- [Devagotchi source, audit, and growth plan](research/2026-10-17-foundation-archive-readme.md): research, superseded, updated 2026-12-25
- [The bar: what a commercial SaaS is held to, and where Devagotchi stands](research/2026-12-19-commercial-bar.md): research, active, updated 2026-12-19
- [Plans recovered, 2026-12-22: every plan the operator stated, and where each lives now](research/2026-12-22-plans-recovered.md): research, active, updated 2026-12-22
- [The independent audit of 2026-12-23: 14 claims, each with its verdict and evidence](research/2026-12-23-independent-audit.md): research, active, updated 2026-12-23

<!-- bebop:generated end -->
