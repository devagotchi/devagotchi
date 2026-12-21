---
status: done
area: hub-tenancy
kind: plan
updated: 2026-12-11
---

# Plans and prices: kept in Postgres, edited on the console

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-11: "UI driven and built like a proper commercial
  service"; "editing a json are you fucking serious". The hub's plans and prices were the site
  file's `plans`, changed only on the server.
- PR: increment 388
- Objective: Operator, **Plans & prices**: each plan's name, price, id, limits (a number,
  unlimited, or the hub's own), what it gives, and which one new customers start on; add,
  remove, save. Saved in Postgres (`tenancy_plans`, migration 0057) and in force at once for
  every reader of the site's plans (limits, the default plan, the landing page, the console),
  because the site cell lays them over the site it read (`SiteCell::set_plans`), file reloads
  included. Until an operator saves, the site file's plans stand.
- Non-goals: prices charged through Stripe or PayPal (billing B2, [billing](../../areas/hub-tenancy/billing.md)).

| Milestone | Task | Acceptance evidence | State |
|---|---|---|---|
| P1 | `tenancy_plans`, `Accounts::{stored_plans, save_plans}`, the site cell's overlay, the plan rules shared with the site file (`site::plans::check_plans`), loaded at start | `cargo check` (all targets), bebop | done |
| P2 | `tenancy_plans_get` (staff), `tenancy_plans_set` (operators); the Plans & prices tab | UI check, lint, build (`build/tenancy/plans.html`) | done |

**DELIVERY INCOMPLETE until plans are edited on app.devagotchi.com.**
