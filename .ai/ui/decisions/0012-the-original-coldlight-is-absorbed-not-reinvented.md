---
status: accepted
categories: [ui]
decides: The operator's original ColdLight is absorbed into Devagotchi's, layer by layer, in four batches, not re-invented.
date: 2026-12-22
---

# ADR 0012: The operator's original ColdLight is absorbed into Devagotchi's, layer by layer, not re-invented

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). The first of eight UI decisions (0012 to
0019); the others say how each absorbed layer is used. Evidence:
[the UI audit of 2026-12-22](../research/2026-12-22-ui-audit.md), which compares the two file by
file.

## Context and problem statement

[The operator's rules](../../operator-rules.md), "The UI" 3: "The components are ColdLight, the
operator's own UI." "What is being built" 6: "The old code is absorbed properly, merged one by one.
It is not re-authored as new code that is not what was asked for." The operator, 2026-12-20: "CODE
WAS NEVER LEGACY OR OLD". On 2026-12-22: "our glass, flat vector 2.0 unique visuals that provide
complexity while still fast loading with trickery of the eye".

Devagotchi's ColdLight (`apps/web/src/coldlight/`, 208 files, about 17,000 lines) was built from ui.md's
rules without the original. The original lives outside this repository:
`ui/coldlight/` in the operator's own checkout of Clyffy (last changed 2026-12-03, commit `120ee29`; about 84,000 lines of TypeScript, Svelte and CSS,
and 24,500 of DTCG token files)
and the same code in the operator's DevPulse project, `packages/coldlight/` (its `theme/` and `visual/` folders are
identical, checked by diff). Its own statement of the look, `VISUAL-LANGUAGE.md`: "Liquid metal
surfaces … Glass depth … Glow emission … Bevel relief … Text neumorphism … Circuit board grids …
OKLCH … 3x heavy visuals, optimized. Not conservative. Not MVP. Full neumorphic depth." What it has
that Devagotchi's lacks (the audit's table): bevel, glow, blur and backdrop tokens; a five-part depth
model; glass, matte and neumorphic surfaces; seven visual families with six depth variants each;
SVG filters (specular bevel, glow, noise) and the surfaces built on them; 412 behaviour files
(WAI-ARIA patterns as Svelte 5 runes) for about 100 component kinds; the chat components and blocks;
the knowledge games; a presence overlay. Around it: DevPulse's floating glass chat
(`interfaces/desktop/src/lib/layouts/app/ChatOverlay.svelte` and its `layouts/chat/styles/`), and
Clyffy's phone app (`ui/web/static/overlay.js`, `cw/presence.js`, `cw/connections.js`,
`cw/shell/`, `cw/components/`).

What Devagotchi's has that the original lacks: the operator's look approved on 2026-12-15 (spring
`#CCFC93`, mint, lime, coral; light and dark, never white or black; flat vector 2.0 with glass only
where it floats; components C0); contrast checked as data in the build; stylelint refusing
literals; 467 stories; the typed client generated from the hub; springs, interactions and gestures
on Motion. The original is dark only, in an earlier palette (teal, pink and purple on slate), and has
no stories.

## Decision

1. **Devagotchi's `apps/web/src/coldlight/` becomes the one ColdLight, holding the original's work.** It
   is absorbed in four complete batches, never re-written from memory. Each piece keeps its
   behaviour and its look's technique, takes Devagotchi's file and level rules
   ([ADR 0013](0013-one-ui-fabric-tokens-recipes-components-sections-templates-pages.md)), reads
   Devagotchi's colour roles, and gains stories for every state and a test. Each commit names the
   source path and commit it came from.

2. **What comes over as it is** (moved, renamed to the file rules, its behaviour unchanged):

   | Original | Becomes | Why as it is |
   |---|---|---|
   | `svg/filters/` (bevel soft, medium and strong on `feSpecularLighting`; glow; noise on `feTurbulence`; `SvgFilters.svelte` mounted once; the registry) | `ui/src/coldlight/svg/filters/` | real lighting the CSS cannot fake; data-driven already; only its colours are bound to roles |
   | `svg/surfaces/` (NeuPanel, NeuFrame, NeuGauge) | `ui/src/coldlight/svg/surfaces/` | the surfaces that use those filters, within their own budget (point 5) |
   | `behaviors/` (the WAI-ARIA pattern hooks and anatomies, Svelte 5 runes) | `ui/src/coldlight/behaviors/` | the operator's own headless layer: focus, keyboard and ARIA for every kind Devagotchi lacks and for those it built by hand; components D1 (Bits UI, proposed, never installed) is withdrawn if the operator agrees |
   | `components/` kinds Devagotchi lacks (the `chat-*` set, toaster, notification centre, skeleton, empty state, progress, radial gauge, tree, menus, avatar, key-value, log, background scene, dynamic background, and the rest the audit lists) | their level in Devagotchi's ColdLight, PascalCase folders | built and used in DevPulse; they read roles, so the recipes restyle them |
   | `blocks/chat/` (ChatPanel, ChatThread, ThreadList, ChatInput) | the AssistantDock's parts ([ADR 0019](0019-one-phone-shell-the-portal-with-the-assistant-as-one-surface.md)) | the chat already exists |
   | `blocks/knowledge/` (KnowledgeCard, multiple choice, ordering by buttons, not drag) | beside DidYouKnow and KnowledgeDrop ([ADR 0016](0016-every-control-answers-a-hand-and-delight-is-rationed.md)) | the game-like pieces, already accessible |
   | `overlays/` (MinionOverlay, SpriteAnimator: characters driven by signals) | the presence layer: the mark's moods (ADR 0016) | the idea and its signal wiring; the drawings become inline SVG |
   | DevPulse `ChatOverlay.svelte` (a draggable floating chat, minimised to its bar, the same conversation as the chat page) | the AssistantDock on a computer (ADR 0019) | the overlay the operator built |
   | Clyffy `overlay.js` (a CSS orb that opens a panel of threads and approvals) and `cw/presence.js` (idle, listening, thinking and talking; sizes; dragged to a corner; reduced motion) | the dock's launcher and presence on the phone, re-authored in Svelte inside ColdLight with its states and behaviour kept | vanilla JavaScript today; the behaviour is the operator's |

3. **What is re-expressed in Devagotchi's token tiers** (the values become DTCG tokens; colours come
   through Devagotchi's roles, so every piece works in light and in dark):

   | Original | Re-expressed as |
   |---|---|
   | `VISUAL-LANGUAGE.md` | ui.md U18, rewritten to carry both languages: flat vector 2.0 as the default family, and glass depth, bevel relief, glow emission, liquid metal, text neumorphism and circuit grids as families, backdrops and effects |
   | `theme/bevel.css` (seven inset stacks, `off` to `deep`, and `pressed`) | composite `bevel.*` tokens; highlights tinted from spring in light (never white), spring and mint at low alpha in dark |
   | `theme/glow.css`, `theme/blur.css` | composite `glow.*` (spread and tone from the palette) and `blur.*` (at most 16 px, U18) |
   | `theme/backdrop.css` (glow halos and circuit grids per accent) | backdrops chosen by scope ([ADR 0014](0014-visual-families-and-backdrops-are-chosen-by-scope-as-token-data.md)) |
   | `theme/elevation.css` and DevPulse's `depth.css` (ambient, key, fill, contact and rim shadows; neumorphic outset and inset; rim lights; text emboss and glow) | the elevation steps and text depth ([ADR 0015](0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md)) |
   | `theme/surface.css` (glass void to purple, matte, the neumorphic sets with their states) | each family's surface roles (ADR 0014) |
   | `theme/motion.css` and its keyframes (glow pulse, breathe, shimmer, scanline) | motion tokens; a loop only as an ambient effect, within the effects tier (ADR 0015) |
   | `visual/presets/` (seven families, six depth variants each, eleven axes) and `visual/intent-map.ts` | the families as recipe token files; the variants as depth; the intents as tones, mapped per domain in `meta.ts` (ADR 0014) |
   | `renderforge/` (a runtime resolver writing 20 custom properties inline on every instance, a per-kind value falling back to the shared preset) | the same fallback chain written by the token build as static CSS: no resolver at run time, no inline style per instance (ADR 0013) |
   | `tokens/src/primitives/` (the colour wheel, brand and accent colours, gradients for accent, glow, mesh and surface) | the primitive tier; the original palette (teal, pink, purple, lime on slate) kept as a white-label seed set (U20), so the products built on it keep their look from the same build |
   | Clyffy's `cw/components/*/contract.json` and `COMPOSITION-CONTRACT.md` | `<Name>.variants.ts` |

4. **What is dropped, and why.**
   - **Tailwind's `@theme` output** (`theme/*.css` are generated for Tailwind 4): Devagotchi has no
     Tailwind; the build emits plain custom properties.
   - **The run-time resolver:** 20 inline declarations on every instance grow the DOM, and its
     purity rule existed to share one resolver between Svelte and React. Static CSS from the same
     data serves any framework with no code at all.
   - **Dark only**, and the original palette as Devagotchi's default: U17 and C0 (light and dark,
     spring leading) are the operator's later choice for Devagotchi. The palette stays as a seed set.
   - **Endless loops** such as retro's `cl-crt-flicker` (0.1 s, infinite): a flicker can harm
     (WCAG 2.3.1, 2.2.2) and drains batteries. Retro keeps its stepped transitions when touched.
   - **Raster and emoji decoration** (the minion placeholders, Clyffy's cow sprite): U18 keeps
     decoration to CSS and inline SVG; the cow is Clyffy's own; Devagotchi's presence is its mark.
   - **Blur above 16 px** (`blur.2xl`): the cost of glass grows with its radius (U18).
   - **Hex written in scripts** (`overlay.js`'s inline styles): tokens only.

5. **"3x heavy visuals, optimized" becomes an effects tier with budgets per viewport**, so the C0
   look and the original's are both the product: the C0 look (flat vector 2.0, glass where it
   floats) is the default family at the standard tier, and the original's depth is reached by
   family, backdrop and tier, never by default on a weak device. The tiers (from the original's
   motion budgets: reduced, minimal, default, full), their budgets and how one is chosen are
   ADR 0015's.

6. **The batches** (operator, 2026-11-25: complete large batches, never tiny ones):
   - **A, the visual layers:** tokens (bevel, glow, blur, backdrops, elevation and depth,
     surfaces, families and their variants), the SVG filters and surfaces, the effects tier;
   - **B, behaviour and components:** `behaviors/` and every component kind Devagotchi lacks, each
     with stories;
   - **C, the chat:** the chat components and blocks, DevPulse's overlay, Clyffy's orb and presence,
     as the AssistantDock (with chat-space's channel underneath it, POA&M 102);
   - **D, delight:** the knowledge games and the presence layer.

## Considered options

- **Keep Devagotchi's rebuild and leave the original where it is.** Breaks the operator's rule and
  throws away the visual language he asked for by name. Rejected.
- **Use the original as it is, as a package, in place of Devagotchi's.** Brings Tailwind, the
  run-time resolver, dark only, an earlier palette and no stories, and loses Devagotchi's checks
  (contrast as data, stylelint, the catalog, the generated client). Rejected.
- **Depend on DevPulse's `packages/coldlight` from npm or git.** Two sources of one design
  system across repositories, each drifting. Rejected; ColdLight becomes one package from this
  repository later (POA&M 103), and the copies are frozen as sources once absorbed.
- **Absorb only the look (tokens), not the behaviours and components.** Leaves Devagotchi
  hand-building what the operator already built. Rejected.

## Consequences

- Devagotchi's ColdLight grows about fivefold, all of it the operator's own work, and every
  absorbed piece gets the stories it never had, which are also its first visual test (ADR 0018).
- Components D1 (Bits UI) is withdrawn in favour of the original behaviours, once the operator says
  so; until then nothing new is built on either.
- ui.md U18 is rewritten to hold both visual languages; U17's palette and C0 stay the default.
- The four batches are large; each is one POA&M item and closes only with its stories seen by the
  operator, as C0 was.

## The work it creates

Proposed POA&M items ([the POA&M](../../poam.md)): **115** batch A, **116** batch B, **117** batch C,
**118** batch D, each as the audit words it; added to the POA&M on 2026-12-22, open until this
decision is accepted (first drafted as 111 to 114, which the organization audit's items hold).

## Accepted with

- Components D1 (Bits UI) is withdrawn: the original ColdLight's behaviours are absorbed instead (recommended).
- Glass on cards only in sections whose family has a backdrop (recommended).
- On the phone, pulling up opens the assistant (recommended, ADR 0019).
- The original palette is kept as a seed set, not a family; Devagotchi's default seeds stay spring, mint, lime and coral (recommended, ADR 0014 point 8).
- The operator approves each absorbed family by eye in Storybook before it ships (recommended).

## Sources

The original: `VISUAL-LANGUAGE.md`, `RENDERFORGE.md`, `TRUTH.md`, `theme/`, `tokens/src/`,
`visual/`, `svg/`, `behaviors/`, `components/`, `blocks/`, `overlays/` (clyffy `120ee29`); DevPulse
`ChatOverlay.svelte` and `layouts/chat/styles/`; Clyffy `ui/web/static/`. This repository:
[operator rules](../../operator-rules.md), [ui.md](../patterns/ui.md),
[components](../plans/components.md), [ui/design](../../../apps/web/design/README.md).

*Redacted on 2026-12-23, as the repository is public: a local path and a private project's path replaced by generic words. Nothing decided changed.*
