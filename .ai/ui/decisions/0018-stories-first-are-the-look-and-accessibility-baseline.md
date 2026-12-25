---
status: accepted
categories: [ui]
decides: Every state is a story, and the stories run in CI as the look and accessibility baseline.
date: 2026-12-22
---

# ADR 0018: Stories first: every state is a story, and the stories are the look and accessibility baseline

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). Builds on [ui.md](../patterns/ui.md) U7, U13,
U21 and U22's check, [components](../plans/components.md) "Validation",
[ADR 0012](0012-the-original-coldlight-is-absorbed-not-reinvented.md) (absorbed pieces arrive without
stories), [ADR 0014](0014-visual-families-and-backdrops-are-chosen-by-scope-as-token-data.md) (the
scheme matrix) and [ADR 0015](0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md) (budgets
per viewport). Evidence: [the UI audit](../research/2026-12-22-ui-audit.md).

## Context and problem statement

The operator, 2026-12-22: "we want to evolve off our stories like a true pro would taking pride in
UI"; "fully accessible".

What exists: 467 stories in 77 files; every ColdLight component has stories; every page view has
stories for its states. Storybook's preview sets `a11y: { test: "error" }`, but nothing runs the
stories: `ui.yml` builds Storybook and stops; there is no Storybook test runner, no Vitest browser
mode and no Playwright under `ui/`. The 1,040 axe runs of 2026-12-21 were a script in a scratch
folder. Unit tests run in jsdom with reduced motion forced on. No screenshot is compared, so Home's
"Waiting for you" card overlapping itself at 390 px (shot `home@390`) passed every check. The
original ColdLight has 60 test files and no stories at all.

## Decision

1. **Every state is a story, and that is checked.** Every component has a story per variant and per
   state its `.variants.ts` lists (ADR 0016) and a matrix story of all of them; every section and
   template a story per slot filling; every page view a story per state its `state.ts` names
   (loading, empty, error, refused, conflict, full, U7 and U21), on recorded fixtures. The catalog
   build fails a component, section, template or view whose stories miss one.

2. **The stories run in CI, in a real browser.** Storybook's Vitest addon (`@storybook/addon-vitest`)
   runs every story as a test in Chromium through Vitest's browser mode (Playwright), in `ui.yml`
   (`npm run test-stories`), at each width, 390 and 1280 px, in light and in dark (a Vitest project
   per pair, `apps/web/vite.config.ts`; the pairs are `apps/web/src/coldlight/testing/story-matrix.ts`):
   - it renders, and its play function (the interaction: hover, press, keyboard, drag and its
     alternative) passes, with reduced motion off and on;
   - axe passes with no violation (the addon's `test: "error"` now enforced), in light and dark and
     in each family;
   - the effects budgets hold: SVG-filtered elements, blurred layers and loops in view, per tier
     (ADR 0015).

3. **The stories are the look's baseline.** Each page view's states, at 390 and 1280 px, light and
   dark, and each component's and section's matrix once per family, are screenshotted in CI's own
   Linux image (the same fonts every time) and compared with the committed baseline under
   `ui/tests/look/`. A change to the look updates its pictures in the same commit
   (`npm run look:update`, run in that image, never on a Windows desktop), so the commit shows the
   before and after. A layout that overlaps or scrolls sideways fails a check of its own, at both
   widths, after every story's play function (`apps/web/src/coldlight/testing/layout.ts`, run by
   `apps/web/.storybook/preview.ts`): anything reaching past the page's sides, and words, fields and
   controls drawn over each other in one layer (a layer being what is lifted out of the flow to
   cover the rest on purpose: a menu, a dialog, a tooltip). Pictures only for these stories keep the
   baseline to hundreds of files, not thousands.

4. **A new screen is authored story first**, in this order: its words (`content.ts`); its recorded
   answers (`fixtures.ts`, from the hub's own test runs); its states (`state.ts`); the view on its
   template and sections with a story per state, looked at in Storybook at both widths; only then
   `+page.svelte` wires the actions and the live layer (ADR 0017). `npm run new:page` writes this
   skeleton ([ADR 0013](0013-one-ui-fabric-tokens-recipes-components-sections-templates-pages.md)).

5. **An absorbed piece's stories are its arrival test.** A piece from the original comes over with
   its stories written as it lands (ADR 0012), so the operator sees each in every family and state
   before any page uses it.

6. **The operator can open it.** The Storybook of every push to `main` is published at a staff-only
   address of the preview server, beside the build it describes, so it can be looked at on a phone.

## Considered options

- **Chromatic or another hosted visual review.** Strong, but a paid outside service holding the
  product's screens, and review by pull request where this repository works on `main`. Rejected.
- **Storybook's older test runner (Jest and Playwright).** Superseded by the Vitest addon in
  Storybook 9 and later. Rejected.
- **Playwright's screenshots over the built pages only.** Needs a running hub or many mocks per page;
  the stories already hold every state on recorded answers. Kept for the budget runs (ADR 0015),
  not for the look.
- **Baselines outside git (CI artifacts of the last green run).** No picture in the repository, but
  a change of look is then invisible in the commit that makes it. Rejected; Git LFS if the folder
  grows past what git handles well.

## Consequences

- What the operator sees in Storybook is what CI holds to; an overlap, a contrast miss or a lost
  focus ring fails the push that causes it.
- CI's UI job grows by the story run (minutes, on the Linux runners); it runs only when `ui/`
  changes, as today.
- Closes the stories' half of POA&M 27 (axe in CI) and 103's "every story passing axe in CI".

## The work it creates

Proposed POA&M items ([the POA&M](../../poam.md)), added there on 2026-12-22 and open until this
decision is accepted:

- **129** The stories in CI: the Vitest addon in `ui.yml` (render, play, axe as error, effects
  budgets); the look baseline at both widths and themes and per family; the overlap and width check;
  the coverage check of states; Home's Waiting card fixed first.
- **130** Storybook published with every push to a staff-only address of the preview server.

It meets **27**, **28** (the app at 390 px) and **103**.

## Sources

Storybook 10, Vitest addon and accessibility testing; Vitest browser mode and visual regression;
Playwright; axe-core and WCAG 2.2 AA; Atomic Design and component-driven development
(componentdriven.org).
