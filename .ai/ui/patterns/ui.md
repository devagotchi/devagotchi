# Pattern: the UI, Svelte on ColdLight

This page is how every screen of Devagotchi is built. The authority is the operator's:
- [operator rules](../../operator-rules.md), "The UI";
- [the program](../../product/archive/program.md) §1;
- the operator's decision of 2026-11-25: **all existing UI converts to Svelte**.

The shared rules G1 to G14 in [README.md](../../engine/patterns/shared-rules.md) hold here too. The foundation (program
step 5) built the checks for U2's `fetch`, U4, U5, U6 and U13, run by `.github/workflows/ui.yml`;
the others arrive with the first domain's screens (step 7), and until each one exists, review holds
its rule. How to work in `apps/web/` day to day is [ui/README.md](../../../apps/web/README.md); every component
and token, with what each is for, is [ui/CATALOG.md](../../../apps/web/CATALOG.md).

## What converts

| Existing UI | Where it is | Becomes |
|---|---|---|
| The hub's server-rendered pages | `apps/hub/src/**/web/`, HTML built in Rust strings | Svelte routes per domain in `apps/web/`. A Rust page is deleted once its Svelte route and its JSON (`http.rs`) ship |
| The original AgenticFF UI | `agent-hub/web/src`: React 19, 20 routed screens, 3,770 lines, 414 lines of CSS | Its screens and the API calls each makes are the spec. No code is carried over |
| The website | `apps/website`: React, React Aria, Style Dictionary | SvelteKit, prerendered for search engines |
| The desktop inspector | `apps/desktop`: Tauri and React | Svelte in the same Tauri shell |

The original AgenticFF screens, by the domain each goes to:
- **agenticff:** board, task, new task, notes;
- **identity:** agents and the agent editor, roles, tokens, login, connect;
- **settings:** settings and its tabs;
- **ops:** audit and audit retention, actions (the action feed);
- **machines:** machines, a machine, GUI sessions;
- **access** (under machines until the access domain is ported): requests, grants, role
  bindings;
- **policy:** policy, changes;
- **providers:** subscriptions, providers;
- **guides:** guides, a guide, guide updates.

## Rules

**U1. One UI app.**
- `apps/web/` is a SvelteKit app. The hub serves its build.
- The landing page is prerendered and SEO-friendly; the rest sits behind sign-in.

**U2. The UI is dumb.**
- It reads and writes only through the engine's JSON interfaces (`interfaces/http`, each
  domain's `http.rs`), and decides nothing the engine owns (G1).
- A screen shows what the API answers, including its refusals' `next`.
- Check: no `fetch` outside `apps/web/src/api/` (ESLint), and the API client is generated from the
  hub's Rust (`devtool/api-codegen`, [api.md](../../engine/patterns/api.md)): `apps/web/src/api/generated/` is never
  edited, and `call` is the one fetch.

**U3. Folders are the navigation.**
- Routes mirror the engine's domains: `apps/web/src/routes/(space)/<domain>/<tab>/+page.svelte`.
- Each domain folder has a `meta.ts` with its label, order and icon. The navigation and tabs
  are built from those files (`import.meta.glob`), never wired by hand.
- Check: every engine domain with an `http.rs` has a route folder, and every route folder has
  a `meta.ts`.

**U4. Style Dictionary makes all CSS.**
- Tokens live in `apps/web/src/coldlight/tokens/`, in DTCG JSON, as three layers:
  - primitive (raw values);
  - semantic (roles: surface, text, accent, danger, space-m, step-0, …);
  - composite (typography, elevation, focus ring).
- Style Dictionary emits them as CSS custom properties (`--cl-*`) and TypeScript. Primitive tokens
  are never emitted, so a component can only reach a role.
- Type and space are fluid `clamp()` scales between a phone and a desktop.
- Layout uses flex and grid primitives. A component decides its own layout with a container
  query; pages have no viewport breakpoints of their own.
- Check: stylelint rejects a literal colour, size, weight or font, and a `--cl-*` name the build
  does not emit, and names the token to use. The token build refuses text under WCAG AA contrast
  in either theme.

**U5. ColdLight grows bottom up.**
- `apps/web/src/coldlight/` holds `tokens/`, `primitives/`, `blocks/`, `templates/` and
  `patterns/`, imported as `#coldlight/…` (a subpath import: SvelteKit 3 retired `$lib` aliases).
- Primitives come first: button, field, select, badge, notice, dialog, card, list, tabs,
  table, code, diff.
- Blocks are made only of primitives, templates only of blocks and primitives. Patterns are
  whole experiences, such as resolving a conflict.
- A level imports only from the levels below it. Check: ESLint's `no-restricted-imports`, per level.

**U6. Each component keeps its variants with it.**
- `Button/` holds `Button.svelte`, `Button.variants.ts`, `Button.stories.svelte` and
  `Button.test.ts`. Its variants are data, not copies: the CSS selects each with a
  `data-<axis>` attribute, and `expectVariantsStyled` fails a test when the data and the CSS
  disagree. `<Name>.variants.ts` also says when to use the component, its props and its
  accessibility; the catalog is generated from it.
- Check: every component folder has a story and a test (review until bebop B4).

**U7. Storybook shows every state.**
- Every ColdLight component, and every page in each of its states: loading, empty, error,
  refused, conflict and full.
- Stories use recorded API answers, not hand-written ones.

**U8. Nothing is hardcoded.**
- Words come from content files, ready for translation.
- Limits, options and choices come from the API's configuration.
- No number, colour, label or URL is written in a component.

**U9. Failures help.**
- Every error shows what happened, why, and what to do next, from the refusal's
  `{code, message, next}`.
- When the API offers a fix, the error offers it as a button.
- Nothing fails silently or shows a raw stack.

**U10. Conflicts are resolved in a friendly popup.**
- When a change meets a newer version (`changed_since_read`, an import that collides, a stale
  setting), the popup offers keeping the incoming change, keeping the existing one, or merging
  both.
- It previews the result as a clear red and green diff before anything is written.
- It is a ColdLight pattern: one implementation, used everywhere.

**U11. Logging and audit are visible.**
- Every write shows what was recorded: its audit line or receipt.
- Each domain has a friendly dashboard of its state and recent activity, with live updates
  over the hub's event stream.

**U12. Versions come from code.**
- The UI's version is the hub's build. Settings > About shows the build, its channel and the
  UI's version.
- No version is typed by hand anywhere in the UI.

**U13. Accessible by default.**
- Keyboard first, with labelled controls and 48 dp touch targets.
- Svelte's accessibility warnings fail the build.

## The product's experience (the operator's requirements)

These six rules hold every screen to what the operator asked for: on 2026-12-12 (the colours, the
chat overlay, tooltips, modals, motion) and on 2026-12-15 (people who do not code, AI and machine
as one, the assistant always there, light and dark but never white, the AI web-development
template).

**U14. Built for people who do not code.**
- Every screen states its outcome in plain words ("laptop finished: all tests passed"), and keeps
  the technical detail one step away: in an expandable detail, a tooltip, or a Term with its
  KnowledgeDrop ([knowledge.md](knowledge.md)).
- No task asks the person to know what a port, token, CLI flag or exit code is. The product
  carries the industry terms; the person sees what they mean.
- Check: each screen's primary task can be finished by reading only its visible words.

**U15. AI and machine are one surface.**
- Every capability is one operation, reached the same way by the person's click and by the AI's
  MCP tool call: one typed endpoint (`http.rs`) and one tool (`mcp.rs`) over one service.
- What the AI does and what the person does land in the same activity stream (ADR 0008),
  credited to who acted, and show in the same components. The person sees outcomes, never the
  transport.
- The operator, 2026-12-15: "MCP baked in so machine code and AI both work as one and the user
  will not be able to tell the difference."
- Check: no capability exists only for the AI or only in the UI.

**U16. The assistant is always there** (commercial edition).
- A chat overlay, the assistant dock, is present on every signed-in screen. It is never a page
  of its own.
  - On a computer: docked at the right, collapsible, opened with a keyboard shortcut.
  - On a phone: a bottom sheet.
- It knows the screen and what is selected on it.
- Its answers render as the app's own components (the machine card, the file preview, the
  terminal, the ask).
- Asking it and clicking the screen do the same things (U15).

**U17. Light and dark, never white, never plain black.**
- Two themes, both built from the operator's palette (L1). Spring `#CCFC93` leads; it replaced
  ember on 2026-12-15. With it: mint `#68E4AD`, lime `#C5EF5D`, coral `#E66570`.
- **Light:** grounds and surfaces tinted from spring, never beige. The signature gradient runs
  from spring into mint.
- **Dark:** a deep green ground, never plain black, with the four colours at full strength on it.
- Each colour has a shade for text and lines in each theme that meets contrast: the deep shade
  in light, the colour itself in dark. Its fills (tiles, the gradient) carry ink text in both.
- No page, panel or surface is pure white (`#FFFFFF`), nor pure black in dark. Every text pair
  meets WCAG AA.
- Check: the token build refuses `#FFFFFF` and `#000000` as a surface.

**U18. Crisp and elevated.**
- **Type:** one UI typeface with tabular figures and a five-step scale (13, 15, 16, 22, 32),
  plus a monospace for machine output.
- **Edges:** one-pixel hairlines.
- **Elevation:** six steps, each one role (ADR 0015 point 1, built in batch A): `ground`, `rest`,
  `raised`, `menu`, `overlay`, `float`, made of five shadow parts (ambient, key, fill, contact, rim)
  in tokens (`tokens/composite/depth.tokens.json`), with glass above them; each family redraws the
  parts, and the flat band under a control (`elevation.rest`, `elevation.lift`) stays the C0 look.
- **Two visual languages, chosen by scope** (ADR 0012, 0014; built in batch A): flat vector 2.0 is the
  default family; the original's glass, retro vector, neumorphic, chrome and stark are families a
  section takes with `data-family`, over a backdrop it takes with `data-backdrop` (wash, glow, the
  circuit grid, a mesh); the original's bevels and glows are tokens; the effects tier (`data-fx`:
  lite, standard, full) decides how much is drawn. How: `apps/web/src/coldlight/README.md`.
- **Flat vector 2.0:** flat fills and crisp vector shapes with one soft shadow per step. The
  gradient is kept for brand moments: the mark, the passkey, the person's own chat bubble.
- **Glass, at times:** only on layers that float over the page: the assistant dock, a header,
  menus, toasts, notifications; and the cards of a section that has a backdrop (ADR 0014 point 5),
  as frost with no blur. Never on a list's rows (checked in every story).
  - Blur of at most 16 px.
  - A solid surface when the browser lacks `backdrop-filter` or the person asks for
    `prefers-reduced-transparency`.
- **Fast:** colour, gradient and glass are CSS, and visuals are inline SVG. No raster image is
  used for decoration.
- **Motion:** an interactive element lifts on hover and sinks on press, within 120 ms, and stays
  still under `prefers-reduced-motion`.

**U19. Guided as a senior engineer would guide.** For a person building a web app with their AI,
the product follows the loop the leading AI app builders proved:
- chat beside a live preview;
- planning before building;
- visual edits on the preview;
- checkpoints with one-step rollback;
- one-click deploy to a live address.

It walks the person through the delivery stages a senior engineer runs. Each stage is named in
plain words, records its industry artifact, and shows what the AI does next and what the person
approves.

| Stage | What the person sees | What the product records |
|---|---|---|
| 1. Brief | what they want, in their words | a product brief: users, problem, core flows (PRD) |
| 2. Plan | the pages, the data, what done means | spec, data model (ERD), decisions (ADRs), acceptance criteria |
| 3. Workspace | a machine to build on, its secrets kept safe | environment provisioning; secrets in Vaultix |
| 4. Start | the app's skeleton in their look | project template and design tokens |
| 5. Build | each change in the preview, undo at any step | commits and pull requests, reviewed diffs, checkpoints |
| 6. Data and sign-in | where things are kept, who can get in | schema and migrations, authentication |
| 7. Check | "everything works" or what does not | tests, accessibility and performance budgets (CI gates) |
| 8. Ship | a link to try, then live on their address | preview deployments, promotion, custom domain and TLS (CD) |
| 9. Run | is it up, who uses it, what went wrong | logs, errors, uptime, analytics, rollback (observability) |

The person speaks in their own words; the product authors it in the platform's terms (the
brief, the spec, the pull request) and shows it back to them in plain words.

**U20. Themes by scope, generated whole, never overridden** (the operator, 2026-12-16: "diverse
colors … per component per section per page … never relying on overrides … full compliance").
- **One global mode, the person's** (the operator, 2026-12-20). A new visitor gets their device's
  light or dark (`prefers-color-scheme`). Each person can choose System, Light or Dark in Settings ›
  Profile › Appearance (the approved switch: Light, Dark, Auto); the choice is saved to their account and in a cookie, so the hub writes
  `data-mode` on `<html>` before the first paint (no flash of the other theme), and every open tab
  and device follows within a second. There is no theme switch on a page, a board or a section: a
  scope may only *invert* (U23's `inverse`), never choose the person's mode for them.
- **White-label seeds** (the operator, 2026-12-20). An operator running their own copy sets up to
  four seed colours in Cloud Admin › Settings › Brand. The schemes are generated from them as below;
  a set whose roles cannot all meet their contrast targets is refused, saying which role fails and
  by how much. The status roles (success, warning, danger, pending) are never re-seeded.
- **A scheme is a complete set of colour roles**, generated by the token build: every role
  (ground, text, line, accent, status, chart, surface effect) has a value in it, checked.
- **Three axes, set on any element**, and everything inside follows by the cascade:
  - `data-mode="light" | "dark"` (unset: the person's system setting), through `color-scheme`
    and `light-dark()`, so a dark card can sit on a light page;
  - `data-hue="spring" | "mint" | "lime"`, which rebinds the accent family only. Spring is the
    default. Coral is not a hue (the operator, 2026-12-20): it means stop and failed, so it stays
    the danger tone alone. Status roles (success, warning, danger, pending) never change with the hue, so
    their meaning holds everywhere;
  - `data-font="<type set>"`, which sets the type: each set names its families for four roles
    (interface text, running text, headings, code), and the build writes, whole, every token they
    change. Several are offered, and more are added later (the operator, 2026-12-16): `system`
    (the default), `inter`, `atkinson` (low vision), `lexend` (easier reading), `geist` and
    `serif` (Source Serif 4 for reading, Inter for controls), each with a code face.
  - **Adding a type set is one file**, `apps/web/src/coldlight/tokens/semantic/font.<name>.tokens.json`:
    its roles and, in `$extensions["coldlight.typeset"]`, its label, what it is for and its
    fonts. A font comes from an open-licensed package (Fontsource, installed as a dev
    dependency, its licence shipped with it) or from a file in the repository with its licence
    beside it; the build refuses one without. The build finds the file and writes its CSS, the
    list a picker shows (`tokens/build/fonts.ts`) and its row in the catalog. Fonts are bundled,
    split by alphabet, and fetched only where a page uses them; nothing loads from another site.
- **A page, a section or a component picks its scheme; it never restyles another.** Components
  read roles (`var(--cl-color-…)`) and nothing else; no component sets a role, and no screen
  reaches into a component's CSS. A section's hue is declared once, in its `meta.ts`.
- **Generated, not hand-picked:** each colour is a 12-step ramp in OKLCH from the operator's seed
  (the seed itself is one of its steps), and each role is the step that meets its contrast target
  in that scheme. Built 2026-12-20: `apps/web/src/coldlight/tokens/primitive/palette.seeds.json` names
  each scale's seed and pins the approved look's values to their steps; `apps/web/scripts/tokens/palette.ts`
  generates the other steps as `palette.<scale>.<1-12>` (spring, mint, lime, coral, neutral, amber),
  lightest to darkest. Roles are grouped by what they paint: `color.bg`, `color.fg`,
  `color.border`, a family per tone (`fg`, `fill`, `on-fill`, `subtle`, `-lit`), `color.brand`,
  `color.diff`, `color.chart`, `color.effect` (apps/web/README.md). The four seeds and the neutral are the only colours written by hand.
- **Checked for every scheme, in the build** (WCAG 2.2 AA): text 4.5:1 (large text 3:1);
  component edges, focus rings, icons, chart series and map lines 3:1 against what they sit on
  (1.4.11); the accent never confused with a status colour; no white or black ground (U17).
  - `prefers-contrast: more` gets a stronger variant of each scheme (text 7:1, edges 4.5:1).
  - `forced-colors: active` maps every role to the system's colours, and nothing relies on a
    background colour alone to show its edge or state.
- **Checked in the browser:** every story, in every scheme, passes axe with no violations.
- **Only Baseline widely available CSS** (supported in every major browser for 30 months):
  custom properties, `@layer`, `color-scheme`, `light-dark()`. Newer features (`@scope`, style
  queries) wait until they are.

**U21. One taxonomy, the same shape in every domain, the same files in every folder** (the operator,
2026-12-19: "hypermodular organized colocated boring predictable files and folders repeating over
and over … that reflects in taxonomy grouped UI regardless if configuration settings, or browsing an
overview and drilling down and different views on the dashboard").

- **One taxonomy.** The engine's domains are the screen's domains, in the same words (U3): machines,
  agenticff, identity (apps, keys, security, profile), input, connections, ops, settings for a person;
  tenancy (customers, staff, plans), insights, providers and the service's settings for the operator.
  The navigation, the settings and the search are all grouped by it; nothing is grouped another way.
- **Every domain has the same four kinds of page**, each in its own folder:
  - **Overview** (`<domain>/+page.svelte`): what needs the person first, then the domain's numbers.
    Every number links to the rows behind it.
  - **List** (`<domain>/<things>/+page.svelte`): filter, sort, search, and views of the same rows
    (cards, table, timeline); the view and its filter are in the address, so a view can be shared
    and saved.
  - **Detail** (`<domain>/<things>/[id]/+page.svelte`): one thing, with tabs (summary, activity,
    settings); every row of a list opens one, and every detail links back up.
  - **Settings** (`<domain>/settings/+page.svelte`): the domain's settings, grouped as the taxonomy
    groups them, also shown together in the one Settings area.
- **Every page folder holds the same files, named the same way:** `+page.svelte` (loads and saves
  through `src/api/`), `+page.ts`, `<Name>View.svelte` (draws, no IO), `<Name>View.stories.svelte`
  (every state), `<Name>View.test.ts`, `content.ts` (its words), `fixtures.ts` (recorded answers),
  `state.ts` (its states). Nothing is shared from a parent folder but `meta.ts` and the ColdLight
  components; a second page never imports a first page's files.
- **Check** (`apps/web/scripts/structure.test.ts`, in CI): every engine domain with an `http.rs` has its
  route folder and `meta.ts`; every domain has its overview; every page folder has its files; the
  count of pages off this shape only falls.

**U22. Quality of life: every screen fast, forgiving and efficient** (the operator, 2026-12-19:
"real world practices that will result in truly friendly UI that takes the time to bring quality of
life efficiency and micro optimizations"). Built once in the shell and ColdLight, so every page has
it. The sources: Nielsen Norman Group's ten usability heuristics and its response-time limits (0.1 s
feels instant, 1 s keeps the flow, 10 s keeps attention); Google's Core Web Vitals (web.dev); WCAG
2.2; the GOV.UK Design System's error messages; Material 3's and Apple's undo over confirmation.

*Fast*
- **Q1 Budgets.** At the 75th percentile: Largest Contentful Paint ≤ 2.5 s, Interaction to Next Paint
  ≤ 200 ms, Cumulative Layout Shift ≤ 0.1. Measured in CI on every page, and from real people
  first-party (platform-foundations T3). A page over a budget fails CI.
- **Q2 An answer to every press within 0.1 s:** the control shows it is working; past 1 s, progress;
  past 10 s, the work goes on in the background and a notification says when it is done.
- **Q3 Skeletons, not spinners:** a loading page shows its own shape, and nothing moves when the data
  arrives.
- **Q4 Optimistic changes** for what can be undone (a switch, a rename, archiving): shown at once,
  put back with the hub's reason if it refuses.
- **Q5 Fresh without reloading:** the account's event stream updates lists in place
  (sessions-and-events E3); kept data says how old it is.

*Forgiving*
- **Q6 Undo, not "are you sure?":** what can be undone happens at once with "Undo" for ten seconds; a
  confirmation only for what cannot, saying exactly what is lost; privileged and irreversible needs a
  typed confirmation and a fresh passkey (mobile-experience A3).
- **Q7 Errors at the field,** in plain words: what happened and what to do; everything typed kept
  (U9).
- **Q8 Nothing typed is lost:** a form keeps its draft across a reload or a page change; long forms
  save as they go.

*Efficient*
- **Q9 A command menu** (Ctrl+K, ⌘K) on every screen: go anywhere, search anything by name, run any
  action this person may, as Linear, GitHub and VS Code do.
- **Q10 The keyboard reaches everything:** shortcuts for the common actions, listed with `?`; focus
  lands on the work (the first field, the first error); Escape closes, Enter sends.
- **Q11 Remembered:** each list's view, filter, sort and density, the last tab and project, per
  person, and views saved by name (U21's views in the address).
- **Q12 Bulk actions:** select, select all that match, act once, one undo.
- **Q13 Everything has an address:** a link to every detail, filtered list and tab; copy beside every
  id and link; times relative with the exact time on hover; numbers with their units.
- **Q14 Fewer steps:** one main action per screen; fields filled from what the hub knows (U2);
  technical detail one step away (U14).

*Everywhere*
- **Q15 Empty states teach:** what this is, why it is empty, and the one action that fills it.
- **Q16 On the phone:** the main action within the thumb's reach, targets of 44 px, the right keyboard
  for each field, no sideways scroll.
- **Q17 The person's settings respected:** reduced motion, light or dark, larger text, more contrast.
- **Check:** every page's stories show its empty, loading, refused and done states; Playwright checks
  each page's budgets, that every action is reachable by keyboard, and that its empty state has its
  action; the structure check (U21) asks for each.

**U23. Recipes: every scope names a recipe, never a colour** (the operator, 2026-12-20: "themes
page/section/component recipes that we start to establish so when we implement code"). A recipe is
a named, complete set of token choices for one scope, written once and chosen by name. It gathers
what is already decided and built, in one place:

- **Where the look is defined** (read these before any UI work):
  - the approved look, light and dark: [ui/design](../../../apps/web/design/README.md) (Landing, Home, Sign
    in, Chat cards, Components; approved "for now" on 2026-12-15) and its canvas;
  - the decisions: [components.md](../plans/components.md) D1 to D8 (Bits UI behaviour, one
    shell, the palette, physics and surfaces, themes by scope, variants as data, the routing map);
  - the motion, in code: `apps/web/src/coldlight/motion/` (`springs.ts` with the springs themselves as
    tokens in `tokens/composite/motion.tokens.json`, `physics.ts`,
    `interaction.ts`);
  - the landing page's principles and scenes: [landing.md](../../site/archive/landing.md) (real views
    by the real code, recorded examples, one idea per scene that the visitor does);
  - the phone and the browser: [mobile-experience.md](../plans/mobile-experience.md),
    [mobile-navigation.md](../archive/mobile-navigation.md),
    [browser-experience.md](../archive/browser-experience.md).
- **Page recipes** (set by the route group's layout, never by a page):
  - `app`: the customer's workspace on `app.`: the Page ground under the spring wash, the domain's
    hue from its `meta.ts`.
  - `ops`: Cloud Admin on `ops.`: the same ground; its chrome (top bar and side menu) in the
    `inverse` recipe, deep green in light and deeper in dark (the operator, 2026-12-20, refining
    components D3's "the same look"), so staff always know where they are. On `app.`, staff see one
    "Cloud Admin" link in the person's menu and the side menu, never the panel's sections
    (the operator, 2026-12-20).
- **Section recipes**, the approved surfaces and elevation steps (`data-surface` on a region):

  | Recipe | For | Ground | Elevation |
  |---|---|---|---|
  | `page` | the page itself, under the spring wash | canvas | flat |
  | `surface` | cards, panels, forms, a machine row | surface, hairline edge | card |
  | `raised` | the hovered card, popovers, a lifted tile | surface | lifted |
  | `soft` | wells, code, empty states, a table's header | surface-sunk | flat |
  | `menu` | menus and the person's menu | surface | menu |
  | `glass` | only what floats: header, assistant dock, toasts, phone notifications | glass (blur at most 16 px; solid under `prefers-reduced-transparency`) | glass |
  | `inverse` | the staff chrome; a tooltip (dark on light, light on dark) | the other mode's canvas | flat |
  | `brand` | the mark, the passkey, the person's own chat bubble, the lock screen | the spring-to-mint gradient | card |

  `inverse` flips `color-scheme` on its region (`data-mode`, built in components C1c T1), so every
  role and component inside follows by the cascade; nothing inside is restyled.
- **Component recipes** (components D8: a variant is data, one entry per state; built for Button,
  `apps/web/src/coldlight/tokens/component/button.tokens.json`, the pattern every component with tones
  follows):
  - **Kinds of button, as approved:** primary (the `action` role: ink with spring text in light,
    spring with ink text in dark), brand (the gradient), secondary, ghost, danger ("End session"),
    and the icon button. Other components take tones: neutral, accent, success, warning, danger;
    the meanings are fixed: spring the brand, mint live and done, lime new and more, coral stop
    and failed.
  - **States, each one entry with its surface, edge, label, icon and wave:** rest; lit (under a
    pointer or keyboard focus, with a focus ring you can see); pressed; on (a toggle); disabled;
    busy ("Saving", with its spinner); invalid (a field's coral edge and its message below it).
  - **How it answers a hand** (components D5, in `interaction.ts`): a control picks one of
    `tap` (an ordinary action), `commit` (the one action a screen is for), `go` (next, open,
    back: the underline draws and the arrow slides on), `toggle`, or `caution` (destroy or refuse:
    it does not rise and does not bounce). Each moves four layers (label, icon, surface, wave) in
    three phases: lit (the label, then the icon, then the surface rises, and the words float a pixel
    above it on their own `float` spring, a beat later: two layers, not one), pressed (the surface
    sinks and gives while the words go down less, at once, and the wave spreads from the pointer or,
    for a key, the middle), released (the surface springs back and the words settle after it).
    Each interaction says how far its words float and hold back (`go` and `caution` keep them
    still). Only the surface scales; words move by whole pixels and never shrink (the operator,
    2026-12-20: "the typography itself has a physics effect and color change").
  - **Springs, not durations** (tokens, `tokens/composite/motion.tokens.json`, built into Motion's
    options and CSS `linear()` easings): `press`, `lift`, `release`, `settle`, `float`, `arrive`, each set by
    how long the move looks and how far it overshoots. `sheen()` is a soft light that follows the
    pointer on a surface that can be picked up. Under reduced motion nothing moves; colours still
    change.
- **The theme switch, as approved:** Light, Dark, Auto (Auto follows the device), on the person's
  menu and in Settings › Profile › Appearance (U20).
- **Check:** every component's story renders each recipe in each state, in light, dark, every hue
  and more contrast, and fails on a contrast miss or an axe violation (U20); stylelint refuses a
  colour, shadow or motion value that is not a token (U4); a recipe name not in the catalog fails
  the build.

## Anti-patterns

- CSS written by hand outside the token build. A page restyling another page's classes.
- New UI built as HTML in Rust strings. That is today's server-rendered pages; they are
  converted, not extended.
- A business rule in a component.
- A route added without its domain folder and `meta.ts`.
- A page folder missing one of U21's files, or borrowing a parent's or another page's.
- An overview number that does not open its rows, or a row that does not open its detail.
- A spinner where the page's shape fits; an "are you sure?" for what could be undone; a form that loses what was typed.
- A hand-written navigation list.
- A component without a story.
- A pure white surface or a plain black one (U17), or a palette other than the operator's.
- A theme switch on a page, board or section, instead of the person's one global mode (U20).
- A colour, shadow or motion value written in a component instead of chosen by a recipe (U23).
- A component or screen that sets a colour role, or restyles another component, instead of
  choosing a scheme (U20). A colour written outside the seeds.
- Glass on anything that does not float, or a gradient used as decoration (U18).
- A capability only the AI can reach, or only the UI (U15).
- The assistant as a page of its own instead of the dock on every screen (U16).
- Jargon a person must understand to finish a task (U14).

## What this replaces

- [hub-pages.md](hub-pages.md) still holds the existing server-rendered pages until each one
  is converted. No new page is written that way.
- The hand-written sheets under `apps/hub/src/**/web/` and `web/style/` (#269) are replaced by the
  token build, not extended.
