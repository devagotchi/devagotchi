# Launch: the Devagotchi look, claim in the UI, machines through the plugin, the chat overlay

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-12: "I do not care if I have to break app.devagotchi.com, I
  want it right for launch." In full: machines added by an AI go through each client's
  marketplace plugin (Claude first): the AI sends the person to the browser, the request queues
  on the dashboard and by email, and the phone pulls the UI through the installed app. The UI
  gets surface material: unique flat vector 2.0 visuals in co-located code; tooltips, popup
  modals, motion and effects, organised and clearly named for app-wide use. Svelte 5 runes,
  SvelteKit, SvelteFlow and motion set up properly, for easy-to-absorb visuals and logs, with a
  tailored phone version. Colours **#A8370B, #68E4AD, #C5EF5D, #E66570**. References created and
  kept co-located. The commercial version is claimed in the UI itself, an AI may paste the claim
  link in chat with plain words that the claim code is only an installation formality, and the
  built-in admin password must be changed at first login. Signing in to the cloud opens a
  friendly dashboard with charts in the Devagotchi theme, the base of a hypermodular matrix
  later. Code co-located, boring and repeated, so the build's tabs read as a taxonomy. The
  commercial version offers a chat overlay with its dashboard.
- Objective: each milestone below, merged and running on app.devagotchi.com.

## Milestones

| Milestone | What | Where it lives | State |
|---|---|---|---|
| L1 | **The Devagotchi theme**: the four colours as ColdLight palette ramps (ember #A8370B, mint #68E4AD, lime #C5EF5D, coral #E66570) mapped to the semantic colours in light and dark, every pair WCAG AA (the token build refuses less); the server-rendered pages' palette (`engine/hub/site/default/tokens.json`) the same | `ui/src/coldlight/tokens/`, `engine/hub/site/default/tokens.json` | done |
| L2 | **Motion and effects**, app-wide and named: `Reveal` (motion's `inView` and `animate`), `CountUp` (`svelte/motion` Tween), `Pulse`; reduced motion respected | `ui/src/coldlight/primitives/{Reveal,CountUp,Pulse}/` | done |
| L3 | **Charts**: `Sparkline`, `BarChart`, `Donut`, SVG on tokens (the chart series `--cl-color-series-1..4`), drawn in with CSS | `ui/src/coldlight/primitives/{Sparkline,BarChart,Donut}/` | done |
| L4 | **Flat vector 2.0 visuals**: `Visual` (hub, machine, ai, phone, person, connect, empty), its style reference beside it | `ui/src/coldlight/blocks/Visual/` (`references.md`) | done |
| L5 | **Flows** with SvelteFlow: `ConnectionMap`, the person, their AI apps, the hub and their machines as a live map | `ui/src/coldlight/patterns/ConnectionMap/` | done; the machine-add flow drawn as it happens comes with L8 |
| L6 | Home and the console's Overview on L1 to L5: counting figures, calls over time, the setup map, calls by tool, plan mix, visuals in empty states, sections in order | `ui/src/routes/(app)/home/`, `.../tenancy/overview/` | done |
| L7 | **Claim in the UI**: a hosted hub nobody is set to run is claimed in the browser like a one-owner hub, and its owner runs it (`HubConfig::claim_allowed`, `Hosting::is_operator`). The claim link in its log (and in the chat, when an AI installed it) says the code is only an installation formality; there is no built-in password: the claimer sets their own (or a passkey) at once, and the code ends | `engine/hub/src/config/mod.rs`, `identity/web/claim.rs`, `serve/mod.rs` | done; a Svelte claim page with the theme next |
| L8 | **Machines through the plugin**: the AI's `machine_add` gives the person the line; the machine asks to join under that name; it queues on Home's **Waiting for you** (`machines_waiting_get`: only names this person asked to add) and is approved there with the code the machine shows (`machines_approve`, RFC 8628's check that the machine in front of the person is the one joining). Next: the same request by email and as a push to the phone app | `engine/hub/src/machines/http.rs`, `machines/devices`, `identity/accounts/oauth/device.rs`, `ui/.../home/Waiting.svelte` | dashboard done; email and phone next |
| L9 | **The phone version**: layouts tailored to the phone, installed as the app | `ui/` | next |
| L10 | **The chat overlay** on the commercial dashboard | the cloud edition's `ui/` | next |

## Validation

Each milestone: the UI's check, lint and build; its stories in Storybook; then what it shows on
app.devagotchi.com.

## Delivery

**DELIVERY INCOMPLETE: L1 to L7 done, L8 (machines through the plugin) next.**
