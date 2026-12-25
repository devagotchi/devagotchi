---
status: superseded
category: ui
type: history
updated: 2026-12-21
superseded-by: .ai/ui/README.md
---

# ui/: the UI boundary

The program's §8 card for this boundary ([program.md](../../product/archive/program.md)).

- **Owns:** every screen of Devagotchi (the hub's pages, the website and the desktop inspector as
  each converts) and ColdLight, its design system: the tokens, primitives, blocks, templates and
  patterns, their stories, their tests and the catalog.
- **Serves:** people, through the hub, which serves the static build (U1); and the people and AIs
  who build screens, through [CATALOG.md](../../../apps/web/CATALOG.md) and [catalog.json](../../../apps/web/catalog.json).
- **Settings:** none of its own. Words come from content files, and limits, options and choices
  from the engine's configuration (U8). Versions come from the hub's build (U12).
- **Depends on:** the engine's JSON interfaces only, through `src/api/` (U2). Nothing in the Rust
  workspace depends on it.
- **Pattern:** [ui.md](../patterns/ui.md). **Checks:** stylelint (tokens only, known tokens),
  ESLint (level boundaries, no `fetch` outside `src/api/`), svelte-check (accessibility warnings
  fail), `expectVariantsStyled`, the token build (contrast, name collisions) and the catalog check,
  run by [ui.yml](../../../.github/workflows/ui.yml).
- **Intake:** components from other projects (the operator's DevPulse project among them)
  come in only by being rewritten here to ui.md; nothing is shared until its reuse is confirmed.
