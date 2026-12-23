---
status: accepted
areas: [deployment, commercial, machines, product]
decides: Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand.
date: 2026-12-23
---

# ADR 0031: Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand

Status: accepted on 2026-12-23, on the operator's words: "our commercial build needs to actually
provision accounts and be able to have them get made on assigned servers based on region"
(2026-12-23), and, the same day, "the bare minimal processes as identified and then the AI deployment
process to test". Its open choices take the recommended answer ("we are in pre-release just build it
if its wrong we fix it", 2026-12-22), listed under "Accepted with". With
[ADR 0028](0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md),
[ADR 0029](0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md)
and [ADR 0030](0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md). Work items are
0031-a and on until the POA&M numbers them.

## Context and problem statement

- The operator, 2026-12-18 ([AI-operated deployment](../plans/ai-operated-deployment.md)):
  "machine code tailored so AI can trigger … made clear to AI to not make assumptions but to get
  direct input for specific fields such as the domain". The runbook's inputs have classes (`ask`,
  `page`, `shown-once`, `derived`, `exposed`, decision A2), and its steps are data
  (`deploy/setup.json`).
- His notes (2026-12-23) record that he expects the claim "to lead straight into the suite: the
  site, the ops panel, and provisioning hubs for customers to test".
- Cloud-edition C5, "Provisioning at scale", is not started; its extension-point table gives the
  cloud "provisioning, quotas, deletion with export" in place of core's "create on first connect".
  The commercial binary's `main.rs`: "Provisioning (C5) replaces `TenantHooks` here, in its own
  module, next." [ADR 0007](../../product/decisions/0007-core-and-enterprise-boundary.md) M3 names "a provisioning adapter
  trait in core".
- Core makes a space in one transaction through one door, `tenancy::store::make_tenant_in`: the
  tenant's row, its random address on the suffixes, the first event of its chain, its access by the
  sign-up rule or the invite, inside the transaction that makes the person's account.
- AGENTS.md: "Broker owns execution; hub owns coordination; no second scheduler", and the board's
  "claim/fence/heartbeat" protocol where work is leased.

The operator's earlier designs already hold the parts (each with its place in the commercial
repository's provisioning sources):

- An earlier console: durable jobs taken `FOR UPDATE SKIP LOCKED`, a lease owner and a lease end, a
  most-attempts number, one live job per target, idempotency keys, a fenced finish, and an
  idempotent per-tenant silo with rollback of its network pieces. Working, single host.
- An earlier platform: deployments as desired state with generations, immutable events, an outbox, a
  fenced dispatch "ambiguous after a process crash … recovered through provider observation", and
  operations where "a panel restart turns what it left behind into unknown". Partly built.
- An earlier operator plane: a provider contract `Provision`, `Suspend`, `Resume`, `Deprovision`,
  `Health`, every step recorded in the operator's log. Working against stand-ins.
- A per-customer database script, re-runnable, "refusing silent reassignment".

The question: what does provisioning an account make, who does it, and how does it survive a crash,
a retry and a second click, visibly?

## Decision drivers

- Nothing by hand: a person names a server and approves its join (ADR 0028), and everything after
  is the control plane's.
- Every step is safe to run twice and safe to resume after a crash.
- Every step is on the audit chain and on a screen, live.
- The cell's own hub makes what is in the cell; nobody reaches into a cell's database from outside.
- No secret in a job's record or the conversation.

## Decision

### 1. What provisioning a space makes

The `space` job, its steps in order:

| Step | What it makes | Where | Done when |
|---|---|---|---|
| `place` | the region and the cell (ADR 0029), `placement_spaces` as `placing` | control plane | the row names a cell that is `open` |
| `space` | the space and its owner's account, through core's one door: the tenant row, its random name on the suffix, the first event of its chain, its access by the rule or the invite; the username address where the plan includes it (ADR 0027's `address.kinds`) | the cell, through its hub | the cell answers the space by its id |
| `address` | every host of the space in the route table (ADR 0030) | control plane | the published table's version holds them |
| `directory` | the space's logins in the directory (ADR 0030 point 7) | control plane | each login's keyed hash names the cell |
| `mcp` | nothing new: it asks `https://<host>/.well-known/oauth-protected-resource/mcp` through the edge, which is the address's first visit and so brings its certificate (ADR 0030 point 4) | through the edge | the document names `https://<host>/mcp` over a trusted certificate |
| `placed` | `placement_spaces` as `placed`; the journey's `own_space` step is the cell's (ADR 0027 point 4) | control plane | the row says `placed` |

Its database is the tenancy model's: a pooled space is rows in its cell's shared Postgres under
forced row-level security (decision 1 of 2026-12-06,
[ADR 0023](../../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md));
a dedicated cell's space is the same rows in that cell's own Postgres; a client hub has its own
database by its own install (ADR 0032). Never a schema or a database per pooled space.

### 2. The other jobs

| Job | What it does |
|---|---|
| `cell` | makes a cell on a server: the runbook's install (`deploy/setup.json`) with the cell's inputs, run through the server's broker; the cell registered in `fleet_cells`; its health read until `open` |
| `move` | ADR 0029 point 7's five steps |
| `instance` | a client's hub, ADR 0032 |
| `activate` | a suite service for one space on its first use (a devspace, the suite's vault, the chat route): ADR 0029 point 5 |
| `retire` | a space's deletion, its export handed to its owner first (C2c, commercial-launch 9.2) |
| `backfill` | once: a `placement_spaces` row for every space made before this decision, all in the first cell |

### 3. A job is rows, leased and fenced

- `provisioning_jobs`: its id, kind, subject, idempotency key (unique per kind), state (`queued`,
  `running`, `waiting`, `failed`, `cancelled`, `done`), attempts, lease owner and lease end, the last
  error, who asked and when. `provisioning_steps`: the job, the step's order and name, its state,
  start, end, outcome and detail. One live job per subject.
- A worker in the control plane leases the next runnable job with `FOR UPDATE SKIP LOCKED` and a lease
  of 60 seconds, renewed while it works, and fenced: a worker whose lease lapsed cannot write the
  step's end (the board's claim, fence and heartbeat; the earlier console's job table). It runs one
  step, writes its outcome, and goes on.
- **Recommended, taken:** these rows and this worker, in the control plane's Postgres, and no
  workflow engine (considered options).

### 4. Every step observes first, and makes only what is missing

- A step reads whether what it makes is there, by ids the job fixed when it began (the space's id,
  the account's id, the cell), and makes only what is missing. So a step whose outcome is unknown
  after a crash is observed, not blindly done again (the earlier platform's "recovered through
  provider observation").
- A failed step is tried again after 1, 10 and 60 seconds (**recommended, taken:** 3 tries), then the
  job is `failed` with the step and its reason in plain words, an operator alert is raised once, and
  Cloud Admin offers Retry and Cancel.
- The same request twice is one job: its idempotency key is the sign-up's id, the invite's use, the
  order's id or the move's request.

### 5. Through the cell's own hub and the server's own broker

- A step that changes a cell calls **that cell's hub**: the commercial binary on every cell carries
  the provisioning endpoints (in place of core's `TenantHooks`, as its `main.rs` says), which use
  core's one door through the extension API. The control plane calls them over the private network
  with a client certificate of its own (C9's mutual TLS, the other way). Nothing reaches into a cell's
  database from outside.
- A step that changes a server runs through **that server's broker** (ADR 0028 point 3): only the
  runbook's commands and the server verbs.
- **Recommended, taken, the fast path:** when the space's cell is the control plane's own (the
  first cell today), the `space` step runs in the sign-up's own request, through the same door and with the job's
  rows in the same transaction, so the person lands on their Home at once; the steps after it go on in
  the worker. On another cell, the person's page shows the job's steps until it is `placed` (seconds).

### 6. On the chain and on the screen

- Each step's start and outcome is a line on the home tenant's audit chain,
  `provisioning.<kind>.<step>`, with the job and the subject and never a secret, as `updates.changed`
  is. The cell's own chain records what it made (`tenant.created`, as today).
- Cloud Admin › Fleet › Jobs lists every job with its steps, live over the account's event stream
  (ADR 0008, 0017); a space's Placement tab shows its own (ADR 0033). The same are MCP tools
  (`provisioning_jobs_list`, `provisioning_jobs_get`, `provisioning_jobs_retry`,
  `provisioning_jobs_cancel`), so the operator's AI sees and retries what the screen does.

### 7. A secret in a job

A step's detail never holds a secret. A secret the service holds for its own servers (the registry
token that pulls the commercial image) is sealed in the control plane's one vault
([ADR 0022](../../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md) point 7) and written
to a server by its broker as a 0600 file. A secret only a person may give (a client's own registry
login, their DNS token) is a `page` input (A2): the job waits as `waiting` with a link to the page
where they type it.

## Considered options

- **A workflow engine (Temporal, Cadence).** Rejected: a service to run and keep, for jobs of a few
  steps that Postgres rows and a lease carry, as the operator's own console already does.
- **Infrastructure as code from the panel (Terraform, Ansible).** Rejected: a second record of what
  exists, and keys in the panel.
- **cloud-init alone.** Rejected: nothing to observe or resume once it has run; kept only to start a
  server's join (ADR 0028).
- **SQL from the control plane into a cell, or SSH to its server.** Rejected: the cell's hub owns its
  rows, its door and its chain; SSH is outside the grants (ADR 0028).
- **Desired state with reconciliation for every kind** (the earlier platform's generations). Kept where it
  fits: a hub's version is desired state already (the updates handshake's `wish.json`, ADR 0032).
  Rejected for spaces: a space is made once, and named steps are what a person reads on the screen.
- **Making every space synchronously in the sign-up.** Rejected for remote cells: a slow cell would
  hold the sign-up, with no retry.
- **Jobs as AgenticFF tickets.** Rejected: the board coordinates agents' work; a step is machine work
  with its own lease. A failed job may open a ticket on the support board later.

## Consequences

- Good: "provision accounts on assigned servers" is a record a person can read step by step; a crash
  or a double click leaves one space; the operator's AI can run and retry what the screen can.
- Costs: the cell's provisioning endpoints and the control plane's client certificate; the fast path
  is a second way into the same door, held to it by one test; every step's observation is code to
  write.
- Core keeps its door and gains, at most, the adapter trait of ADR 0007 M3; the jobs are the
  commercial edition's.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `provisioning::tests::twice_is_once`: the same key asked twice, one job and one space | new | point 4 |
| `provisioning::tests::crash_after_each_step`: the worker stopped after each step, resumed, one space, every host, one chain line per step | new | points 3, 4 |
| `provisioning::tests::a_lapsed_lease_cannot_finish` | new | point 3 |
| `provisioning::tests::three_tries_then_failed`: its reason kept, the alert raised once, Retry finishing it | new | point 4 |
| `provisioning::tests::the_fast_path_is_the_door`: a space made in the sign-up and one made by the worker hold the same rows | new | point 5 |
| `provisioning::tests::no_secret_in_a_step` | new | point 7 |
| A cell refuses a provisioning call without the control plane's certificate | new, with C9 | point 5 |
| The access matrix rows of every `provisioning_*` endpoint | new | point 6 |
| `tests/m1_journey_browser.py`: a sign-up lands on Home and its job shows `done` in Cloud Admin | extended | points 1, 6 |

## The work it creates

- **0031-a** The `provisioning` domain in the commercial repository: jobs, steps, the worker, its
  lease and fence, retries, alerts, endpoints and tools.
- **0031-b** The cell's side: the provisioning endpoints in the commercial binary on every cell,
  through core's door (replacing `TenantHooks`), the control plane's client certificate; core's
  adapter trait where core must call out (ADR 0007 M3).
- **0031-c** The `space` job and its fast path in sign-up and first connect.
- **0031-d** The `cell` job: the runbook's install through a server's broker.
- **0031-e** The `backfill` job for the spaces made so far.
- **0031-f** Jobs on Cloud Admin and on the event stream (with ADR 0033).
- **0031-g** The `retire` job with the owner's export (with commercial-launch 9.2).

## Accepted with

The recommended answer to each open choice, taken on the operator's word of 2026-12-22; each may be
reversed:

1. Jobs are rows in the control plane's Postgres, leased with `SKIP LOCKED` and fenced; no workflow
   engine.
2. Each step observes first and makes only what is missing.
3. A step is tried 3 times, after 1, 10 and 60 seconds, then the job fails with its reason and an
   alert.
4. A space on the control plane's own cell is made in the sign-up's request; elsewhere the person's
   page shows the job until it is placed.
5. The registry token for our own servers is sealed in the control plane's vault and written by the
   broker; a secret only the client holds waits for their own page.

## Sources

Read 2026-12-23 (with what each supports, in the commercial repository's provisioning sources,
`docs/provisioning-sources-2026-12-23.md` in `devagotchi/devagotchi-cloud`):

- AWS, cell-based architecture, control plane and data plane (the control plane provisions, moves and
  monitors cells):
  https://docs.aws.amazon.com/wellarchitected/latest/reducing-scope-of-impact-with-cell-based-architecture/control-plane-and-data-plane.html
- Neon, architecture overview (start-compute and create-branch as asynchronous control-plane
  actions): https://neon.com/docs/introduction/architecture-overview
- Fly.io, Machines placement and Create Machine (placement is best effort: "it's on you to retry
  requests and ensure they go through"): https://docs.fly.io/machines/guides-examples/machine-placement,
  https://docs.fly.io/api/machines/machines/create-machine
- The operator's earlier designs: the console's job table and fenced finish, the idempotent silo, the
  desired-state deployments, the provider contract, the per-customer database script (each listed
  with its place in the commercial repository's provisioning sources).
- This repository: [AI-operated deployment](../plans/ai-operated-deployment.md) A2, `deploy/setup.json`,
  cloud-edition C5 and C9, ADR 0007 M3.
