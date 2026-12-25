# ColdLight

ColdLight is the design system the app is built from: one set of tokens, the recipes made of them,
and the components that read them. It names no product and imports nothing from outside this folder
(`testing/boundary.test.ts` fails the build if it does), so it can be lifted out as a package and
used by any product (POA&M 103). It absorbs the operator's original ColdLight layer by layer
([ADR 0012](../../../../.ai/ui/decisions/0012-the-original-coldlight-is-absorbed-not-reinvented.md));
batch A, the visual layers, is here.

## What is where

| Folder | What it holds |
|---|---|
| `tokens/primitive/` | Raw values, never emitted: the palette's seeds (`palette.seeds.json`: each scale's seed, the steps kept, the translucent layers and the tints, each a step at an opacity), the scales; a white-label seed set beside it (`palette.<name>.seeds.json`, the original palette as `original`). |
| `tokens/semantic/` | Roles, light and dark: colour by what it paints (`color.light` / `color.dark`), sizes, durations, easings, the type sets. |
| `tokens/composite/` | Roles made of several values. Style Dictionary resolves `elevation` and `type`; the rest keep their references so a family or tier redraws them in its scope: `depth` (the five parts and six steps, text depth), `bevel` (the original's seven stacks), `glow`, `glass` (blur, the backdrop filter, the sheen), `motion` (the springs, the ambient loops and their keyframes). |
| `tokens/recipe/` | Complete sets of choices for a scope: the visual families (`family.<name>.tokens.json`, flat vector 2.0 the default, holding every token a family sets), the surface recipes, the backdrops, the effects tiers and the person's settings (`fx.tokens.json`). |
| `tokens/component/` | A component's variants as data, each pair it declares checked for contrast. |
| `tokens/build/` | What the token build writes (`apps/web/scripts/tokens/build.ts`): `tokens.css`, `seeds.<name>.css`, and TypeScript for tokens, variants, fonts, recipes and springs; `contrast.json`, every text pair measured. Never edited. |
| `primitives/`, `blocks/`, `patterns/` | The components, each level importing only the levels below it (ui.md U5). |
| `motion/` | How things answer a hand: the interactions, the physics, the gestures (springs are tokens). |
| `effects/` | The effects tier a page draws at (`tier.ts`). |
| `foundations/` | The Foundations stories: every layer and every family drawn whole, and the comparison with the original. |
| `testing/` | What every story is held to: the layout check, the effects budget, the story matrix, the boundary. |
| `catalog/` | The types the catalog is built from. |

## Choosing a look

A look is chosen by scope, with attributes on any element, never by restyling a component
([ADR 0014](../../../../.ai/ui/decisions/0014-visual-families-and-backdrops-are-chosen-by-scope-as-token-data.md)):

```svelte
<section data-family="retro">…every card, button, field and badge inside is retro vector…</section>
<section data-family="glass" data-backdrop="grid">…glass over the circuit grid: glass/cyber…</section>
<header data-surface="glass">…a floating pane: blurred, solid where the person asks for less transparency…</header>
<div data-depth="glow">…the family's glow preset…</div>
```

- `data-family`: `flat` (default), `glass` (only over a backdrop), `retro`, `neuro`, `chrome`, `stark`.
  Each is unmistakable at a glance: flat a flat fill, a crisp hairline, one soft shadow; glass a
  translucent pane with a hairline lit edge and a soft halo behind it; retro lime panels, thick ink
  edges, hard offsets and mono titles and labels; neumorphic cards carved from a ground of their
  own colour by light and shade; chrome brushed metal lighter than the page; stark thick ink edges
  and bold shadows. Retro's mono is the person's type set's own monospace for titles, headings and
  small labels only (their body text stays theirs); a legibility type set (`atkinson`, marked
  `legibility` in its file) wins over every family's faces everywhere.
- `data-backdrop`: `none`, `wash`, `glow`, `grid`, `mesh`.
- `data-surface`: `page`, `surface`, `raised`, `soft`, `menu`, `glass`, `inverse`, `brand`.
- `data-depth`: `elevated`, `deep`, `minimal`, `solid`, `glow`, `muted` (the original's six variants).
- `data-text`: `eyebrow` (small, uppercase, tracked, quiet), `title`, `body` (a step smaller, quieter):
  the steps of a card's or tile's words.
- `data-fx`: `lite`, `standard` (default), `full` ([ADR 0015](../../../../.ai/ui/decisions/0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md));
  `effects/tier.ts` sets the page's. A section may ask for `full`; the page's `lite` wins.
- `data-seeds="<name>"`: a white-label palette, with `tokens/build/seeds.<name>.css` loaded.
- `data-mode` and `data-font` as before (ui.md U20).

The person's settings win over every family and tier: reduced motion, reduced transparency, more
contrast and forced colours each have their scope in `tokens.css`, written last.

The build measures every text role (ink, muted, accent) on every preset and surface, in every
family, setting and seed set, in light and dark, over the page and every stop of every backdrop
(alone and all together) and every colour of a surface's image; it refuses one under 4.5:1. The
stories hold each viewport to its tier's budget (`testing/effects.ts`): blurred layers, SVG-filtered
elements and endless animations, glass never in a list's rows, a glass family only over a backdrop.

## Lifting it out as a package (POA&M 103)

What already holds: nothing here imports from outside `src/coldlight/`, nothing names the product,
every look is token data, and the generated CSS needs no framework (plain custom properties and
attribute selectors). To publish it:

1. Move `apps/web/scripts/tokens/`, `apps/web/scripts/catalog/` and `apps/web/scripts/stylelint/known-tokens.js` into the
   package beside this folder; they read only `tokens/` and the component folders.
2. Give it a `package.json` exporting `tokens/build/tokens.css`, `tokens/build/seeds.*.css`, `base.css`,
   the TypeScript under `tokens/build/`, and each component folder; `svelte`, `motion`,
   `@lucide/svelte`, `@xyflow/svelte` and `layerchart` become peer dependencies.
3. Cut the ties still outside it: the Inter type set names its font files in the repository
   (`services/machines/documents/fonts/web/`), so the package ships them under its own folder or takes them from
   Fontsource as the other sets do; the catalog writes to `apps/web/catalog.json` and `apps/web/CATALOG.md`; the
   Storybook configuration and the story matrix live in `apps/web/.storybook/` and `apps/web/vite.config.ts`; the
   `#coldlight/*` import alias is the app's (`apps/web/package.json`).
4. A product brings its look as data: its own `palette.seeds.json` (or a seed set and
   `data-seeds`), and families or backdrops of its own as one file each; nothing else changes.

## Not yet absorbed

From the original (ADR 0012's batches): the SVG filters and surfaces (specular bevel, glow and noise;
NeuPanel, NeuFrame, NeuGauge), which the `full` tier is ready for (its budget of ten filtered
elements is checked); chrome's specular sweep at the full tier; the behaviours and the component
kinds this library still lacks (batch B); the chat components and overlay (batch C); the knowledge games and
presence (batch D). The person's choice of tier in Settings › Appearance is not built; until it is,
the page gets its device's default.
