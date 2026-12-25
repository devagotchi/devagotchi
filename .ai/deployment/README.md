# Deployment

An AI sets a server up from [deploy/SETUP.md](../../deploy/SETUP.md) (its steps as data in `deploy/setup.json`).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: Installing a hub, keeping it updated, its addresses and names, hosting, the release, and the fleet: regions, servers, cells, placement, the edge and provisioning. What a dedicated place costs is commercial's.

Governs: [`deploy`](../../deploy), [`engine/hub/src/hosts`](../../engine/hub/src/hosts), [`engine/hub/src/dns`](../../engine/hub/src/dns), [`engine/hub/src/updates`](../../engine/hub/src/updates), [`engine/hub/src/serve`](../../engine/hub/src/serve), [`runtime/devagotchi`](../../runtime/devagotchi), [`engine/deploy`](../../engine/deploy), [`ui/src/views/deploy`](../../ui/src/views/deploy), [`scripts`](../../scripts), [`.github/workflows/release.yml`](../../.github/workflows/release.yml), [`.github/workflows/image.yml`](../../.github/workflows/image.yml), [`.github/workflows/install-check.yml`](../../.github/workflows/install-check.yml), [`.github/workflows/live.yml`](../../.github/workflows/live.yml), [`.github/workflows/closed.yml`](../../.github/workflows/closed.yml).

## Decisions

- [ADR 0010: devagotchi.com follows `main` while the release channels are built, and the operator chooses its channel from Cloud Admin](decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md): accepted. devagotchi.com follows `main` until the operator moves it, and its update channel is chosen on a screen.
- [ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name](decisions/0011-paths-are-the-boundaries-names-are-aliases.md): accepted. Every part answers under its path on every name and on the IP; names are aliases.
- [ADR 0028: Regions, servers and cells are data the operator enters, and every server joins as a machine](decisions/0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md): accepted. Regions, servers and cells are data the operator enters in Cloud Admin, and every server joins the fleet as a machine.
- [ADR 0029: Placement: the region is chosen, the cell is assigned, nothing runs until it is used, and a move keeps the address](decisions/0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md): accepted. A customer chooses the region, the service assigns the cell, nothing runs until it is used, and a move keeps the address.
- [ADR 0030: One edge routes every address to the cell that holds it, and a move changes no address](decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md): accepted. One edge routes every address to the cell that holds it, so a move changes no address.
- [ADR 0031: Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand](decisions/0031-provisioning-is-a-resumable-job-of-idempotent-steps-run-through-the-cells-own-hub.md): accepted. Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand.
- [ADR 0032: A client's own hub is made by the same job and the same runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin](decisions/0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md): accepted. A client's own hub is made by the same job and runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0020: The built-in account returns, beside the person's own master account](../identity/decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md): accepted. The built-in account returns beside the person's own master account, with a one-hour single-use claim link and invite codes, and a commercial install starts with sign-ups closed; amended 2026-12-23, the claim page mails a fresh link to the owner address the install names; amended 2026-12-25, the claim makes the operator's sign-in, asks no customer field and lands in Cloud Admin.
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.

## Plans

- [AI-operated deployment: any AI, pointed at the repository, sets up the server with its operator](plans/ai-operated-deployment.md): plan, active, updated 2026-12-24
- [Updates the operator controls from Cloud Admin: channels, history, rollback, backups, alerts](plans/operator-controlled-updates.md): plan, active, updated 2026-12-23

## Archive

- [archive/](archive/README.md): 8 files. Done, superseded and stale documents, kept as history; read one only when a live document points there.

<!-- bebop:generated end -->
