---
status: accepted
areas: [ops, commercial, identity, ui, product]
decides: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan.
date: 2026-12-23
---

# ADR 0033: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan

Status: accepted on 2026-12-23. The operator's words decide where it lives and what it must show:
operator rule 7 (2026-11-23), "After it, the proper control plane for resource management, which is
the commercial product"; [ADR 0007](../../product/decisions/0007-core-and-enterprise-boundary.md) decision 2 (accepted
2026-12-07), the private repository holds "pooled and dedicated cells and instances, managed hosting";
and on 2026-12-23, that he needs "clear RBAC/feature flag enforced UI for measurements, debugging, so
we can optimize and make sure this is all faithfully getting built" (as his notes record it). The
open choices take the recommended answer ("we are in pre-release just build it
if its wrong we fix it", 2026-12-22), listed under "Accepted with". It closes the set begun by
[ADR 0028](0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md). Work items
are 0033-a and on until the POA&M numbers them.

## Context and problem statement

- The [cloud edition](../../commercial/plans/cloud-edition.md) plan, "Where each part lives" (2026-12-06):
  "The panel: customers, cells, names, domains, plans, support | cloud, `crates/panel`" and
  "Placement: cells, dedicated cells and instances, moves | cloud, `crates/provisioning`". Its C8, "The
  panel: customers, cells, instances (target, version, provenance, health), staff roles, the support
  board", is not started. Its "Staff, support and the panel": Support "reads deployment health and
  versions"; Operations "deploys, upgrades, rolls back and restores instances and cells".
- What the commercial repository grew instead (scratch clone at `0f8a121`): one crate, `crates/cloud`,
  with domains as folders (`billing/`, `costs/`, each with `model`, `service`, `http`, `tests`), its own
  migrations (`migrations/0001_billing_providers.sql`), its rows of the access matrix
  (`crates/cloud/src/access.rs`), and its pages laid over core's Cloud Admin (`ui/src/routes/(cloud)/cloud/<section>/`,
  each section from its `meta.ts`). Cloud Admin is core's UI with the edition's pages, not a separate
  web app.
- [ADR 0027](../../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md) (accepted
  2026-12-22): three gates, each decided in the engine (permission, flag, entitlement, in that order);
  the UI renders from one answer; a page declares what it needs in its `meta.ts`. The permissions today
  (`docs/roles-and-permissions.md`) have none for regions, servers, cells, placement or client hubs.
- The operator's earlier designs (each with its place in the commercial repository's provisioning
  sources): a Regions tab, a region picker and a change-region dialog; a placement policy as an
  extension point; "Regions for customers … come with the licensed edition"; an operator plane; a
  private, loopback-only control service.
- AWS: the control plane provisions, moves and monitors cells, and the data plane keeps running when
  it is down ("existing resources remain available").

## Decision drivers

- Commercial code lives in the commercial repository (ADR 0007); core names no fleet concept.
- The repository's own shape: one binary, domains as folders with the same role files (ADR 0021).
- Every act is an endpoint and an MCP tool, so the operator's AI does what a screen does.
- Every screen is gated by the engine's one answer (ADR 0027), on the browser and on the phone.

## Decision

### 1. Four domains of the commercial binary

In the commercial repository, `crates/cloud/src/`, each with ADR 0021's role files:

| Domain | Owns | Tables |
|---|---|---|
| `fleet` (sub-domains `regions`, `servers`, `cells`) | ADR 0028 | `fleet_regions`, `fleet_servers`, `fleet_cells` |
| `placement` | ADR 0029, the route table and the directory of ADR 0030 | `placement_spaces`, `placement_moves`, `placement_logins` |
| `provisioning` | ADR 0031's jobs, steps and worker | `provisioning_jobs`, `provisioning_steps` |
| `instances` | ADR 0032's client hubs | `instances_hubs` |

Their migrations are the edition's (`Extensions::with_migrations`, as billing's), named by their
prefix ([ADR 0023](../../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md)
point 5). The router of ADR 0030 is a sub-command of the same binary (the commercial binary's `edge` command).
**Recommended, taken:** these domains, over the separate crates the 2026-12-06 table named, which
the repository never grew.

### 2. Every act an endpoint and a tool

Each act is an endpoint named `<domain>_[<thing>_]<verb>`
([ADR 0024](../../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md)), with its row in the
edition's access matrix and its MCP tool: `fleet_regions_list`, `fleet_regions_set`,
`fleet_servers_list`, `fleet_servers_get`, `fleet_servers_add` (the join line), `fleet_servers_approve`,
`fleet_servers_cordon`, `fleet_servers_retire`, `fleet_cells_list`, `fleet_cells_set`;
`placement_get`, `placement_moves_start`, the rules through the settings registry; `provisioning_jobs_list`,
`_get`, `_retry`, `_cancel`; `instances_list`, `instances_get`, `instances_make`, `instances_act`
(update now, pause, roll back, back up, restore), `instances_retire`. The names are the work's to
settle by ADR 0024's rule; the shape is this.

### 3. Where it runs

In the commercial binary on the home base, beside the first cell and the edge (ADR 0028 point 6).
**Recommended, taken:** they stay together; a control plane in a process of its own (AWS's separation,
an earlier design's loopback-only control service) is reconsidered when the cells outnumber what one process watches. When
the control plane stops, the edge routes from its last table and directory, the cells serve their
spaces, and machines and AI apps keep working; sign-ups, moves and jobs wait.

### 4. The screens: Cloud Admin › Fleet

A new section in the edition's overlay (`ui/src/routes/(cloud)/cloud/fleet/`, its pages from its
`meta.ts`), every page core's PageShell, on the computer and on the phone from the same API:

| Page | Shows | Acts | Read with / changed with |
|---|---|---|---|
| Regions | each region's state, servers, cells and spaces | make, open, close, retire | `fleet:read` / `fleet:manage` |
| Servers | region, provider, roles, CPU, memory and disk against their room, health, state, build | add a server (its join line, its code, its cloud-init file), approve, cordon, drain, retire; a server's page with its cells and client hubs | `fleet:read` / `fleet:manage` |
| Cells | region, server, kind, spaces, headroom per measure, health, build | open, close, drain | `fleet:read` / `fleet:manage` |
| Placement rules | the default-region rule, budgets and reserve, the thresholds that propose a move | change them | `fleet:read` / `placement:manage` |
| Jobs | every job with its steps, live | retry, cancel | `fleet:read` / the permission of the job's kind |
| Client hubs | tags, health, version, claim, last update and backup | make a client hub; on a hub's page: update now, pause, roll back, back up, restore, retire | `instances:read` / `instances:manage` |

And beside them:

- **Customers › Accounts › a space › Placement:** its region, cell, server, kind and since, its moves
  and jobs, and **Move** (`customers:read` / `placement:manage`).
- **The customer's own account page:** "Your hub lives in <the region's name>", and **Ask to move**, a request
  that reaches staff (any account, its own only).
- **Overview › Summary:** the fleet's line: servers up, the lowest headroom, jobs failing.
- Each figure says when it was read; each server's and cell's calls, errors and latency link to the
  measurements' own pages (POA&M 36 to 38, 110), so what the operator debugs is one click from where
  it runs.

### 5. Gated by role, flag and plan (ADR 0027)

- **Permissions, recommended, taken:**

  | Permission | What it allows | Admin | Billing | Support | Operations | Read-only |
  |---|---|---|---|---|---|---|
  | `fleet:read` | see regions, servers, cells, placement rules and jobs | yes | no | yes | yes | yes |
  | `fleet:manage` | make and change regions, add and retire servers, open and close cells | yes | no | no | yes | no |
  | `placement:manage` | change the placement rules, move a space, retry its jobs | yes | no | no | yes | no |
  | `instances:read` | see client hubs, their health, versions and claims | yes | no | yes | yes | yes |
  | `instances:manage` | make, update, back up, restore and retire client hubs | yes | no | no | yes | no |

  As the plan's staff roles say: Support reads deployment health and versions; Operations deploys,
  upgrades, rolls back and restores. **Recommended, taken:** the edition adds these through an
  extension of core's `authz` (its own permissions with their words and their built-in roles), so core
  names no fleet concept; `docs/roles-and-permissions.md` is generated with them.
- **Flags:** a release flag over each Fleet page until it is finished (`fleet.pages`, with its
  `remove_by`), so devagotchi.com, which follows `main` (ADR 0010), shows staff only what is done; ops
  flags `placement.accepting` (hold every new placement) and `provisioning.worker` (pause the worker).
- **Entitlements:** `placement.dedicated` (ADR 0027's row); the region choice is in every plan (ADR
  0029 point 2).
- **The one answer:** each page declares `access` and `flag` in its `meta.ts`, held to the matrix rows
  of what it reads (ADR 0027's `cloud_pages_hold_what_they_read`); the shells render from
  `identity_session_get`.

## Considered options

- **The separate crates of the 2026-12-06 table** (`crates/provisioning`, `crates/panel`). Rejected:
  the repository grew one binary with domains as folders; a crate per domain is a boundary with no
  second user. A domain becomes a crate when something else needs it.
- **A control plane as a service of its own now** (as the operator's earlier designs have a console
  with a host agent, or a loopback-only control service). Rejected now: one server, and the data plane
  stands without it (point 3).
- **The fleet in core.** Rejected: ADR 0007, cells and managed hosting are the enterprise's.
- **Cloud Admin as a separate web app** (cloud-edition "Staff, support and the panel": "The panel is
  the private repository's web app"). Superseded by what exists: core's Cloud Admin with the
  edition's pages laid over it.
- **No new permissions, everything under `service:manage`.** Rejected: Support must read deployments
  without changing the service, and Operations must run the fleet without changing who may sign up.
- **A placement policy as a plug-in hook** (an earlier design's extension point). Taken only
  as the organisation rule of ADR 0029 point 3; a hook waits for a second policy.

## Consequences

- Good: one place for every region, server, cell, space's home, job and client hub, on the computer,
  on the phone and through the AI; each staff role sees what it may.
- Costs: four domains, their migrations and tests; five permissions and core's extension for an
  edition's permissions; a release flag per page until done.
- Plans this decides, to be brought in line by the commit that next works each (listed in the
  commercial repository's provisioning sources, "What these decide in core's existing plans"): cloud-edition's "Where each part lives" (the panel's and placement's rows),
  its "How it is hosted", "Staff, support and the panel", C5, C8, C9, C16 and C17; the playback's D11,
  journey 2.4 step 3 and M3's demo step 3.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| The access matrix rows of every `fleet_`, `placement_`, `provisioning_` and `instances_` endpoint, and `authz::tests::proof`'s columns for the new permissions | new | points 2, 5 |
| Each built-in role over HTTP: Support and Read-only read Fleet and Client hubs and are refused every act (`403 not_permitted`); Billing is refused the pages; Operations and Admin act | new | point 5 |
| `cloud_pages_hold_what_they_read` covering the Fleet pages | extended | point 5 |
| `fleet.pages` off: the pages absent for staff, their endpoints `404 not_available` | new | point 5 |
| `placement.accepting` off: a new space waits as `placing`; on: it is placed | new | point 5 |
| `edge::tests::keeps_last_table` and a cell serving its space while the control plane is stopped | new | point 3 |
| The Fleet pages' stories in every state at 390 and 1280 px (ADR 0018) | new | point 4 |
| On devagotchi.com: the operator opens Fleet and sees the home base server, its first cell and its spaces with real figures (M3's demo) | new | point 4 |

## The work it creates

- **0033-a** The four domains with their role files, migrations and access rows.
- **0033-b** The Fleet section's pages in the overlay, with their stories.
- **0033-c** The Placement tab on a space, and "where your hub lives" with Ask to move on the account
  page.
- **0033-d** Core's `authz` extension for an edition's permissions; the five permissions and the
  built-in roles' rows; the generated roles page.
- **0033-e** The release flag `fleet.pages` and the ops flags `placement.accepting` and
  `provisioning.worker`.
- **0033-f** The MCP tool for every endpoint.
- **0033-g** Overview's fleet line and the control plane's line in `/healthz`.

## Accepted with

The recommended answer to each open choice, taken on the operator's word of 2026-12-22; each may be
reversed:

1. Four domains of `crates/cloud`, not separate crates.
2. The control plane runs in the home base's binary with the first cell and the edge.
3. Five new permissions, held by the built-in roles as the table says.
4. An edition adds its own permissions through an extension of core's `authz`.
5. A release flag over each Fleet page until it is done; ops flags for placements and the worker.
6. A space's Placement tab for staff; the customer sees their region and may ask to move.

## Sources

Read 2026-12-23 (with what each supports, in the commercial repository's provisioning sources,
`docs/provisioning-sources-2026-12-23.md` in the commercial repository):

- AWS, cell-based architecture, control plane and data plane (static stability):
  https://docs.aws.amazon.com/wellarchitected/latest/reducing-scope-of-impact-with-cell-based-architecture/control-plane-and-data-plane.html
- The operator's earlier designs: the regions screens, the placement extension point, the operator
  plane, the loopback-only control service (each listed with its place in the commercial
  repository's provisioning sources).
- The commercial repository (read-only scratch clone at `0f8a121`): `README.md` ("Layout", "Operator
  access and action history"), `crates/cloud/src/main.rs`, `crates/cloud/src/access.rs`,
  `docs/README.md`.
- This repository: ADR 0007, ADR 0021, ADR 0023, ADR 0024, ADR 0027, `docs/roles-and-permissions.md`,
  [cloud edition](../../commercial/plans/cloud-edition.md).
