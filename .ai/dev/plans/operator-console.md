# The operator console, and the app's navigation

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-10: "the UI and experience i have right now is bullshit"; "if I
  have the role I should be able to be a customer and access the admin panel via a link that
  appears only for those with the proper role(s)"; a "clear UI to manage this as a true
  commercial service". The Svelte app had no shell: each page stood alone, with no navigation
  and no "who am I" (ui.md U3 was never built), and the operator's pages were Rust-string HTML,
  which ui.md says are converted, never extended.
- PR: increment 377
- Branch / baseline: `increment-377/console` from `main` at `4331504d` (staff roles, #375)
- Objective: the app's navigation, built from the domains' `meta.ts`, showing each person the
  domains they may see (the operator console to the hub's staff alone) and who is signed in;
  the operator console in Svelte on ColdLight: customers (let in, plan, comped for a cohort
  until a day) and staff (one-time role links, taking a role away), on typed endpoints.
- Non-goals: deleting the Rust `/operator` page in this increment (it stays until the console
  is used; the account page and the role link now lead to the console); usage and analytics in
  Svelte (next); the website.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| O1 | `tenancy/console/` (model, service, http): `tenancy_console_get` for staff; `tenancy_admit`, `tenancy_plan_set`, `tenancy_role_link_make`, `tenancy_role_remove` for operators; `identity_session_get` for the navigation | staff roles | `tenancy::console::tests::endpoints` on Postgres; the API's pattern tests | done |
| O2 | The app's navigation (`(app)/AppNav.svelte`, `shell.ts`): domains from `meta.ts` (`import.meta.glob`), `audience: "staff"`, the current domain's tabs, who is signed in, the account and settings links | O1 | `AppNav.test.ts`, its stories | done |
| O3 | `(app)/tenancy/customers` and `(app)/tenancy/staff`: views, words, recorded fixtures, stories for every state, tests | O1 | `CustomersView.test.ts`, `StaffView.test.ts`; `npm run check`, `lint`, `test`, `catalog:check`, `build` | done |
| O4 | The account page's link and the role link lead to `/tenancy/customers` | O3 | `tenancy::web::tests::{roles, operator}` | done |
| O5 | Delete the Rust `/operator` page, its forms and Staff section, once the console is in use | O3 | its tests moved to the console's | next |

## Delivery

Implementation: O1 to O4. Validation: local; CI is the full gate. Push and PR: this increment.
Main: not yet. **DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
