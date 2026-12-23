---
status: accepted
categories: [deployment, commercial, machines, product]
decides: Regions, servers and cells are data the operator enters in Cloud Admin, and every server joins the fleet as a machine.
date: 2026-12-23
---

# ADR 0028: Regions, servers and cells are data the operator enters, and every server joins as a machine

Status: accepted on 2026-12-23. The operator's words decide what it is for: "our commercial build
needs to actually provision accounts and be able to have them get made on assigned servers based on
region all of this exists as examples" (2026-12-23). The open choices below were not decided by his
words; each takes the recommended answer, per his standing rule "we are in pre-release just build it
if its wrong we fix it" (2026-12-22), and is listed under "Accepted with" so he can reverse it. It is
the first of six: this one names the parts; [ADR 0029](0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md)
places a space, [ADR 0030](0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md) routes
to it, [ADR 0031](0031-provisioning-is-a-resumable-job-of-idempotent-steps-run-through-the-cells-own-hub.md)
makes it, [ADR 0032](0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md)
makes a client's hub, and [ADR 0033](../../commercial/decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md)
says where all of it lives and how it is shown. Work items are labelled 0028-a and on until the
POA&M numbers them at merge. Every source read, the operator's earlier designs among them, is listed
in the commercial repository's provisioning sources (`docs/provisioning-sources-2026-12-23.md` in
`devagotchi/devagotchi-cloud`).

## Context and problem statement

The operator, in order:

- 2026-11-15, asked how hosted Devagotchi runs: "Hybrid: pooled free, per-instance paid"
  ([ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md)), amended 2026-12-06 to "every hosted
  customer, free or paid, is a tenant in a cell's shared Postgres", with a cell or an instance of
  its own as a paid option ([cloud edition](../../commercial/plans/cloud-edition.md), decisions 1 and 2).
- 2026-11-23, operator rule 7: "First comes the one clean self-hosted version, which is limited,
  backed by Postgres. After it, the proper control plane for resource management, which is the
  commercial product" ([operator rules](../../operator-rules.md)).
- 2026-12-06: "I also need to be able to have the managed hosting commercial version started getting
  built so i can deploy and test daily as a customer of devagotchi commercial service" (as his notes
  record it).
- 2026-12-15, as his notes record it: one server hosts the product, and a lab server is the CI
  server for now, to move to a datacenter later.
- 2026-12-22: "I will have a strong vm dedicated to this as it will be our main homebase"
  ([plans recovered](../../product/research/2026-12-22-plans-recovered.md) R44; playback D3).
- 2026-12-22: "our clients that get custom deployments, and managed VMs on our servers or else where
  so we can have clear tags" (R22).
- 2026-12-23: the request above.
- A standing rule, recorded in [release readiness](../archive/v0.1-release-readiness.md):
  "no host, issuer, domain or region is hardcoded".

What the tree has (core `f7f77d75`; the commercial repository at `0f8a121`, read in a scratch clone):

- **No region, server or cell exists anywhere in code.** Core's hub has no such word outside tests
  and the DNS adapters' own vendor regions. The commercial binary (`crates/cloud`) has billing,
  costs, the installation page, the workspace page and grants; its `main.rs` says "Provisioning (C5)
  replaces `TenantHooks` here, in its own module, next".
- **One server, one cell, by hand.** devagotchi.com is one hub with its Postgres on one VM, the home
  base server, installed by `deploy/compose/install.sh` from the AI runbook (`deploy/SETUP.md`,
  `deploy/setup.json`).
- **Machines already join a hub from outside, by one line and a code** (`machines/link`): the machine
  dials out, no port is opened, the person approves the code the machine shows, and its broker then
  runs only what its grants allow, every act on the audit chain. That is a node agent in all but
  name.
- **The examples the operator pointed to exist, in his earlier designs** (read only, 2026-12-23;
  each with its place and how far it is built in the commercial repository's provisioning sources):
  - one keeps regions, hosts (a region, a provider, a capacity, a state `active`/`draining`/`disabled`),
    instances (`shared`/`dedicated`, a host, a health) and tenants on an instance as rows, under its
    own rule: "Nothing here names a server: regions, hosts, addresses … are rows an operator adds".
    Working, tested against stand-ins.
  - another: "A region is where a server is … Each server is in exactly one region", one region the
    default; servers enrolled by a single-use token and a heartbeat, "stale" derived from the last
    beat and never stored. Working, with database tests.
  - a node design (design only): states `enrolling`, `verifying`, `ready`, `degraded`, `offline`,
    `revoked`, and "never infer successful execution merely from a heartbeat".
  - a network's control plane: regions that accept tenants up to a capacity, each region's health
    from its relays' reports.
  - three of them name the operator's sites by short codes.
  - a build runner's design splits the work so that a machine's identity and its outbound link are
    Devagotchi's, and job eligibility, capacity and leases are the scheduler's.

The question: what are a region, a server and a cell, how does a server come to be one the service
may use, and how are its room and health known?

## Decision drivers

- Nothing names a host, a region or a domain in code (the operator's rule).
- Never touch a host the operator did not name (`deploy/SETUP.md` rule 5).
- One way to act on a machine: "Broker owns execution; hub owns coordination; no second scheduler"
  (AGENTS.md).
- The industry's terms, so the screens and the code read the same as Fly.io's, AWS's and Slack's.
- Small now (one server, then two or three), and the same shape at fifty.

## Decision

### 1. The words

| Word | What it is | Its key |
|---|---|---|
| **Region** | A place where servers stand, named for where it is. A customer's space lives in one, chosen for nearness and for where their data may be. | `fleet_regions.id` |
| **Server** (the industry's *node*) | One machine, a VM or a bare-metal host, that the service may put cells or client hubs on. In exactly one region. | `fleet_servers.id`, and the machine it is |
| **Cell** | One hub process with its own Postgres on one server, holding spaces under row-level security ([ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md) decision 1). *Pooled* holds many customers; *dedicated* holds one customer's spaces. It fails alone ("a complete workload ... that does not share state with other cells", AWS). | `fleet_cells.id` |
| **Space** | A customer's tenant (`tenancy_tenants`), the word the product uses. | the tenant id |
| **Client hub** | A whole hub of a client's own, on one of our servers or theirs: not a cell of the service ([ADR 0032](0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md)). | `instances_hubs.id` |
| **The edge** | What answers the service's addresses and sends each request to the cell that holds it ([ADR 0030](0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md)). | — |
| **The control plane** | What keeps all of these and changes them ([ADR 0033](../../commercial/decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md)); the cells are the data plane. | — |

A region holds servers; a server holds cells and client hubs; a cell holds spaces. The words go
into `.ai/lexicon.yaml` with their owner (0028-f).

### 2. Regions are rows the operator makes

`fleet_regions`: its id, its name, its country (ISO 3166-1 alpha-2), its latitude and longitude to
two decimals (for "nearest", ADR 0029), its state, who made it and when. States: `open` (takes new
spaces), `closed` (keeps its spaces, takes no new one), `retired` (holds nothing). Made, opened,
closed and retired in Cloud Admin › Fleet › Regions with `fleet:manage` (ADR 0033), each change on
the home tenant's audit chain. No region id is in source, a config default, a script or an example:
a fresh control plane has no region until the operator makes one.

**Recommended, taken:** a region of our own takes the operator's own short site code, lowercase
(`<site code>`), as his earlier designs already name his sites. A cloud provider's region is
`<provider>-<the provider's own id>` (`aws-us-east-1`, as Neon names its regions), so the id says
who runs it.

**The first region, the operator's to enter:** the home base server's. The CI server, if he adds
it, takes the `lab` role only (point 3), so nothing of a customer lands on it until he gives it
another role; its region is the one he names when he adds it, and no agent picks it for him.

### 3. A server joins as a machine of the service, and is never found or guessed

1. Someone with `fleet:manage` presses **Add a server** under a region. Cloud Admin shows one line
   to run on the server, and the same as cloud-init user data for a VM being made (POA&M 19,
   ai-operated-deployment S13). It installs the `devagotchi` binary and asks to join the service's
   home space, exactly as a person's machine joins their hub: the server dials out, no port is
   opened, a code shows on both sides, and the join is approved on the screen.
2. Approved, the server is a machine of the home space with a `fleet_servers` row: its region, its
   provider (`own` for the operator's hardware, a provider id from the catalog, or `client`), its
   roles, its machine id, its state, who added it. Roles: `cells` (pooled and dedicated cells),
   `instances` (client hubs), `devspaces` (KVM, cloud-edition C10), `edge`, `lab` (nothing of a
   customer).
3. **Its broker is how the control plane acts on it** (ADR 0031): only the commands the runbook
   (`deploy/setup.json`) and the server verbs (`devagotchi server status`, `logs`, `update`,
   `backup`, `restore`, `claim-link`, POA&M 02) name, under a grant scoped to that server, each call
   on the audit chain. A general shell on a server is a grant of its own, with a reason and an end.
4. **The control plane reaches no host the operator did not add,** and holds no SSH key. The AI
   runbook keeps SSH for the very first install, in the operator's own session, as it does today.
5. **Later clouds:** a provider kind `compute` in the provider catalog
   ([platform foundations](../../ops/plans/platform-foundations.md) D1, D2: the facts as
   data, one adapter per provider) whose adapter makes a VM in a provider's region with the join line
   as its user data. From the join on it is a server like any other. ADR 0003's list names the first
   (AWS, Google Cloud, Oracle); which comes first is the operator's.

**The operator's servers, as data:** the home base server, where devagotchi.com runs (roles `cells`
and `edge`); the CI server (role `lab`, in the region he names); the strong VM to come (its region
where its host stands, roles `cells` and `edge`, then the home base's move to it, playback D3). Each
is added by the operator on the screen; no agent adds a server on its own reading of a name.

**What this takes from his earlier designs:** the shape (a server in exactly one region, its state
and capacity as columns, nothing named in code), the single-use enrolment and the "stale" derived
from the last beat, the rule that a beat proves the link and not the work, and the split between the
machine's identity and link (Devagotchi's) and capacity (the scheduler's). It does not take a host
agent of their own beside the broker (considered options).

### 4. Room is measured, and a cell has a budget

- **A server's resources:** the control plane asks each server's broker every minute for its CPU
  count and load, memory, free disk per volume, and whether it has KVM (for devspaces). The hub asks
  and the broker answers: the machine engine makes no request of its own (AGENTS.md). A server's
  room is its resources less a reserve for the host (**recommended, taken:** 2 GB of memory and 15%
  of each disk).
- **A cell's budget:** one limit per measure, the measures of POA&M 63 (spaces, connected machines,
  database size, calls a day). Its headroom is the smallest share left across its measures. A cell
  is `open` while its headroom is above the reserve (**recommended, taken:** 20%, AWS's "buffer"
  below the limits), and `full` below it. The budgets are live settings of the placement rules
  (ADR 0029 point 6), the operator's numbers, each change dated on the chain.
- **Cells are one size per kind of server** ("Cap the maximum cell size and keep cell sizes
  consistent", AWS), so a cell tested at full size is every cell's test.

### 5. Health is read, never assumed

- A server is `down` when its link has been gone 3 minutes (**recommended, taken:** 3), and is
  itself again when it answers.
- A cell is healthy when its hub's `/healthz` answers `ok` on its private address; the control plane
  reads it every minute, with the build it runs.
- A server down, a cell unhealthy, and a cell gone `full` are operator alerts, as updates' are (a
  push, and `operator_alerts` in the control plane's `/healthz`).
- States. A server: `joining`, `ready`, `cordoned` (takes nothing new; Kubernetes's word), `draining`
  (its cells and hubs being moved off), `retired`; `down` beside any of them. A cell: `making`,
  `open`, `full`, `draining`, `closed`.

### 6. The home base is server one and cell one

devagotchi.com's own hub, on the home base server today and on the strong VM when it comes, is the
first server (roles `cells`, `edge`) and its hub the first cell, holding every space made so far, and
it runs the control plane (ADR 0033). **Recommended, taken:** cell ids are `<region>-<n>` from 1, so
the home base's cell is `<region>-1`. The server's broker joins the hub on the same machine, as any
machine joins.

## Considered options

- **The panel reaches servers over SSH with keys it keeps** (one earlier design runs its VM script
  over SSH with a pinned host key). Rejected: a key per server in the panel, outside the grants and
  the audit chain, and a port open on every server. The runbook's SSH stays the operator's, in their
  own session, for the first install only.
- **The operator picks the server for each workload** (an earlier design: "You choose the server …
  Choosing a server automatically, by free capacity, comes later"). Rejected for spaces: the operator
  asked for spaces "made on assigned servers based on region" (2026-12-23), so the control plane
  assigns (ADR 0029); a client hub's server is still chosen by a person (ADR 0032).
- **A host agent of its own beside the broker** (as one earlier design has). Rejected: the broker
  already runs commands under grants, dials out and audits each call; a second agent is a second
  scheduler (AGENTS.md).
- **Finding servers** (a private network's peers, a cloud account's list). Rejected: a host is
  touched only when the operator names it.
- **A cluster scheduler (Kubernetes, Nomad) placing cells.** Rejected now: a cell is one process
  because machines hold live connections to it (ADR 0003), and there are two servers. Reconsidered
  at tens of servers; this table of servers and cells is what such a scheduler would be fed.
- **Regions as a list in code, or our own regions named like a cloud's (`us-south-1`).** Rejected:
  the operator's rule, and an id should say who runs the place.
- **Capacity as a fixed number of spaces per cell.** Rejected: a space with forty machines and one
  with none are not the same load; POA&M 63 names four measures.

## Consequences

- Good: a server is added in minutes from a screen with no key handed over; the operator's own
  hardware, a cloud's VM and a client's server are one kind of thing; every act on a server is on the
  chain; nothing about the estate is in code, so a white-label operator brings their own.
- Costs: the broker gains a resource report (a machine capability, `.ai/patterns/machine-capability.md`);
  the server's broker needs root for the install's steps, so its grant is scoped to the runbook's
  commands; the home base enrolls its own server as a machine of itself.
- Self-hosted core changes only by the resource report, which a self-hoster's machine page can show.
- Reconciles ADR 0007's "Proposed, not decided" line on estate-specific provisioning code: the estate
  is data in the control plane, so no estate-specific code exists in either repository, and the
  provisioning code is the commercial edition's (ADR 0033).

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `fleet::tests::starts_empty`: a fresh control plane has no region, server or cell until someone with `fleet:manage` makes one | new | point 2 |
| `fleet::tests::joins_only_when_approved`: a server's join that was not approved is no server; a refused code leaves nothing | new | point 3 |
| `fleet::tests::grants_are_the_runbooks`: a command outside the runbook's and the server verbs is refused on a server's broker without a shell grant | new | point 3 |
| `fleet::tests::headroom`: the smallest share across measures; `open` above the reserve, `full` below | new | point 4 |
| `fleet::tests::down_after_three_minutes` on a stand-in clock; the alert raised once | new | point 5 |
| The access matrix rows of every `fleet_*` endpoint (`crates/cloud/src/access.rs`) | new | point 2 |
| On devagotchi.com: the home base server shown as server one with its real figures and `<region>-1` as its cell, seen by the operator | new | point 6 |

## The work it creates

- **0028-a** The `fleet` domain in the commercial repository (`crates/cloud/src/fleet/`, sub-domains
  `regions`, `servers`, `cells`; tables `fleet_regions`, `fleet_servers`, `fleet_cells`; endpoints
  and tools, ADR 0033).
- **0028-b** A server's join: the join line with the server's region and roles, the approval on
  Cloud Admin, the scoped grant; core's broker gains a read-only resource report.
- **0028-c** The minute's reads (resources, `/healthz`), budgets and reserves as live settings,
  states and alerts.
- **0028-d** The home base registered as server one and cell `<region>-1` (the operator's act on
  the screen, once 0028-a to c stand).
- **0028-e** The `compute` provider kind with its first adapter, the operator's choice of cloud.
- **0028-f** Region, server, cell, space, client hub, the edge and the control plane in
  `.ai/lexicon.yaml`.

## Accepted with

The recommended answer to each open choice, taken on the operator's word of 2026-12-22; each may be
reversed:

1. Our regions take the operator's short site codes, lowercase (`<site code>`); a cloud's take
   `<provider>-<its id>`.
2. The CI server takes the `lab` role only, so no customer lands on it; its region is the
   operator's to name when he adds it.
3. Servers join through the machine link and their brokers; no SSH from the control plane.
4. A cell is `full` below 20% headroom; a host keeps 2 GB of memory and 15% of each disk.
5. A server is `down` after 3 minutes without its link.
6. Cell ids are `<region>-<n>`; the home base's is `<region>-1`.

## Sources

Read 2026-12-23; the whole list, with the operator's earlier designs, is the commercial repository's
provisioning sources.

- AWS Well-Architected, *Reducing the Scope of Impact with Cell-Based Architecture* (2023-09-20):
  what a cell is, cell sizing ("Cap the maximum cell size and keep cell sizes consistent"), cell
  placement and its buffer:
  https://docs.aws.amazon.com/wellarchitected/latest/reducing-scope-of-impact-with-cell-based-architecture/what-is-a-cell-based-architecture.html,
  .../cell-sizing.html, .../cell-placement.html
- Fly.io, regions and Machines placement ("You don't get to pick particular servers"; "we can run out
  of capacity in particular regions"): https://docs.fly.io/reference/regions,
  https://docs.fly.io/machines/guides-examples/machine-placement
- Neon, regions (ids such as `aws-us-east-1`): https://neon.com/docs/introduction/regions
- This repository: ADR 0003, ADR 0007, [cloud edition](../../commercial/plans/cloud-edition.md),
  [platform foundations](../../ops/plans/platform-foundations.md) D1 and D2,
  [AI-operated deployment](../plans/ai-operated-deployment.md) S13, POA&M 02, 19 and 63.
