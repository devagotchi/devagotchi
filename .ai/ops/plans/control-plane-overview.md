---
status: implemented
category: ops
type: plan
updated: 2026-12-25
---

# The control plane's overview: the service at a glance, ready or not

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-12: "true friendly UI that allows us to see overview of
  devagotchi as a commercially offered product. That we can properly extend and grow and offer
  more and more. The UI has to be truly engaging optimized and properly useful and intuitive and
  stylized properly have interactions and tooltips and popup modals UI organized by tabs and
  that represents the well organized code as files and folders."
- PR: increment 389
- Objective: Operator, Overview opens on **Get the service ready**: Google sign-in, email, who
  gets in, plans and prices, payments (where the edition has Billing), staff, each ready or to
  do from the engine (`tenancy_service_get`), each opening its guide (Google and email: the steps
  and the redirect address to copy, in a dialog) or the tab where it is done; then **How it
  runs**: the build customers use, customer isolation, sign-in ways, email, the team, each with
  a tooltip; then the customers and usage already there. The console's tabs stay the folders of
  `ui/src/routes/(app)/tenancy/` and the engine's sub-domains of `engine/hub/src/tenancy/`
  (`service/` is new beside `plans/`, `console/`, `operator/`).
- Next: the same pattern on every domain's first tab (Machines, Connections, Billing), and a
  service-wide timeline of what changed.

| Milestone | Task | Acceptance evidence | State |
|---|---|---|---|
| V1 | `tenancy/service/` (model, http): `tenancy_service_get` for staff | `cargo check` (all targets), bebop | done |
| V2 | `overview/Setup.svelte` (checklist, Google and email dialogs), `overview/Health.svelte` (tooltips), on the Overview | UI check (0 warnings), lint, build | done |

**DELIVERY INCOMPLETE until the operator uses it on app.devagotchi.com.**
