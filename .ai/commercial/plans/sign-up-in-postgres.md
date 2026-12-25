---
status: implemented
category: commercial
type: plan
updated: 2026-12-25
---

# Who gets in: an operator's switch, kept in Postgres

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-11: "UI driven and built like a proper commercial service";
  "why are we not properly integrating with postgres". Whether a new customer is in at once or
  waits for an operator was the site file's `early_access.mode`, changed only on the server.
- PR: increment 387
- Objective: Operator, Customers: "Who gets in: Everyone, at once / Only those I let in", saved
  in Postgres (`hub_settings`, `tenancy.sign_up`) and in force at once; the site's own setting is
  the default until an operator chooses. Next, the same for plans and prices, then the site's
  words and pages.

| Milestone | Task | Acceptance evidence | State |
|---|---|---|---|
| S1 | `tenancy.sign_up` (live settings, page-only), `HubConfig::sign_up` and `Accounts::sign_up` over the site's; every reader moved to them | `cargo check` (all targets) | done |
| S2 | `tenancy_sign_up_set` (operators), the Customers page's switch | UI check, lint, build | done |
| S3 | Plans and prices in Postgres, edited on the console | | next |

**DELIVERY INCOMPLETE until the switch is used on app.devagotchi.com.**
