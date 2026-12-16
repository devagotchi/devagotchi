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

## Early-access grant acceptance (increment 413)

An operator can create a plan, assign it while a customer waits, then admit them with one click. Admission keeps the current assignment in the same transaction. Editing the cohort of a comped grant must preserve its UTC end date and the operator's note. The console endpoint test follows this workflow on Postgres and checks that only an operator receives the note. The customer view test exercises the edit dialog.

The grant already identifies the tenant, plan, basis, optional cohort and expiry. The server records the acting operator and time. These fields let the founder find a pilot cohort and see when access returns to the default plan without asking the customer for more information.

**Open commercial decision.** Saving the plan catalog replaces its definitions. A grant refers to a plan ID, and the catalog audit entry records IDs. If a pilot should keep an earlier price or set of limits after the catalog changes, the service needs a durable reference to those terms. Decide whether edits apply to existing grants before promising grandfathered terms. Stripe similarly identifies features by stable keys and gives a changed recurring amount its own price. [Feature entitlements](https://docs.stripe.com/billing/entitlements) and [price changes](https://docs.stripe.com/products-prices/manage-prices#create-a-price).

## The customer record, researched (2026-12-14): proposed, awaiting the operator

The operator, 2026-12-14: manage customers, offer early access and custom plans, and have the UI
"capture the senior dev minimal required inputs ... that give us unexpected capabilities even
later". What the record holds today, read against how subscription services keep it:

- **Limits are checked by key, never by plan name** (`site::LIMIT_KEYS`, `access.rs`). This is the
  entitlement pattern the references recommend; keep it.
- **Each customer's access is a record**: `tenancy_access`, with state (waiting or admitted),
  plan, basis (`standard`, `comped`, `paid`), cohort, note, end date and who admitted them.
  Early access and comped pilots are already expressible.

Four gaps, each cheap to capture now and costly to recover later. None is built until the
operator decides.

| | Gap | Proposal | Decision it needs |
|---|---|---|---|
| C1 | A plan's features are lines of text, so nothing can be switched on per plan | Features get stable keys (`key`, `label`), checked by key like the limits | none beyond this plan |
| C2 | A custom deal needs a whole new plan | Per-customer overrides on `tenancy_access` (limits and feature keys over the plan's), set in the customer dialog and kept in the audit | whether staff may set them or only operators |
| C3 | Saving the plans changes every customer on them (the open decision above) | Plans get versions; a grant names the version it was given; an edit makes a new version, and existing customers move only when the operator moves them | whether edits apply to existing grants |
| C4 | Nothing is kept from sign-up | At account creation, server-side: the referrer's host, the landing path, `utm_source`, `utm_medium` and `utm_campaign` (first touch), the terms version accepted and when, and the browser's locale and time zone. No address beyond what visits keep; deleted with the account | privacy: what is kept, and whether the privacy page says so first |

Lifecycle stages (signed up, first machine, first AI app, active) need no new capture. They are
read from the activity stream once E2's producers write them. That is why the stream keeps facts
and who acted, not sentences (sessions-and-events E1).

Later, not now: staff seeing a customer's view, which the references keep read-only,
time-limited and audited.

References (vendor guidance, not standards):
- entitlements apart from plans, with custom deals as overrides: [Stigg](https://www.stigg.io/blog-posts/the-engineers-guide-to-entitlements-what-they-are-and-why-your-current-setup-isnt-enough), [Schematic](https://schematichq.com/blog/entitlement-management-system);
- grandfathering by versions: [Chargebee](https://chargebee.com/docs/billing/2.0/entitlements/grandfathering-entitlements);
- first-touch attribution kept server-side at sign-up: [Definite](https://www.definite.app/blog/simple-sign-up-attribution);
- read-only, audited impersonation: [Pigment](https://engineering.pigment.com/2026/04/08/safe-user-impersonation/).

## Delivery

The early-access correction builds on increment 412. The customer view tests and the full-router Postgres test pass locally. The latter creates a custom pilot plan and verifies its ID, basis, cohort, expiry and operator note after admission. The broader Windows end-to-end probe reports an unexpected MCP tool, `ai_cli_install`, introduced in #400.

**DELIVERY INCOMPLETE. The grant correction is local.**
