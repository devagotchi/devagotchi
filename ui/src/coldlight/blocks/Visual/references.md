# Visual: Devagotchi's flat vector 2.0 style

The reference every visual in `Visual.svelte` is drawn to (operator, 2026-12-12: "unique flat
vector 2.0 visuals that will be colocated code"). A new visual follows it and is added as a
`kind`, never as an image file.

## The style

- **Flat, with depth from layers, not gradients**: each object is two or three flat shapes, the
  back one a shade deeper (`deep`), offset down and right by 3 units, as a hard shadow.
- **Geometric and soft**: rectangles with large corner radii (6 to 10 units in a 120 by 96 box),
  circles, pill shapes. No outlines; edges come from colour.
- **One backdrop blob** behind each object in `soft` (the accent's subtle tint), slightly off
  centre, so visuals sit on the page instead of floating.
- **Light from the brand**: the object's body in `body` (spring), its working parts in `spark`
  (mint, live) and `glow` (lime, new or waiting), and `surface` for screens and paper.
- **A spark of life**: two or three small mint or lime dots or arcs around the object, the only
  decoration. They twinkle (opacity only) unless motion is reduced.
- **Readable at 48 units**: no detail smaller than 3 units, so the smallest size still reads.

## The colours (theme tokens, never raw values)

| Part | Class | Token |
|---|---|---|
| backdrop | `soft` | `--cl-color-accent-subtle` |
| body | `body` | `--cl-color-accent-fg` |
| body's shadow | `deep` | `--cl-color-accent-fg-lit` |
| screens, paper | `surface` | `--cl-color-bg-surface` |
| lines on a screen | `line` | `--cl-color-border-default` |
| live parts | `spark` | `--cl-color-effect-spark` (mint) |
| new or waiting parts | `glow` | `--cl-color-effect-glow` (lime) |
| dark parts (a phone's frame) | `ink` | `--cl-color-fg-default` |

## The set

`hub` (the service), `machine` (a person's computer or server), `ai` (an AI app), `phone` (the
installed app), `person` (the person), `connect` (a link between two of them), `empty` (nothing here yet).
