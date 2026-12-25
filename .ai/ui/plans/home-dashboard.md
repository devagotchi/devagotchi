---
status: implemented
category: ui
type: plan
updated: 2026-12-25
---

# Home: the person's dashboard, guided

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-11: "the user interface has no interactions no guided
  experience, and basic as hell no usage dynamic visual modals for the user to see what part
  of at minimal at the very least compete with desktop commander faithfully truthfully and
  provde a better experience". A signed-in person landed on the Rust account page: their hub's
  address and a list, nothing that showed what their AI was doing, and no guide from signing
  up to a first command.
- PR: increment 380
- Branch / baseline: `increment-380/home` from `main` at `9bfcd4fd` (the operator console, #376)
- Objective: `/home`, first in the app's navigation and where a signed-in person lands: getting
  started as four steps ticked from what the hub answered (an AI connected, a machine added, a
  first command run, a service connected), the one to do next lifted with its action; a guide
  that connects any AI in the hub's catalog (grouped by where it runs, then its own steps,
  command or config with copy buttons); first things to ask; four figures (machines online, AI
  calls in 24 hours, the share that succeeded, AI apps connected); what the AI used, tool by
  tool; the machines and where each is; and what the AI did, newest first, read again every
  five seconds while the tab is shown.
- Non-goals: a push stream for activity (reading every five seconds is enough for one person's
  calls); changing where sign-in returns to (the sign-in pages still return to `/account`,
  which links to `/home`; many browser tests wait for it); billing (the cloud edition,
  [billing](../../commercial/plans/billing.md)).

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| H1 | `machines_list` (`GET /api/v1/machines`): the MCP tool `machines`' own answer, typed (`MachinesAnswer`, `MachineRow`) | none | the API's pattern tests (`api::`), the generated client | done |
| H2 | `(app)/home`: `HomeView`, `Checklist`, `ConnectGuide`, the asks dialog; words, state, recorded fixtures, stories for every state, tests | H1 | `HomeView.test.ts` (9); `npm run check`, `lint`, `test` (280), `catalog:check`, `build` (`build/home.html`) | done |
| H3 | `/` signed in lands on `/home` when the hub's build has it, else `/account` (`ui_build::landing`); the account page links the dashboard; `/home` and `/tenancy` private (noindex, robots.txt) | H2 | `web::ui_build::tests::a_person_signed_in_lands_on_their_home_when_the_build_has_it_else_their_account`; `site::` (52) | done |
| H4 | `/assets/hub.css`'s handler moves to `web/style/` with the stylesheet it serves (`web/routes.rs` stays at its ratchet) | none | `web::style`, bebop | done |

## Validation

Local: `cargo check -p devagotchi-hub --all-targets`, focused `cargo test` (`api::`, `web::ui_build`,
`web::style`, `site::`), bebop, and the UI's check, lint, test, catalog and build. The Postgres
suites and the browser tests run in CI.

## Risks

- A hub whose build lacks `/home` keeps landing on `/account` (tested).
- The dashboard reads four endpoints every five seconds per open tab: small answers, and only
  while the tab is shown.

## Delivery

Implementation: H1 to H4. Validation: local as above; CI is the full gate. Push and PR: this
increment. Main: not yet. **DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
