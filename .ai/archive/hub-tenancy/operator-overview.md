---
status: done
area: hub-tenancy
kind: plan
updated: 2026-12-11
---

# The operator console's overview

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-11: "different dashboards, and then the overview dashboard";
  "the boring predictable file folder strict patterns should be leading to having routes
  generated at build that properly group taxonomy and have tabs, and sub-features properly
  listed for us to absorb visually". The console (#376) opened on a table of customers, with
  usage only on the Rust `/operator/usage` page.
- PR: increment 381
- Branch / baseline: `increment-381/operator-overview` from `main` at `9bfcd4fd`
- Objective: `/tenancy/overview`, the console's first tab: customers (in, waiting, on a paid
  plan, comped), AI calls and failures over 7, 30 or 90 days, customers active in the range, the
  plan mix, the busiest tools across every customer and the most active customers; waiting
  customers lead to the Customers tab. Staff read usage (`tenancy_usage_get`), as they read
  the rest of the console; changing anything stays an operator's.
- Non-goals: revenue and subscriptions (billing B3 to B5, [billing](../../areas/hub-tenancy/billing.md)); a chart
  library (meters and figures from ColdLight); deleting `/operator/usage` (O5 of
  [the operator console](../../areas/ui/operator-console.md)).

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| V1 | `tenancy_usage_get` reads for staff too (`roles::staff`) | staff roles | `tenancy::web::tests::roles` (staff read usage: 200), on Postgres in CI | done |
| V2 | `(app)/tenancy/overview`: `OverviewView`, words, recorded usage, stories, tests; the console's first tab | V1 | `OverviewView.test.ts` (7); `AppNav.test.ts`, `CustomersView.test.ts` updated for the tab; `npm run check`, `lint`, `test` (278), `build` (`build/tenancy/overview.html`) | done |

## Validation

Local: `cargo check -p devagotchi-hub --all-targets`, bebop (and its map), focused tests
(`tenancy::operator`, `api::`), the UI's check, lint, test and build. The Postgres suites run in CI.

## Risks

- Staff now read every tenant's usage figures. They already saw every customer on the console;
  usage adds call counts, not content.

## Delivery

Implementation: V1, V2. Validation: local as above; CI is the full gate. Push and PR: this
increment. Main: not yet. **DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
