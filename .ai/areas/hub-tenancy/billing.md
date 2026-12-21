---
status: active
area: hub-tenancy
kind: plan
updated: 2026-12-11
---

# Billing: payment providers connected from the console, subscriptions that move plans

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-11: "billing should be smart and properly have UI that
  allows me to connect like any commercial app does now ... paypal, stripe, i should have UI that
  allows me to add them ... properly nested canonically aligned platform industry strict
  practices that has friendly easy to use UI for managing this product effectively for
  customers"; keys "never brought back to the frontend but properly saved to vault on postgres".
  It is the cloud edition's C4 ([cloud edition](../product/cloud-edition.md)); editions.md puts billing in
  the private repository, `devagotchi/devagotchi-cloud`.
- PR: B0 in core, increment 379; B1 onwards in the cloud repository.
- Objective: an operator connects Stripe and PayPal (more later) from the console; their keys
  are sealed in the hub's Postgres and never answered to a browser; the site's plans map to each
  provider's prices; a customer upgrades through the provider's checkout and manages the
  subscription in its portal; verified webhooks move the customer's plan (paid on start, back
  on cancel), each event processed once and shown; invoices are visible to both sides.
- Non-goals: taxes and invoicing of our own (the providers do it); usage-based metering (after
  B4); more providers than Stripe and PayPal in the first milestones.

## Design

- **One contract, one adapter per provider** (`crates/billing` in the cloud): connect (check
  the keys with the provider), checkout (a URL for a plan and a tenant), portal (a URL for the
  customer), webhook (verify the signature, map the event), cancel. Stripe: secret key and
  webhook signing secret, test or live by the key. PayPal: client id and secret, webhook id,
  sandbox or live.
- **The vault**: each key sealed with the hub's own key, bound to its name
  (`billing:<provider>:<field>`, `HubHandle::seal`); only the sealed form is stored; the
  console shows a hint (`…4f2a`), never the key.
- **Tables** in the hub's Postgres, `billing_*`, migrated by the cloud under its own history
  table: providers, price maps (plan ↔ provider price), subscriptions, events (each webhook
  event id kept once).
- **Plans move through core** (`HubHandle::set_plan`, basis `paid`, by `billing:<provider>`).
- **UI**: a `billing/` route folder the cloud lays into core's app at build (deploy/Dockerfile
  copies core's `ui/` then the cloud's routes), so the navigation shows it from its `meta.ts`
  with tabs Overview, Providers, Plans & prices, Subscriptions, Invoices, Events; a customer's
  Plan page for upgrading and managing the subscription.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| B0 | Core's seams for an edition (`HubHandle`): the person signed in and their tenant, the store, the vault (`seal`, `open`), the plans and `set_plan`; `Extensions::with_migrations`, the edition's own tables made at start after the hub's; `api_codegen::client`, an edition's typed browser client written as core's are | none | `tenancy::web::tests::edition` on Postgres | done locally (increment 379) |
| B1 | Cloud: `billing` providers connected from the console (Stripe, PayPal), checked with the provider, keys sealed; the `billing/` UI folder laid into core's app at build; Overview and Providers tabs | B0 | provider tests against recorded answers; the UI's checks; the image in core's stack | next |
| B2 | Plans & prices: the site's plans mapped to each provider's prices | B1 | the same | planned |
| B3 | Checkout and the customer portal; the customer's Plan page | B2 | the same | planned |
| B4 | Webhooks (verified, once each) moving plans; Subscriptions and Events tabs | B3 | webhook tests with the providers' signatures | planned |
| B5 | Invoices, for the operator and the customer | B4 | the same | planned |

## Risks and approved decisions

- Keys are secrets: sealed at rest, never logged, never answered; a provider's test and live
  keys are told apart and shown so.
- A webhook is trusted only after its signature checks out, and is applied once (its event id).

## Delivery

Implementation: B0. Validation: compiled locally (no local Postgres today); CI's hub-postgres
runs the edition test. **DELIVERY INCOMPLETE: B0 NOT MERGED; B1 TO B5 NOT STARTED**
