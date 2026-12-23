---
status: accepted
categories: [deployment, commercial, product]
decides: A customer chooses the region, the service assigns the cell, nothing runs until it is used, and a move keeps the address.
date: 2026-12-23
---

# ADR 0029: Placement: the region is chosen, the cell is assigned, nothing runs until it is used, and a move keeps the address

Status: accepted on 2026-12-23, on the operator's words: "have them get made on assigned servers
based on region" (2026-12-23); "the commercial cloud is authored so on demand/lazy provisioning" ...
"it stays dormant" (2026-11-15); and the move that keeps the address, his decision 2 of 2026-12-06
([cloud edition](../../commercial/plans/cloud-edition.md): "The move is the panel's, and the customer's
address does not change"). The open choices take the recommended answer ("we are in pre-release just
build it if its wrong we fix it", 2026-12-22) and are listed under "Accepted with". Builds on
[ADR 0028](0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md) (the
parts); routing is [ADR 0030](0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md),
making is [ADR 0031](0031-provisioning-is-a-resumable-job-of-idempotent-steps-run-through-the-cells-own-hub.md).
Work items are 0029-a and on until the POA&M numbers them. Sources: the commercial repository's
provisioning sources (`docs/provisioning-sources-2026-12-23.md` in `devagotchi/devagotchi-cloud`).

## Context and problem statement

The operator:

- 2026-11-15: lazy provisioning, above (plans recovered R2). The commercial repository's vision,
  stated by him on 2026-11-14 (`devagotchi-cloud/docs/vision.md`): "A customer can reach every
  service of the suite, but nothing is provisioned for them until they use it", and "Provisioning is
  per service and per customer, on first use; never 'everything at sign-up'."
- 2026-12-06, decision 2, as the plan translates him: "Dedicated placement is a paid option, not the
  paid tier. A customer who pays for it is moved to a cell of its own, or an instance of its own ...
  the edge routes the address to wherever the tenant lives."
- 2026-12-07 to 12-19 (plans recovered R26): "as a paying user is increasing their tiers ... a true
  dedicated instance"; "behind the scenes move them to their own instance if paying"; "by the time i
  need to move them from maybe a shared postgres instance to their own dedicated vm or instance,
  their payment tier will align" (docs/product.md intent 4).
- 2026-12-23: the request above.

What the tree has: one cell. A space is made in the hub that receives the sign-up or the first
connect (`tenancy::store::make_tenant_in`, "the one door"), in that hub's database. Nothing records
where a space lives, nothing measures it against a threshold (POA&M 63), and nothing moves it (67);
one space's export and import (cloud-edition C2c) is not built.

What the operator's earlier designs do (read only, 2026-12-23; listed in the commercial repository's
provisioning sources):

- One puts a self-serve sign-up's tenant on one configured instance, and refuses a full host under a
  row lock "so two creations can't both take the last place".
- One pins each tenant to a region ("pin a tenant to a region (data residency)") and records that a
  move was asked for, leaving "the move itself" to "an operator procedure".
- One capacity design admits "paid tiers first, free tier queued" when room is short.
- None of them places automatically by nearness or load, and none moves a tenant.

How the services the operator measures himself against do it (read 2026-12-23): Supabase and Neon
fix a project's region at creation ("Once you select a region for your project, you cannot change
it"; "cannot be changed for that project") and move by a new project and a dump and restore;
Supabase advises "Choose the location closest to your users"; Fly.io places a Machine in the region
asked, on a host it picks, and starts stopped ones on the next request, but "never creates or
destroys Machines for you"; AWS's cell guidance keeps an explicit table from customer to cell ("More
control over distribution to control hot cells and to perform a cell migration") and moves a
customer by clone, flip, redirect and forget.

## Decision drivers

- A space's data stays in the region its owner chose: never moved or placed elsewhere silently.
- Capacity decides the cell, not the order people signed up in.
- Nothing runs or costs for a space until it is used (the operator, 2026-11-15).
- A move never changes what a customer, their machines or their AI apps hold: the address, the
  tokens, the keys.
- One table says where every space lives, so routing, moves and the screens read the same answer.

## Decision

### 1. One table says where each space lives

`placement_spaces` (the control plane's, ADR 0033): the space, its region, its cell, its kind
(`shared`, `dedicated`, `instance`), its state (`placing`, `placed`, `moving`), since when, and its
history of moves. It is AWS's full mapping: the edge's route table (ADR 0030) is made from it, and a
move is one change to it.

### 2. The region: the person's, nearest by default

- The sign-up page says where the person's hub will live ("Your hub will live in <the region's
  name>"), with a **Change** that lists the open regions. With one open region there is nothing to
  choose, and the line still says where.
- **Recommended, taken:** the default is the open region nearest the person, from the country the
  edge sees for the request (its geolocation, used for this answer and never stored), and the
  browser's time zone when two are as near; the region's coordinates decide (ADR 0028 point 2).
- The choice is kept on the space. It changes only by a move (point 7).
- **Recommended, taken:** every plan may choose any open region. What a plan buys is dedicated
  placement ([ADR 0027](../../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md)'s
  entitlement `placement.dedicated`), not a region. A region rule an organisation needs (data
  residency) comes with the teams' work (commercial-launch 9.5).

### 3. The cell: assigned, by headroom

- In the chosen region, the control plane assigns the **open pooled cell with the most headroom**
  (ADR 0028 point 4), the lowest numbered when two are level (**recommended, taken**: spreading over
  the open cells, since a cell is opened only when the others fill). The choice is made in one
  transaction with the cell's row locked, so two sign-ups cannot both take its last room (an earlier
  design's rule).
- No open cell in the region: the control plane opens one on the `ready` server there with the most
  room (a `cell` job, ADR 0031), and the space waits for it.
- No server there has room: the space waits in `placing`, the person's page says "We are making room
  for your hub" with what happens next, and the operator is alerted. It is never placed in another
  region to save the wait. **Recommended, taken:** while room is short, a paying space is placed
  before a free one, which waits in order ("paid tiers first, free tier queued", the operator's
  earlier capacity design). While sign-ups are invite-only (ADR 0020) this is rare and visible.
- A space made by an invite into an organisation goes to the organisation's cell, as its other
  spaces do.

### 4. Dedicated placement: bought, then made

When a plan's `placement.dedicated` is taken (a paid option, decision 2 of 2026-12-06), the control
plane makes a dedicated cell in the space's region (a `cell` job) and moves the space there
(point 7). An *instance of its own* for compliance is a client hub (ADR 0032), and the space moves
into it the same way.

### 5. Nothing runs until it is used

1. **A space is made at the first act that needs one**: a sign-up, or an AI app's first connect, as
   today's door does. Its rows are made in its cell; a pooled cell runs nothing per space.
2. **Its certificate comes at its first visit**: the edge asks for a live space's host only
   (on-demand TLS, [ADR 0011](0011-paths-are-the-boundaries-names-are-aliases.md) point 7;
   cloud-edition C12 point 6).
3. **Each service of the suite for that space is made on first use or activation**: a devspace
   (cloud-edition C10), the suite's vault (connections X12), the chat route, the hosted factory;
   each by a job (ADR 0031), as activation provisions an app in ADR 0006 point 3 (proposed).
4. **A dedicated cell, or a new server, only when bought or when the cells fill.**
5. **What sleeps:** devspaces, by snapshot and resume (C10). Cells do not: machines hold live
   connections to their cell ([ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md), context),
   which is why spaces are pooled. A space idle for a long time is counted as dormant on the screens
   and not stopped (**recommended, taken**; Supabase's pause after 7 idle days is the reference if a
   free tier ever needs it, and would close the machines' links).

### 6. The placement rules are live settings

The placement domain registers its settings with the one registry
([ADR 0022](../../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md) point 3), edited on
Cloud Admin › Fleet › Placement rules with `placement:manage`, each change on the chain: the default
region rule (nearest, or a fixed region), each cell kind's budget and the reserve (ADR 0028
point 4), and the thresholds per placement that propose a move (POA&M 63: "thresholds named per
placement in the service's settings"). The first numbers are the operator's.

### 7. A move keeps everything a client holds

- **Who starts it:** a person with `placement:manage` on the space's Placement tab (ADR 0033): to
  another cell of its region, to a dedicated cell, to a client hub, or to another region at the
  owner's request (recorded with it). The control plane **proposes** a move when a threshold is
  crossed and the plan pays for it (POA&M 63, 67); **recommended, taken:** it never starts one on its
  own until the operator turns that on.
- **The steps** (AWS's clone, flip, redirect, forget), each a step of a `move` job (ADR 0031):
  1. *Hold:* the space goes `moving`; its writes wait (an MCP call answers `503` with
     `Retry-After`; machines' links are told to reconnect after the flip).
  2. *Clone:* the space is exported as one signed archive (C2c: "all its rows, machines' keys
     included") and imported into the target cell.
  3. *Check:* row counts per table and the archive's digest compared; the target answers the
     space's `/healthz` and its MCP discovery.
  4. *Flip:* the route of every host of the space changes to the target in one write (ADR 0030);
     machines reconnect to the same address and reach the target; AI apps' tokens, API keys and
     sessions still work, because they travelled in the archive.
  5. *Forget:* the source copy stays read-only for 7 days (**recommended, taken**), then is deleted,
     with a line on the chain.
- **The address never changes**, in a region or across regions: `<name>.hub.<domain>`, a username's
  address and a custom domain are the space's, not the cell's.
- **Target:** under a minute of held writes for a typical space (**recommended, taken**), measured on
  every move and shown with it.

## Considered options

- **A region fixed for ever, as Supabase and Neon do.** Rejected: the archive makes a move possible,
  the address does not move, and the operator asked for moves (decision 2, R26). Their practice is
  kept where it matters: never silently.
- **The person picks the server or the cell.** Rejected: "You don't get to pick particular servers"
  (Fly.io); a person picks a place, the service picks the room in it.
- **One configured instance takes every sign-up** (as an earlier design does). Kept for today's
  single cell, rejected as the rule: it fills one cell and names it by hand.
- **Hashing a space's id to a cell** (modulo, consistent hashing). Rejected: no placement by
  capacity, and no moving one space (AWS: high churn when cells change).
- **Filling one cell before using the next** (packing). Rejected for now: cells open only when the
  others fill, so packing and spreading differ only inside the open set, and spreading keeps the
  noisiest neighbour's reach smallest. Reconsidered if cost per cell matters more.
- **A schema or a database per space in a shared cell.** Rejected: decision 1 of 2026-12-06, one
  shared Postgres with every row its tenant's under row-level security
  ([ADR 0023](../../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md)).
- **A move as an operator's procedure, with only a request recorded** (as an earlier design leaves
  it). Rejected: the operator wants it from the panel, with no hand on the server.
- **Moves the control plane starts by itself.** Deferred: a person starts each until the thresholds
  have been watched against real spaces.
- **Placing in the nearest region with room when the chosen one has none.** Rejected: where a
  customer's data lives is their choice.

## Consequences

- Good: "assigned servers based on region" is one rule a person can read on the sign-up page and on
  the screens; a cell fills and the next opens with no person; dedicated placement is an entitlement
  and a move, not a second product.
- Costs: core's C2c (one space's export and import) must be built before any move; a space's held
  writes are seconds a customer feels; the 7-day copy is storage.
- Until a second cell exists, every space is the first cell's, and the table is filled for them once
  (ADR 0031's backfill job).
- ADR 0027's `placement.dedicated` row is where this decision's entitlement is enforced; its value
  per tier stays the operator's (0027's open choice 9).

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `placement::tests::nearest_open_region` with stand-in coordinates; a closed region never chosen | new | point 2 |
| `placement::tests::most_headroom`: the cell with the most headroom; a `full` cell never chosen; level ties to the lowest number | new | point 3 |
| `placement::tests::last_room_once`: two placements racing for a cell's last room, one placed and one opening the next cell | new | point 3 |
| `placement::tests::never_elsewhere`: no room in the region leaves the space `placing`, never in another region, and alerts; a paying space placed before a free one waiting | new | point 3 |
| `placement::tests::nothing_runs_until_used`: a new space starts no process and no job beyond its own; a suite service's job starts at its first use | new | point 5 |
| `placement::tests::move_round_trip` on two Postgres databases: a space with machines, an AI app's token and an API key moved; each still works at the same address after the flip | new, after C2c | point 7 |
| The move's held time recorded and shown on every move | new | point 7 |

## The work it creates

- **0029-a** The `placement` domain in the commercial repository: `placement_spaces`, the rules as
  live settings, region and cell choice under the row lock, the waiting state, paid before free, and
  the alert.
- **0029-b** The sign-up page's "where your hub will live" and its Change (core's page, the region
  list from the control plane through an extension).
- **0029-c** Core's C2c: one space's export and import as a signed archive, credentials included.
- **0029-d** The `move` job's five steps with their checks, and the 7-day copy.
- **0029-e** Moves proposed from POA&M 63's thresholds, shown on Customers (with 63 and 67).

## Accepted with

The recommended answer to each open choice, taken on the operator's word of 2026-12-22; each may be
reversed:

1. The default region is the nearest open one, from the request's country (never stored), the time
   zone breaking ties.
2. Every plan may choose any open region; a plan buys dedicated placement, not a region.
3. A space goes to the open cell with the most headroom.
4. While room is short, paying spaces are placed first and free ones wait in order.
5. A dormant space is counted, not stopped.
6. A move is started by a person; the control plane only proposes.
7. The old copy of a moved space is kept read-only for 7 days.
8. A move holds writes under a minute for a typical space, as a target measured on each move.

## Sources

Read 2026-12-23 (each, with what it supports, in the commercial repository's provisioning sources):

- Supabase, regions ("Choose the location closest to your users"; "Once you select a region for your
  project, you cannot change it"): https://supabase.com/docs/guides/platform/regions; migrating
  within Supabase: https://supabase.com/docs/guides/platform/migrating-within-supabase; free project
  pausing: https://supabase.com/docs/guides/platform/free-project-pausing
- Neon, regions and region migration (fixed at creation; dump and restore or logical replication):
  https://neon.com/docs/introduction/regions, https://neon.com/docs/import/region-migration; scale
  to zero: https://neon.com/docs/introduction/scale-to-zero
- Fly.io, Machines placement and autostop/autostart ("never creates or destroys Machines for you"):
  https://docs.fly.io/machines/guides-examples/machine-placement,
  https://docs.fly.io/launch/autostop-autostart
- Vercel, function regions (a fixed default; "Choose a region near your database"):
  https://vercel.com/docs/functions/configuring-functions/region
- AWS, cell-based architecture: full mapping, placement, migration (clone, flip, redirect, forget):
  https://docs.aws.amazon.com/wellarchitected/latest/reducing-scope-of-impact-with-cell-based-architecture/full-mapping.html,
  .../cell-placement.html, .../cell-migration.html
