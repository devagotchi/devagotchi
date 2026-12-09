# Comped plans and usage: friends and family on a paid plan, and what everyone uses

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-12-08: "let friends and family have 'free' where we
  track the costs and actual usage so we can improve its usage and offering"; "a tier that
  works like paid", with "internal views for enhancing and growing their product"; "get it
  built"; "plan it out and implement it".
- PR: not_created
- Branch / baseline: `increment-362/comped-plans-and-usage` from main `8047c643`
- Objective: a hosted hub's operator can put a person on a paid plan for free (comped), for a
  cohort such as friends and family, until a day or for good, and see what every tenant
  actually uses, a day at a time and tool by tool, grouped by plan, basis and cohort. That is
  the data the cloud's cost to serve and its panel build on.
- Non-goals: billing (Stripe, the cloud's C4); cost to serve and the panel's views (the cloud,
  C18 below); metering machine connection time and storage (the next metering task); any
  call's arguments or output in usage (never: counts, bytes and time only).
- Canonical architecture / related plan: [cloud edition](cloud-edition.md) C4, C16, C18;
  [editions](../docs/editions.md): tenant plans and `/operator` are the tenancy domain's
  (this repository); billing and cost are the cloud's.

## How real products do it, and what this builds

1. **A plan is what a tenant gets; its basis is how it is held.** The plan stays a plan id
   from the site (`site.json` `plans`). The basis is `standard` (the operator's or the site's
   default, as before), `comped` (given free) or `paid` (a billing system set it: the cloud,
   later). A comped plan names its cohort (`friends-and-family`), a note (why, who asked) and
   when it ends; once it ends the tenant is on the site's default plan, with no job to run.
   This is how billing systems hold complimentary accounts: the same plan and the same code
   paths as paying customers, counted apart.
2. **Usage is metered per tenant, per day, per tool**: calls, errors, argument and answer
   bytes, estimated tokens and time, from the cost every MCP call already computes
   (`devagotchi_mcp::cost::call`). Through the analytics queue and writer, so a call is never
   slowed and a full queue drops and counts. Only counts: never what a call said.
3. **The operator sees it** on `/operator/usage`: totals by basis, plan and cohort; each
   tenant's use with its plan and basis; each tool's calls and how many tenants use it.
   `/api/v1/operator/usage` gives the same as JSON for the cloud's panel.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| M1 | Plan basis, cohort, note and end on `tenancy_access` (migration 0055); `Grant` and `Basis` in `tenancy/access/model.rs`; a comped plan that ended reads as the default plan; the operator's plan form sets all of it, recorded in both chains | none | `tenancy::tests::grants` | in progress |
| M2 | `analytics_usage` (migration 0055), hub-scoped like the other `analytics_*` tables; `Analytics::usage` from `mcp/handler.rs`; the writer sums a batch and adds it to each day's row | none | `ops::tests::usage` | in progress |
| M3 | `/operator/usage` and `/api/v1/operator/usage`: totals by basis, plan and cohort, per tenant, per tool; 404 to anyone but the operator; copy in the site (`messages.json` `usage`, `operator.grant`) | M1, M2 | `tenancy::web::tests::operator`, `ops::tests::usage` | in progress |
| M4 | Validate and publish: the hub suite on Postgres, bebop, api-codegen check, e2e | M1 to M3 | PR, CI green | pending |
| C18 | In the cloud: cost to serve per tenant and per plan and cohort (shared cost split by usage, direct cost exact) and the panel's views, on the JSON above | M3 | cloud tests | pending |

## Risks and approved decisions

- Approved by the operator 2026-12-08 ("get it built", "plan it out and implement it").
- Privacy: usage keeps counts, bytes and time per tenant and tool, no arguments, no output,
  no address. The operator page already reads across tenants; this adds totals only.
- Storage: one row per tenant, day and tool used; kept like `analytics_daily`.
- Metering counts only where the operator's analytics count (`HubConfig::counts_visits`: a
  hosted hub with analytics on). A self-hosted hub meters nothing.

## Verification receipts

Recorded in the PR.

## Delivery

Implementation: in progress. Validation: pending. Push: not_verified.
PR: not_created. Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
