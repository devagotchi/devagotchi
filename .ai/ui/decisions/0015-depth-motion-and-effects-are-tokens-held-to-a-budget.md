---
status: accepted
categories: [ui]
decides: Depth, motion and effects are tokens, chosen by an effects tier and held to a budget per page.
date: 2026-12-22
---

# ADR 0015: Depth, motion and effects are tokens, chosen by an effects tier, and held to a budget

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). Builds on
[ADR 0012](0012-the-original-coldlight-is-absorbed-not-reinvented.md) (the original's depth, bevel,
glow, blur, SVG filters and motion budgets come over),
[ADR 0013](0013-one-ui-fabric-tokens-recipes-components-sections-templates-pages.md) (composite
tokens), [ADR 0014](0014-visual-families-and-backdrops-are-chosen-by-scope-as-token-data.md) (each
family draws the steps its own way), [ui.md](../patterns/ui.md) U18 and U22 Q1 to Q3, and
[components](../plans/components.md) D5 and C1b. Evidence:
[the UI audit](../research/2026-12-22-ui-audit.md).

## Context and problem statement

The operator, 2026-12-22: "true interactive buttons with depth"; "depth and motions … tasteful highly
informative and fast loading because we optimize enhance"; "complexity while still fast loading with
trickery of the eye and bleeding edge tricks". The original's `VISUAL-LANGUAGE.md`: "3x heavy
visuals, optimized. Not conservative. Not MVP. Full neumorphic depth." The C0 look (2026-12-15):
flat vector 2.0, glass only where it floats, "fast: everything is CSS gradients and inline SVG".

What the original has: seven bevel stacks of two to seven inset shadows (`theme/bevel.css`); glows
of 12 to 40 px (`glow.css`); blurs to 24 px; elevation of two shadows a step (flat, card, panel,
dropdown, modal); DevPulse's five shadow parts (ambient, key, fill, contact, rim) composed into
float, raised, elevated and lifted, with neumorphic outset and inset, rim lights, and text emboss and
glow (`layouts/chat/styles/depth.css`); specular bevel, glow and noise as SVG filters, with "a ~10
SVG-filtered element budget per viewport" (`svg/surfaces/NeuPanel.svelte`); motion budgets named
reduced, minimal, default and full (`RESTRUCTURE_PLAN.md`); ambient keyframes (breathe, glow pulse,
shimmer, scanline).

What Devagotchi's has: four single shadows; no glass; springs by role in TypeScript (Motion), three
durations in tokens; no transition between pages or states; no budget on any page. On 2026-12-21
Home's own module was 64 KB gzipped, almost all SvelteFlow for a map of five boxes.

## Decision

1. **Depth is built from five shadow parts and composed into six steps, each one role.** The parts
   are DevPulse's (ambient, key, fill, contact, rim), as composite tokens per family and mode.

   | Step | Role | Composed of (in `flat`) | The original's name |
   |---|---|---|---|
   | `ground` | the page | nothing | flat |
   | `rest` | cards, panels, rows that can be picked | contact and ambient, a hairline edge | card |
   | `raised` | the hovered or picked card; the one card a screen is about | key, fill, contact, ambient, an inner top highlight | panel, raised |
   | `menu` | menus, popovers, tooltips | key, contact, ambient | dropdown |
   | `overlay` | dialogs and sheets, with a scrim | all but rim, deepest | modal, elevated |
   | `float` | what floats over everything: the header once scrolled, the dock, toasts, notifications | glass (blur at most 16 px, fill, light edge, inner highlight) and the rim | float, lifted |

   A nearer surface is also lighter in dark and more tinted in light, so depth reads without the
   shadow (tonal elevation), and never white. Bevels (the seven stacks), glows and rim lights are
   composite tokens the families use; text depth (emboss, glow, the offset under headings) is a
   composite the type styles use. Each family redraws the parts (hard offsets in `retro`, carved
   bevels in `neuro`, specular in `chrome`).

2. **An effects tier decides how much of it is drawn**, from the original's motion budgets:

   | Tier (`data-fx`) | What it draws | Per viewport, at most |
   |---|---|---|
   | `lite` | the C0 baseline: flat fills, hairlines, one shadow per step; no blur, no SVG filter, no loop | nothing extra |
   | `standard` (default) | CSS bevels, the five-part shadows, glass, still glows, gradient sheen for chrome | 4 blurred layers; no SVG filter; 2 loops, only on what is live |
   | `full` | the SVG filters (specular bevel, noise, glow), liquid metal, ambient loops, `scene` backdrops | 10 SVG-filtered elements (the original's figure), 4 blurred layers, 4 loops |

   The tier is the person's choice in Settings › Appearance (Effects: Full, Standard, Light), saved
   like their mode (F3). Without a choice: `lite` when the browser asks to save data or reports less
   than 4 GB of memory, or when the person asks for less transparency; otherwise `standard`. A
   section may ask for `full` (the landing's hero, a celebration); it gets it only where the tier
   allows. Every family renders in every tier, and `lite` is always readable. Reduced motion stops
   every loop and movement in every tier.

3. **Tricks of the eye that cost nothing to load**, all CSS and inline SVG: the five-part shadows;
   the inner top highlight; bevels; text emboss and glow; the sheen that follows the pointer (built);
   a parallax of at most 4 px between a card and its content under a pointer; gradient edges on brand
   surfaces. A change of depth fades a pre-drawn shadow on a pseudo-element; nothing animates
   `box-shadow`, `filter` or a blur radius. A loop runs only while visible (an intersection observer)
   and never in a hidden tab.

4. **Motion has one source: tokens.**
   - Durations: Devagotchi's for touch (`follow` 40 ms, `fast` 120 ms, `normal` 200 ms; U18) and the
     original's for larger and ambient moves (`smooth` 400 ms, `glacial` 700 ms, `ambient` 3 s);
     easings `standard`, `enter`, `exit`.
   - Springs (`press`, `lift`, `release`, `settle`, `float`, and `arrive` for a view coming in) move
     from `motion/springs.ts` into composite tokens (`visualDuration`, `bounce`). The build writes
     each as Motion's options and as a CSS `linear()` easing sampled from the same spring (Baseline
     widely available since mid-2026), replacing the original's spring and bounce cubic-béziers. A
     gesture, a CSS transition and a view transition then move alike.
   - Ambient animations (breathe, glow pulse, shimmer, stepped retro moves) are tokens too, each
     naming the tier it needs.

5. **How things move.** Only `transform` and `opacity`, plus colours for a lit state; never a layout
   property (stylelint refuses the rest in `transition` and `animation`). An entrance travels at most
   24 px. The surface moves first, its words a `follow` later (built). Routes never import a motion
   library (ADR 0013); ColdLight gives them Reveal, a list wrapper with FLIP on `settle`, and the
   transitions below.

6. **Between pages and states.** SvelteKit's `onNavigate` starts `document.startViewTransition`
   where the browser has it (Chromium, Safari 18, Firefox 144) and the page changes at once where it
   does not. A card that opens its page carries `view-transition-name` to the page's header, so it
   grows into the page (mobile-experience T2); back reverses it; on the phone forward arrives from the
   end edge and back from the start. An item added or removed fades and rises; a list reorders by
   FLIP; a skeleton is the size of what replaces it (no shift, Q3); a number changes by CountUp, a
   status by Pulse.

7. **Reduced motion.** Every duration 0 and every spring instant; no view transition moves (at most
   an opacity fade); Reveal shows at once; no parallax, sheen or loop. Colours still change. Motion
   is also tested with reduced motion off, in the browser (ADR 0018).

8. **Every page has a budget, checked in CI on the built app with recorded fixtures.**

   | Budget | Limit (proposed) | How |
   |---|---|---|
   | Largest Contentful Paint | ≤ 2.5 s | Playwright, a phone profile (390 px, CPU slowed 4×, slow network) and 1280 px |
   | Cumulative Layout Shift | ≤ 0.1 | the same run |
   | Interaction to Next Paint, on the page's main action | ≤ 200 ms, at the `standard` and `full` tiers | the same run, the action scripted, the `web-vitals` library |
   | A route's own JavaScript at first load | ≤ 100 KB gzipped | the build's manifest (`ui/budgets.json`) |
   | The shared app chunk | ≤ 120 KB gzipped | the same |
   | CSS | ≤ 40 KB gzipped | the same |
   | Fonts before first paint | at most 2 files | the same |
   | Filtered elements, blurred layers, loops | the tier's numbers above | the stories (ADR 0018) |

   The numbers are frozen against the first measurement, as the performance spec freezes its own,
   and each change is written in the budget file with its reason. Heavy libraries (SvelteFlow,
   LayerChart, later xterm.js and Shiki) load when their component scrolls into view or is opened;
   Home's map is static SVG until touched. From real people: web vitals by route template, first
   party (POA&M 70).

## Considered options

- **The original's look everywhere, at full strength.** Its own words say "optimized"; on a
  mid-range phone, many blurred and filtered layers cost frames and battery. Rejected as a default;
  offered as the `full` tier.
- **C0's flat look only.** Fast, but drops the depth the operator asked for by name. Rejected; it is
  the `lite` tier and the `flat` family.
- **GSAP as the motion engine.** Capable and free, but a second engine beside Motion. Rejected.
- **CSS only, springs as `linear()` everywhere.** A gesture that follows a finger and can be
  interrupted needs a physics engine. Kept for transitions; Motion stays for gestures, both from one
  token.
- **Lottie or Rive.** Players of tens to hundreds of KB and assets outside the tokens. Rejected.
- **Lighthouse CI as the gate.** A second browser flow, slow per page; used by hand. Playwright with
  `web-vitals` is the gate, the runner ADR 0018 uses.

## Consequences

- The operator's depth is the product's at the standard tier and fully at the full tier; the C0
  look is what a weak device, a data saver or a person who wants it gets; nothing is unreadable in
  any tier.
- A page over its budget fails CI; a heavy component costs only the page that opens it.
- Amends U18 (six named steps, the families' depth, the effects tier) and U23's elevation column.
- Cost: springs move into tokens and the build learns to sample them; every surface is re-tokened
  to a step; a Playwright run per page joins CI.

## The work it creates

Proposed POA&M items ([the POA&M](../../poam.md)), added there on 2026-12-22 and open until this
decision is accepted:

- **122** The five shadow parts and six steps, bevels, glows, glass and text depth as composite
  tokens; springs, durations and ambient animations as tokens emitted to TypeScript and CSS; the
  effects tier with its per-viewport budgets and its setting.
- **123** Page and state transitions: view transitions where present, a card opening into its page,
  FLIP lists, skeletons that do not shift, reduced motion kept.
- **124** Per-route size budgets from the build in CI; heavy libraries loaded when used, Home's map
  first.

It meets **69** (Playwright on every page: LCP, INP, CLS, keyboard) and **70** (web vitals from real
people).

## Sources

The original's `theme/{bevel,glow,blur,backdrop,elevation,motion}.css`, `svg/filters/`,
`svg/surfaces/`, `RESTRUCTURE_PLAN.md`; DevPulse `layouts/chat/styles/depth.css`; web.dev, Core Web
Vitals and `web-vitals`; MDN and Baseline, View Transition API, `linear()`, `backdrop-filter`,
`prefers-reduced-transparency`, the Save-Data hint and `navigator.deviceMemory`; Material 3,
elevation and tonal surfaces; Motion 15 (springs by `visualDuration` and `bounce`); SvelteKit,
`onNavigate`.
