# The UI: where to look before you change it

Root [AGENTS.md](../../AGENTS.md) holds; this file only routes you inside `apps/web/`.

- **Read the area card first.** The design library, the shell and the console:
  [.ai/ui/README.md](../../.ai/ui/README.md). A domain's screens in
  `src/routes/(app)/<domain>/` belong to that domain's card, its category's card, `.ai/<category>/README.md` (each hub domain's category is in `.ai/taxonomy.toml`).
  How screens are built: [the UI pattern](../../.ai/ui/patterns/ui.md); the components and tokens:
  [CATALOG.md](CATALOG.md).
- **Base component first.** A screen uses ColdLight (`src/coldlight/`); a component it needs and
  ColdLight lacks is built there first, with `.variants.ts`, stories and a test, then used.
  Colours and sizes come from tokens only (stylelint refuses the rest).
- **A page folder** holds `+page.svelte` (reads and writes through `src/api/` only), `+page.ts`,
  `<Name>View.svelte` (draws, no IO), its stories (every state), its test, `content.ts` (every
  word), `fixtures.ts`, `state.ts`. A page never imports another page's files.
- **The client is generated** (`src/api/generated/`, from the hub's Rust); never edit it.
- **White-label words:** no product name in `content.ts`; the hub's site names the product
  (`apps/hub/site/`), so one build serves any brand.
- **Story names become JavaScript names:** letters, digits and spaces only (no `×`), or
  Storybook's build stops.

Checks for a change here, in `apps/web/`:

1. `npm run check` (0 errors, 0 warnings) and `npm run lint`
2. `npm test`, then `npm run test-stories` (every story in Chromium at 390 and 1280 px, light and
   dark: renders, plays, axe, layout; once, `npx playwright install --only-shell chromium`)
3. `npm run build` and `npm run build-storybook` (CI runs both)
4. `npm run catalog` after adding a component, then `npm run catalog:check`
