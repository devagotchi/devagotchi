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
| L2 | **Motion and effects**, app-wide and named: `Reveal`, `Stagger`, `CountUp`, `Pulse`, on Svelte 5's `svelte/motion` and `motion`; reduced motion respected | `ui/src/coldlight/motion/` | next |
| L3 | **Charts**: `Sparkline`, `AreaChart`, `BarChart`, `Donut`, SVG on tokens, animated with runes | `ui/src/coldlight/charts/` | next |
| L4 | **Flat vector 2.0 visuals**: illustrations as Svelte components on the theme's colours (empty states, machines, AI, phone, the hub), with their references | `ui/src/coldlight/visuals/` | next |
| L5 | **Flows** with SvelteFlow: the person, their AI, the hub and their machines as a live map; the machine-add flow drawn as it happens | `ui/src/coldlight/flows/` | next |
| L6 | The dashboard (Home) and the console's Overview on L1 to L5: charts, counters, visuals | `ui/src/routes/(app)/home/`, `.../tenancy/overview/` | next |
| L7 | **Claim in the UI**: the commercial hub's built-in admin, its password changed at first login; the claim link an AI pastes, saying plainly the code is an installation formality | `engine/hub/src/identity/` (claim), its page in `ui/` | next |
| L8 | **Machines through the plugin**: the AI's `machine_add` sends the person to the browser; the request queues on the dashboard and by email; the phone app shows it and approves it | plugin skills, `machines/`, the PWA | next |
| L9 | **The phone version**: layouts tailored to the phone, installed as the app | `ui/` | next |
| L10 | **The chat overlay** on the commercial dashboard | the cloud edition's `ui/` | next |

## Validation

Each milestone: the UI's check, lint and build; its stories in Storybook; then what it shows on
app.devagotchi.com.

## Delivery

**DELIVERY INCOMPLETE: L1 done, L2 next.**
