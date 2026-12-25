# Devagotchi UI

Devagotchi's screens, built in Svelte on **ColdLight**, its own design system. Every colour,
size and font comes from one set of design tokens, so a screen looks right because it cannot
look any other way. The rules are [ui.md](../../.ai/ui/patterns/ui.md); this page is how to work in it.

## Start

```sh
cd ui
npm ci
npm run storybook    # every component in every state, light and dark, at http://localhost:6006
npx playwright install --only-shell chromium   # once: the browser the story run draws in
npm run verify       # everything CI checks: types, lint, tests, the stories, the catalog, the build
```

Node 22.18 or newer. `npm run build-storybook` builds Storybook as CI does. `npm run test-stories`
draws every story in Chromium at a phone's width (390 px) and a computer's (1280 px), light and dark,
in Inter from the repository, en-US and UTC, so it lays out the same on every computer
(`src/coldlight/testing/story-matrix.ts`): each renders, plays, passes axe, and neither scrolls
sideways nor draws two things over each other
([ADR 0018](../../.ai/ui/decisions/0018-stories-first-are-the-look-and-accessibility-baseline.md)).

## Build a screen

1. Open [CATALOG.md](CATALOG.md) (or [catalog.json](catalog.json), for tools and AIs). It lists
   every component, when to use it and when not to, its variants, its props and an example, and
   every token with what it is for.
2. Put the screen together from those components. Give them their words through props: no text
   is written inside a component.
3. If you write CSS, write tokens: `var(--cl-space-s)`, `var(--cl-color-danger-fg)`. Anything else
   is refused, and the message says what to write instead.

## Add a component

A component is a folder under `src/coldlight/<level>/<Name>/` with four files:

| File | What it holds |
|---|---|
| `<Name>.svelte` | The component. Its CSS uses tokens only, and selects variants with `data-<axis>` attributes. |
| `<Name>.variants.ts` | What it is: summary, when to use it, its variants as data, its props, accessibility, an example. The catalog is built from this. |
| `<Name>.stories.svelte` | A Storybook story for every variant and state. |
| `<Name>.test.ts` | Its behaviour, keyboard and labels, and `expectVariantsStyled` (the CSS styles every variant the data declares, and no other). |

[Button](src/coldlight/primitives/Button/) is the reference. The levels, lowest first: `primitives`,
`blocks` (made of primitives), `templates`, `patterns` (whole experiences, such as resolving a
conflict). A level imports only from the levels below it. Then run `npm run catalog` and commit
`catalog.json` and `CATALOG.md` with the component.

## Change a colour, size or font

Edit the tokens in [src/coldlight/tokens/](src/coldlight/tokens/) (DTCG JSON, built by
Style Dictionary), never the CSS:

- `primitive/`: raw values. The palette's source is `palette.seeds.json`: each colour's seed (the
  operator's spring, mint, lime and coral) and the steps the approved look keeps; the build generates
  each scale's 12 steps, lightest (1) to darkest (12), in OKLCH as `palette.<scale>.<step>`, with
  `palette.translucent.*` for glass, washes, sheens, waves and shadows. Components never see these.
- `semantic/`: roles, grouped by what they paint, the same names in light and dark
  (`color.dark.tokens.json`): `color.bg.*` grounds (page, surface, soft, glass, overlay),
  `color.fg.*` text, `color.border.*` lines, then a family per tone (`accent`, `action`, `success`,
  `warning`, `pending`, `danger`) whose members are `fg` (text and lines), `fill` (a background
  something sits on), `on-fill`, `subtle`, and `-lit` under a pointer or keyboard focus;
  `color.brand.*`, `color.diff.*`, `color.chart.*` and `color.effect.*` (glow, spark, sheen, wave,
  the washes). Also `space.m`, `step.0`. This is what components use.
- `composite/`: roles made of several values (`type.body`, `elevation.overlay`, `focus.width`), and the
  ones that keep their references so a family or an effects tier redraws them in its scope: `depth`
  (the five shadow parts and the six steps, text depth), `bevel`, `glow`, `glass` and `motion` (the
  springs, built into Motion's options and CSS `linear()` easings, and the ambient loops).
- `recipe/`: complete sets of choices for a scope (ADR 0013 to 0015): the visual families
  (`family.<name>.tokens.json`; flat vector 2.0 is the default and holds every token a family sets),
  the surface recipes (`data-surface`), the backdrops (`data-backdrop`), and the effects tiers and the
  person's settings (`fx.tokens.json`). How to use them: [src/coldlight/README.md](src/coldlight/README.md).
- `component/`: a component's variants as data (`button.tokens.json`, `switch.tokens.json`): for
  each variant, what each layer (a button's surface, edge, label, icon, wave and sheen; a switch's
  track, edge, knob and mark) wears at rest and lit, each a role, and what is read on what (its
  `contrast`: a label 4.5:1 on its surface, a knob 3:1 on its track, an edge 3:1 on the page). The
  build checks each pair in every state and mode, writes the `[data-cl-<component>="<variant>"]` block
  the component wears and its variants' list (`build/variants.ts`). A component reads its layers
  (`var(--label)`), never these tokens. To add a variant, add its entry; to give a component
  variants, add its file with `$extensions["coldlight.variants"]` (see button's).

`npm run tokens` builds them into `src/coldlight/tokens/build/` (CSS custom properties, a
TypeScript map and the catalog's data, the families and the springs, and `contrast.json`). The build
refuses two tokens whose CSS names collide, and any text colour that falls below WCAG AA contrast
(4.5:1) on its background in either theme: every text role on every preset and surface, in every
family, tier, setting and seed set, measured over the page and every stop of every backdrop.

## When a check fails

| Message | What to do |
|---|---|
| `… is a literal: write a ColdLight token …` | Replace the value with the token the message names, or find one in CATALOG.md. |
| `--cl-… is not a ColdLight token. Did you mean …` | A typo or an invented token: use one of the names it suggests. |
| `A ColdLight primitive is made only of the levels below it` | Move the import, or move your component up a level. |
| `Unexpected use of 'fetch'` | Data comes only through `src/api/`, the engine's client (U2). |
| `no CSS rule selects [data-…]` | A variant in `.variants.ts` has no CSS, or the CSS styles a variant the data does not declare. |
| `apps/web/catalog.json … differ from the sources` | Run `npm run catalog` and commit the two files. |
| `tokens: the build refused these tokens` | Each line says which token, why, and which file to change. |

## Notes

- **`overrides.glob`** in `package.json`: Style Dictionary 5.8.0 pins `glob` 13, which carries
  advisories GHSA-3g3m-2fjr-6pw4 and, through `minimatch`, GHSA-g3hv-75wg-m249. The override moves
  only that dependency to the patched `glob` 14, whose `globSync` Style Dictionary calls
  unchanged. Remove it when Style Dictionary depends on a patched `glob` itself.
- **Windows:** `npm run test` goes through `scripts/vitest.ts`, which gives Vitest one spelling of
  the drive letter (`D:` and `d:` otherwise load it twice).
- The hub serves the static build (U1). A hub built with `DEVAGOTCHI_UI_EMBED` naming `apps/web/build`
  carries it in its binary, as the release, the image and CI's e2e do (`apps/hub/build.rs`);
  while developing, `DEVAGOTCHI_HUB_UI=<apps/web/build>` serves a fresh `npm run build` without a
  rebuild of the hub.
