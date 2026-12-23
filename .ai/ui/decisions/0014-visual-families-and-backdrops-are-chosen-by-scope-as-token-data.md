---
status: accepted
categories: [ui]
decides: Visual families and backdrops are chosen per section as token data, with contrast checked in every scheme.
date: 2026-12-22
---

# ADR 0014: Visual families and backdrops are chosen by scope, as token data

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). Builds on
[ADR 0012](0012-the-original-coldlight-is-absorbed-not-reinvented.md) (the original's families,
presets and backdrops come over), [ADR 0013](0013-one-ui-fabric-tokens-recipes-components-sections-templates-pages.md)
(the recipe tier; sections carry scope), [ui.md](../patterns/ui.md) U17, U18, U20 and U23, and
[components](../plans/components.md) D7, D8 and C1c. Evidence:
[the UI audit](../research/2026-12-22-ui-audit.md).

## Context and problem statement

The operator, 2026-12-22: "deploying its variant where it may have one section with retro/vector and
then the other part of the section glass/cyber … fully accessible". On 2026-12-16: "diverse colors …
per component per section per page … never relying on overrides … full compliance".

The original ColdLight already named these looks. `visual/preset-families.ts`: `neuro` ("carved
surfaces, inset shadows, neumorphic depth with highlight rims"), `glass` ("frosted glass panels,
real backdrop-blur, multi-layer opacity"), `retro` ("thick borders, stepped corners, bold saturated
colors, CRT glow"), `chrome` ("liquid metal, specular highlights, mercury reflections"), `flat`
("zero depth … fastest rendering"), `stark` ("maximum contrast, bold shadows, thick borders") and
`chat` (the golden chat pieces); each in six depth variants (`elevated`, `deep`, `minimal`,
`solid`, `glow`, `muted`), and semantic intents mapped to presets per domain (`intent-map.ts`). Its
`backdrop.css` holds glow halos and circuit grids per accent; "cyber" there is an accent with its
own grid and glow. All of it dark only, in the earlier palette.

Devagotchi's has `data-mode` on any element and six type sets (`data-font`); `data-hue` is planned
and not built; there is no family and no backdrop. Contrast is checked for light and dark from a
hand list. `prefers-contrast`, `forced-colors` and `prefers-reduced-transparency` are handled
nowhere.

## Decision

1. **Six scope attributes, set on any element (in practice on a section), carried by the cascade.**
   A nested element may set its own.

   | Attribute | Values | Who chooses |
   |---|---|---|
   | `data-mode` | `light`, `dark` | the person (U20); a scope may only invert, through the `inverse` surface |
   | `data-hue` | `spring`, `mint`, `lime` | the product, per domain or section; status colours never change |
   | `data-family` | `flat`, `glass`, `neuro`, `chrome`, `retro`, `stark` | the product, per domain or section |
   | `data-backdrop` | `none`, `wash`, `glow`, `grid`, `mesh`, `scene` | the section (what shows behind its content) |
   | `data-surface` | the eight surface recipes | the template or block |
   | `data-font` | the type sets | the person (F3) |

   The person's settings win over every family: `prefers-reduced-motion`,
   `prefers-reduced-transparency`, `prefers-contrast: more`, `forced-colors: active`, and the
   effects tier ([ADR 0015](0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md)).

2. **The families are the original's, in Devagotchi's palette, light and dark.** Each is one token
   file, `tokens/recipe/family.<name>.tokens.json`, setting its presets: the six depth variants,
   each with the original's eleven axes (fill, blur, shadow, border, animation, transition,
   typography, gradient, colour, radius, opacity) as roles. Never white, plain black or beige
   (U17); coral only for stop and failed (U20).
   - **`flat`, flat vector 2.0** (the default; the C0 look): flat fills, hairlines, one soft shadow
     per step, the gradient only for brand moments.
   - **`glass`**: frosted panels with real blur (at most 16 px), multi-layer opacity, a light edge
     and an inner highlight.
   - **`neuro`**: carved and raised surfaces from the bevel stacks, highlight rims, text bevel.
   - **`chrome`**: liquid metal: specular highlights (the SVG filters at the full tier, a gradient
     sheen at the standard tier).
   - **`retro`**, retro vector: thick and double borders, stepped corners, hard offset shadows,
     stepped transitions when touched; no endless flicker (ADR 0012).
   - **`stark`**: maximum contrast, bold shadows, thick edges.

   The `chat` presets become the chat components' own token files (ChatBubble, the mode pill, the
   voice orb), not a family.

3. **Presets, depth and tone.** A preset is a family and a depth variant, as in the original. A
   component asks for a depth (`data-depth`, one of the six) and a tone (`data-tone`: the
   original's intents, primary, secondary, ghost, accent, neutral, info, success, warning, danger);
   the family comes from its scope. A domain may map an intent to another preset in its `meta.ts`
   (the original's per-domain intent map).

4. **Backdrops** are what a section's content sits over, from the original's backdrops and gradients:
   `wash` (today's spring wash), `glow` (radial halos), `grid` (the circuit grid), `mesh` (a gradient
   mesh), `scene` (BackgroundScene or DynamicBackground, moving, full tier only). All CSS gradients
   or inline SVG; never an image. The operator's "glass/cyber" is `data-family="glass"` over
   `data-backdrop="grid"` with glow; "retro/vector" is `data-family="retro"` on the flat vector
   drawings.

5. **Glass where it floats, kept and widened by one case.** U18's rule holds for the page ground:
   glass only on what floats over it (the header once scrolled, the dock, menus, toasts,
   notifications). Inside a section whose backdrop is not `none`, the cards float over that backdrop,
   so they may be glass. A glass section with no backdrop is refused by the build.

6. **Contrast is checked as data, in every scheme.** The build generates every combination of family
   (6), mode (2), hue (3) and contrast (normal, more): 72 schemes. Every pair a recipe or component
   declares is measured in each: WCAG 2.2 AA, 4.5:1 for text, 3:1 for large text, edges, focus
   rings, icons and chart lines (1.4.11); APCA reported beside it. Glass and anything over a backdrop
   is measured over the backdrop's lightest and darkest stop. A failure names the pair, the scheme
   and the shortfall; `READABLE_PAIRS` is replaced by these declarations. Under `forced-colors:
   active` every family falls back to the system's colours, backdrops, glows and textures go, and
   every edge stays, so no state is shown by colour alone.

7. **A family or backdrop is added as one file.** The build refuses it until every role is set in
   both modes and every declared pair passes in every scheme and every effects tier. The catalog
   lists it; Storybook gets Family, Backdrop, Hue, Contrast and Effects toolbars beside Theme and
   Font; a generated story renders every component and section in every family. The operator
   approves a family by looking at it, as he approved C0.

8. **The original palette is a seed set, not a family.** Teal, pink, purple and lime on slate are
   kept as white-label seeds (U20), so a product built on the original keeps its colours from the
   same build. Devagotchi's default seeds stay spring, mint, lime and coral.

## Considered options

- **New families invented for Devagotchi.** What a first draft of this decision did; the operator
  had already named and built them. Rejected (ADR 0012).
- **A stylesheet per family, loaded by the page.** Repeats every component's CSS per family, flashes
  on load, cannot nest. Rejected.
- **A prop per look on each component (`<Card glass>`).** An override by another name; a section
  cannot be styled as a whole. Rejected.
- **CSS `@scope` for sections.** Lets a section restyle what is inside it, and is not yet Baseline
  widely available (U20). Rejected.
- **Container style queries (`@container style(--family: retro)`).** Not in Firefox; inherited
  custom properties already carry a family down without the component knowing. Rejected until
  Baseline widely available.

## Consequences

- One attribute makes a section retro, glass, neumorphic, chrome or stark, over the backdrop it
  names, readable by construction; every component works in every family without a line of its own.
- The token build checks 72 schemes instead of 2 (seconds). Storybook's generated stories grow;
  ADR 0018 screenshots each component's matrix once per family, not every combination.
- Amends U18 (glass on the cards of a section with a backdrop; the families beside flat vector 2.0),
  U20 (family and backdrop axes; hue built) and U23 (families, presets and backdrops are recipes).
- The six families are the original's; their values in Devagotchi's palette are shown to the
  operator before any page uses them.

## The work it creates

Proposed POA&M item **121** ([the POA&M](../../poam.md), added there on 2026-12-22 and open until this
decision is accepted): `data-family`, `data-backdrop`, `data-depth`
and `data-hue` as generated schemes, every declared pair checked in every scheme, more contrast,
forced colours and reduced transparency in each, Storybook's toolbars, and one section of Home and
one of Cloud Admin's Overview shown in two families for the operator. It follows batch A (115).

## Sources

The original's `visual/preset-families.ts`, `visual/presets/`, `visual/intent-map.ts`,
`theme/backdrop.css`, `tokens/src/primitives/gradient/`; WCAG 2.2 (1.4.3, 1.4.6, 1.4.11); Media
Queries Level 5; Baseline (web.dev) for `light-dark()`, `backdrop-filter`, `@scope` and style
queries; APCA (Color.js 0.7, already the build's); Radix Themes and Adobe Spectrum (nested themes by
attribute).
