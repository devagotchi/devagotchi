# Commercial

The hosted edition's own code lives in the commercial repository; what of it is still in the core is moving there slice by slice ([tenancy to the cloud](plans/tenancy-to-cloud.md)).

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: The hosted edition's business: tenancy, plans, billing, entitlements and what the hosted edition adds to the core.

Governs: [`engine/hub/src/tenancy`](../../engine/hub/src/tenancy), [`engine/hub/src/extensions.rs`](../../engine/hub/src/extensions.rs).

## Decisions

- [ADR 0003: hosted Devagotchi is pooled for free, one instance per paying customer](decisions/0003-hosting-pooled-free-per-instance-paid.md): accepted. Everyone starts in a pooled cell; a dedicated place is a paid option; staff enter a customer's space only by the customer's grant.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log and plans kept by where they belong, all in `.ai/`, answer context rot.
- [ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name](../deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md): accepted. Every part answers under its path on every name and on the IP; names are aliases.
- [ADR 0020: The built-in account returns, beside the person's own master account](../identity/decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md): accepted. The built-in account returns beside the person's own master account, with a one-hour single-use claim link, invite codes and sign-ups closed at first.
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files.
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document in one taxonomy of categories, a router per boundary and a generated card for every folder.
- [ADR 0027: Who may, what is on, what the plan includes, and what we learn](../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md): accepted. Roles say who may, flags whether something is on, and the plan what is included, all decided in the engine; product analytics are pseudonymous.
- [ADR 0028: Regions, servers and cells are data the operator enters, and every server joins as a machine](../deployment/decisions/0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md): accepted. Regions, servers and cells are data the operator enters in Cloud Admin, and every server joins the fleet as a machine.
- [ADR 0029: Placement: the region is chosen, the cell is assigned, nothing runs until it is used, and a move keeps the address](../deployment/decisions/0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md): accepted. A customer chooses the region, the service assigns the cell, nothing runs until it is used, and a move keeps the address.
- [ADR 0030: One edge routes every address to the cell that holds it, and a move changes no address](../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md): accepted. One edge routes every address to the cell that holds it, so a move changes no address.
- [ADR 0031: Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand](../deployment/decisions/0031-provisioning-is-a-resumable-job-of-idempotent-steps-run-through-the-cells-own-hub.md): accepted. Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand.
- [ADR 0032: A client's own hub is made by the same job and the same runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin](../deployment/decisions/0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md): accepted. A client's own hub is made by the same job and runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin.
- [ADR 0033: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan](../deployment/decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): accepted. The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan.

## Plans

- [Billing: payment providers connected from the console, subscriptions that move plans](plans/billing.md): plan, active, updated 2026-12-11
- [The cloud edition: a private repository with this one as a submodule](plans/cloud-edition.md): plan, active, updated 2026-12-23
- [Tenancy to the cloud repository: ADR 0007 M2, slice by slice](plans/tenancy-to-cloud.md): plan, active, updated 2026-12-21

## Archive

- [archive/](archive/README.md): 5 files. Done, superseded and stale documents, kept as history; read one only when a live document points there.

<!-- bebop:generated end -->

## Decided in plans, not yet as a decision record

- [The cloud edition](plans/cloud-edition.md) decisions 1 to 6 and "Decisions of 2026-12-06": tiers, names, the move to a dedicated place, the suite around the service.
