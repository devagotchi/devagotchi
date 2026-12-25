---
status: active
category: ui
type: plan
updated: 2026-12-24
---

# Components first: one shell, one component set, every screen built from them

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-12-15: "properly get this planned out where we properly
  focus on getting our components properly planned out"; before that, the UI is "pathetic",
  with "awful color schemes" and "zero friendly UI or login", and does not "rival desktop
  commander at minimal".
- Pattern: [ui.md](../patterns/ui.md) already says one UI app (U1), and every Rust-string page
  converted to Svelte and then deleted. The product drifted from it; this plan brings it back.
  The operator's experience requirements are its rules U14 to U19: people who do not code, AI and
  machine as one, the assistant always there, light and dark never white, crisp and elevated,
  and the AI web-development stages.
- PR: one per milestone; this plan first (`increment-421/components-plan`).
- Objective: every screen, and every card in the chat, is built from one tested component set
  on one shell with one look. Behaviour comes from maintained libraries; the look comes from
  our tokens; each screen is checked by looking at it.
- Non-goals: new product features before C4 (the operator, 2026-12-15: stop features, fix the
  foundation); the marketing site's redesign (its landing page stays until C7).

## What is wrong today (verified 2026-12-15)

Screenshots of app.devagotchi.com's public pages at 1440 and 390 pixels wide, light theme;
`main-67f9881`. The signed-in pages wait for the operator's browser to connect.

1. **Three looks for one product.**
   - The landing and sign-in pages (Rust) have the logo and a warm header.
   - The app (Svelte, `/home`) has no logo and a flat row of eight words: Home, Asks,
     Machines, Apps, Connections, Ops, Requests, Feedback.
   - Cloud Admin has a green dot for a logo and a header of its own; its menu's background
     stops partway down the page.
2. **Two signed-in apps.** The old Rust frame at `/app` (Overview, AgenticFF, Approvals,
   Machines, You) and the Svelte app at `/home` both exist.
3. **Signed out, the app shows errors instead of sending people to sign in.**
   - `/home` shows a red "Your hub could not be read" under the whole menu.
   - `/cloud` shows Cloud Admin's full menu to anyone, with a warning.
4. **Sign-in is bare.**
   - The form is 730 pixels wide and the tab labels are tiny.
   - "Sign in" appears twice.
   - No passkey or Google button is offered on the page.
   - Nothing says what the product is.
5. **Still Rust-string pages:** sign-in and sign-up, the claim, the owner link, the account
   page, hub settings (`/admin`), approvals, `/operator` and the phone app's frame (`/app`: home,
   machines, boards, attention, offline, focus, swipes and the go-to sheet). These are the
   product as it was meant to be (the operator, 2026-12-20: "CODE WAS NEVER LEGACY OR OLD"): each
   moves into the shell with every feature it has, and none is deleted before its feature works
   there.
6. **The components are all hand-built**: 21 primitives, 4 blocks and 3 patterns, focus traps
   and menus included.
   - Missing what an app shell needs (the switch came 2026-12-20): checkbox, radio, toast, side sheet, dropdown menu,
     command palette, skeleton loaders, empty states, a data table that sorts, filters and
     pages, line and area charts, a code view with highlighting, a terminal, a file preview and
     a folder tree.
   - No headless component library, no chart, code or terminal library, and no form library
     in `apps/web/package.json`.
7. **The chat has three cards** (machines, usage, asks). Desktop Commander's visible UI is file
   previews and a folder browser in the chat; we have neither.

## Decisions proposed

| | Decision | Why |
|---|---|---|
| D1 | **Behaviour from Bits UI 2.x, look from ColdLight's tokens.** Every interactive component (dialog, popover, menu, select, combobox, tabs, tooltip, switch, checkbox) wraps a Bits UI primitive | Headless, accessible and maintained for Svelte 5: focus management, keyboard and ARIA we stop writing by hand |
| D2 | **Maintained libraries for the rest**, current versions on 2026-12-15:<br>• LayerChart 2.17 for charts<br>• Shiki 4.6 for code<br>• xterm.js 6 for the terminal<br>• marked 18 with DOMPurify 3.5 for markdown<br>• sveltekit-superforms 3.1 with Valibot 1.6 for forms<br>• svelte-sonner 1.2 for toasts<br>• @simplewebauthn/browser 14.2 on the page with `webauthn-rs` on the hub for passkeys<br>• `openidconnect` on the hub for Google | Each replaces hand-written code that has gaps (sign-in-and-sessions: the passkey verifier, the unchecked ID token).<br>Noted 2026-12-24: the hub verifies passkeys itself, in-process on aws-lc-rs (`apps/hub/src/identity/accounts/passkey/`). webauthn-rs to 0.5 depends on `openssl` and `openssl-sys`, which `deny.toml` bans; 0.6.3 (2026-12-10) depends on neither (its core uses `crypto-glue`, on RustCrypto). Moving to it waits on those crates passing `deny.toml` |
| D3 | **One shell for everyone.**<br>• The logo, the product's name and the person's menu at the top.<br>• A side menu on a computer, a bottom bar on a phone.<br>• Cloud Admin is a section of that shell for staff, in the same look; Hub settings a section for a self-hosted owner. Refined 2026-12-20 (the operator): Cloud Admin is on its own address (`ops.`), and its chrome is always deep green, light or dark (ui.md U23's `inverse` recipe); the shell and components stay one.<br>• Signed out, every app page goes to sign-in and back | One product, one look; the two admins separated by who they are for, not by two designs |
| D4 | **The operator's palette, never white, never plain black.**<br>• Spring `#CCFC93`, mint `#68E4AD`, lime `#C5EF5D`, coral `#E66570` (the operator's: chosen on 2026-12-12 with ember `#A8370B`, [launch-ui.md](launch-ui.md) L1; spring replaced ember on 2026-12-15, with the gradient spring into mint).<br>• Flat vector 2.0, with glass only on floating layers ([ui.md](../patterns/ui.md) U18).<br>• Light and dark, with tinted surfaces and no pure white ([ui.md](../patterns/ui.md) U17).<br>• C0 shows it applied for the operator's approval | The operator chose the palette; a first draft of this plan wrongly said otherwise |
| D5 | **Physics and surfaces in one place, not in each component** (the operator, 2026-12-16: "quality of life UI … svelteflow and motion … buttons interaction physics surface effects").<br>• Springs by role on Motion 15 (`apps/web/src/coldlight/motion/springs.ts`: press, lift, release, settle), set the way platform springs are, by how long a move looks and how far it overshoots.<br>• Two shared attachments (`motion/physics.ts`): `physics(feel)` (rise under a pointer, sink and give when pressed, spring back; Motion's hover and press, which answer Enter and Space too) and `sheen()` (a soft light following the pointer, the `--cl-color-effect-sheen` token).<br>• Surface effects stay the token set's: elevation, glass on floating layers only, the sheen. Everything still under reduced motion | ColdLight carries the feel once; a component opts in with one line, so the set stays small and every surface moves alike |
| D7 | **Themes by scope** ([ui.md](../patterns/ui.md) U20; the operator, 2026-12-16: "diverse colors … per component per section per page … never relying on overrides … full compliance").<br>• A scheme is a complete, generated set of roles; `data-mode` and `data-hue` on any element choose it, and the cascade carries it inside. Nothing is overridden.<br>• Ramps generated from the operator's four seeds and a neutral, in OKLCH, with Color.js 0.7 (build-time only): it also measures WCAG 2.1 contrast, and APCA as a second opinion.<br>• Every scheme is checked by the build (text, edges, focus, chart lines, status against accent, high contrast, forced colours) and every story by axe in every scheme.<br>• References, not dependencies: Radix Colors (what each of 12 steps is for), Adobe Leonardo (choosing steps by contrast), Material's colour roles (role names), Radix Themes and Adobe Spectrum (nested themes) | The look is authored once, as data; a screen or section only says which scheme it is in, and nothing can drift or override |
| D8 | **A component's variants are data** (the operator, 2026-12-17: "easily create different variants where we easily can change surface color of the typography or the button itself before and then on hover").<br>• A variant is one entry in ColdLight's token files: for each state (at rest, lit under a pointer or keyboard focus, pressed, and on for a toggle) its surface, edge, label, icon and wave, each a role of the scheme, so light and dark come with it.<br>• The token build writes each variant's block (`[data-tone="…"]`), its TypeScript type and its catalog entry, and checks what the component declares is read on what (its `contrast`: a label on its surface, a switch's knob on its track, an edge on the page) in every state and mode: a variant that fails is refused, naming the pair and the shortfall.<br>• Today each Button tone is a hand-written block of nine colours in `Button.svelte`, and its pairs are listed by hand in `READABLE_PAIRS` (`scripts/tokens/build.ts`); Button moves first, then every component with tones (Badge, Card, Alert).<br>• Storybook shows each variant in every state and scheme; later the operator makes and edits variants in the UI (F3, C5) | A new look is one entry, not an edit to a component's CSS and a contrast list kept by hand; nothing overrides anything, and nothing unreadable ships |
| D6 | **Connections and routing are managed on a map** (the operator, 2026-12-16: "connections and routing for different services … truly managed by the UI via the panels we build").<br>• A ColdLight pattern on Svelte Flow 2: the person's AI apps, apps (API keys), agents and machines on one side, the services they reach on the other, the hub between; a line is a route.<br>• Drawing a line grants a route, removing it takes it away; picking a node opens its panel (a side sheet) with every setting it has.<br>• Each edit is one typed endpoint and one MCP tool over one service (U15): the AI can do from chat what the map does.<br>• Today's routes are API keys' `connections` (connections gateway X3), set on the old `/app/keys` page; that page goes when the map has it | One picture of what reaches what, editable where it is seen, instead of forms on separate pages |

## The component set

What exists, and what is added on D1 and D2. Each component has a story for every state, tests
for its behaviour, and Storybook's accessibility check.

| Group | Has | Adds |
|---|---|---|
| Foundations | tokens (colour, type, space, elevation, motion), light and dark | the chosen palette; a type scale and spacing that hold on a phone |
| Shell | UserMenu | AppShell, SideNav, BottomNav, TopBar, PageHeader, Breadcrumbs |
| Inputs | Field, Select | TextField, PasswordField (length meter), Combobox, Checkbox, Switch, Radio, OTP field, form errors from Valibot |
| Feedback | Notice, Pulse | Toast, Skeleton, EmptyState, Progress, Spinner |
| Overlays | Dialog, Popover, Tooltip, Sheet (from the foot, or from the end edge for one record's detail beside its list) | AlertDialog, DropdownMenu, CommandPalette |
| Data | Table (row headers, sortable headers with `aria-sort`, a header that stays, rows as cards on a phone), List, Card, Badge, Meter, CountUp, DataTable (search, chips with counts, sort, pages, chosen rows and their actions, a row's detail, saved views as data), StatTile (figure, change read as good or bad, sparkline, link to its rows; loading, empty, failed) | Avatar, KeyValue, ActivityFeed |
| Charts | BarChart, Donut, Sparkline; on LayerChart: TimeChart (the frame: legend, axes, tooltip, keyboard, the numbers as a table, loading and empty), LineChart, AreaChart (overlapping or stacked) | further charts over time as TimeChart marks, when a screen needs one |
| Content | Code, Diff, Term, Visual | Markdown, CodeBlock (Shiki), Terminal (xterm.js), FilePreview, FolderTree |
| Sign-in | (none) | SignInCard, PasskeyButton, ProviderButton, SessionList |
| Assistant | (none) | AssistantDock (the always-present chat overlay, U16), its message list, composer and inline cards |
| Building with AI | (none) | StageTracker (U19's nine stages), LivePreview with visual edits, Checkpoints |
| Chat cards | three, as separate HTML | the same components, built for the card bundle |

## Screens, by the components they use

| Screen | Built from |
|---|---|
| Sign in, sign up, claim, welcome | SignInCard, PasskeyButton, ProviderButton, TextField, PasswordField |
| Home | PageHeader, StatTile, ActivityFeed, EmptyState |
| Machines, and one machine | DataTable, Badge, Terminal, FolderTree, FilePreview |
| Apps, Asks, Activity | List, Switch, AlertDialog, ActivityFeed |
| Security | SessionList, PasswordField, AlertDialog (sign-in-and-sessions S1 to S6) |
| Hub settings (self-hosted owner) | forms on superforms, Switch, Toast |
| Cloud Admin: overview, insights, customers, staff, plans, payments | StatTile, charts, DataTable, Sheet for a customer's detail (the parts built 2026-12-21; the screens next) |
| Chat cards: file, folder, terminal, machines, usage, ask | FilePreview, FolderTree, Terminal, StatTile |
| Every signed-in screen (commercial) | AssistantDock, docked at the right or as a phone's bottom sheet |
| Build a web app (U19) | the assistant beside a LivePreview, the StageTracker, Checkpoints |

## Milestones

| Id | Milestone | Acceptance | Status |
|---|---|---|---|
| C0 | **The look applied**: the shell with the assistant dock, sign-in, the chat cards and the components, in the operator's palette, light and dark, never white (U17) | the operator approves it | done: approved "for now" on 2026-12-15 after spring replaced ember ([ui/design](../../../apps/web/design/README.md), the [canvas](https://claude.ai/artifact/2U8CsyXCMiNHUnfLqcMNVG)) |
| C1 | **Foundations**: the chosen tokens (the spring palette into ColdLight's ramps, with `action` for the main action beside `accent`; the hub's `tokens.json`; the MCP cards' `card.css`), Bits UI and the libraries in D2, and the components above with their stories | every component's stories render in both themes at both widths; the accessibility check passes | in progress: the tokens are done (2026-12-15; the build now refuses a white or black ground), the components next. 2026-12-21, the dashboard parts Cloud Admin's screens are built from: StatTile; TimeChart, LineChart and AreaChart on LayerChart 2.17 (MIT, its d3 parts ISC and BSD); DataTable on Table, which gained row headers, `aria-sort`, a header that stays and rows as cards; Sheet's end edge; Checkbox's hidden words and mixed state; Sparkline's hidden caption; tokens for chart heights, a scroll region, area fills, the sticky layer and a figure's type. Accessibility from the start: a chart's plot is one keyboard stop whose arrow keys step through its points, read out, with a sentence of summary and the numbers as a table; DataTable's sortable headers carry `aria-sort` and up and down move between rows; StatTile says its change in words. Each with stories for every state and right to left, tests and its catalog entry, every story seen at 390 and 1280 px, light and dark, and checked by axe as Storybook's a11y addon runs it |
| C2 | **One shell**: AppShell everywhere; Cloud Admin and Hub settings as its sections; signed-out pages go to sign-in; the phone app (`/app`), approvals and notifications reachable from it with every feature they have | the three headers are one; every feature of `/app` and approvals works from the shell, and only then is its Rust page replaced | after C1; begun 2026-12-20: Notifications (`/notify`): turning a device on and off, a test approval, and the way to the phone app and approvals |
| C3 | **Sign-in**: sign in, sign up, claim, welcome and Security in Svelte, passkeys on webauthn-rs and SimpleWebAuthn, Google on openidconnect; the Rust pages deleted | sign-in-and-sessions S1 to S5, shown working on the home base server | after C2 |
| C4 | **The app's screens**: Home, Machines, Apps, Asks, Activity | each shown at both widths and themes | after C2 |
| C5 | **The two admins**: Cloud Admin's settings in Svelte, never a link into `/admin`; Hub settings for a self-hosted owner; `/admin` and `/operator` deleted | an operator and an owner each see only their own | after C2 |
| C6 | **Desktop Commander's UI in the chat, and more**: file preview (markdown, HTML, images, PDF pages, highlighted code), folder browser, live terminal for `run` and long operations | each card shown in Claude on a real machine | after C1 |
| C7 | **Nothing left in Rust strings**: the landing page and the public pages | `apps/hub/src/**/web/` holds no page HTML | after C5 |
| C1b | **Physics and surfaces** (D5): springs, `physics()` and `sheen()`, on Button first, then every control and every surface that can be picked up | the operator feels it in Storybook and approves | in progress: Button's interactions and the routing map seen by the operator, "acceptable for starting", 2026-12-17 |
| C1c | **Themes by scope** (D7), in four steps:<br>T1 scopes: `light-dark()` and `data-mode` on any element; no change to the look.<br>T2 generated ramps and hues: spring, mint, lime, coral as whole schemes, the approved look kept (shown side by side before it replaces the hand-picked palette).<br>T3 checks: edges, focus and charts at 3:1, status apart from accent, `prefers-contrast: more`, `forced-colors`, axe on every story in every scheme.<br>T4 sections choose their hue in `meta.ts`; SvelteFlow's colours from roles in one place.<br>F1 type sets by scope (`data-font`), the build writing each whole.<br>F2 the operator's pick, all of: Inter, Atkinson Hyperlegible Next and Mono, Lexend, Geist and Geist Mono, Source Serif 4, JetBrains Mono, as six sets; one file adds another.<br>F3 each person's own choice of mode, hue and type set in their preferences (beside `theme`), with an Appearance panel, and the operator's default for the service.<br>V1 component variants as data (D8): Button's tones first, each state's surface, edge, label and icon one entry the build checks | each step: the build refuses a scheme that fails a check, and the operator sees every scheme in Storybook | T1 done (cbad42d9); F1 and F2 built, and seen by the operator in Storybook: "acceptable for starting", 2026-12-17; T2's generated ramps built 2026-12-20 (the palette's 12 steps per scale from the seeds, the approved look's values kept as steps, every role identical in light and dark to before; roles renamed by what they paint), its hues as whole schemes (`data-hue`) next. V1 built for Button 2026-12-20: its variants are `tokens/component/button.tokens.json` (tone, emphasis, rest and lit, each layer a role, a toggle's on state shared), the build writes each `[data-cl-button]` block, `variants.ts` and the catalog's section and checks every label (4.5:1) and icon (3:1) on its surface in light and dark; the brand variant added; every other variant renders exactly as before (360 computed colours, light and dark, rest and lit, compared in Chromium). Badge, Card and Notice next |
| C8 | **The routing map** (D6): the map, its node panels, routes as typed endpoints and MCP tools (API keys first, then AI apps' and agents' reach) | the operator connects an app to a service by drawing a line, and Claude does the same from chat | after C1b |

## Validation

- Every PR that changes a screen carries screenshots at 1440 and 390 pixels wide, light and
  dark, taken by Playwright from the built UI (`tests/`). "Returns 200" is not a check of a
  screen.
- Every component state has a Storybook story, checked for accessibility.
- Behaviour is tested with Testing Library.
- After each merge, the screen is looked at on the home base server.

## Risks

- **Rebuilding on Bits UI touches every component.** Each one keeps its props and its
  stories, so the screens move one at a time.
- **More dependencies.** Each is maintained, current, and pinned by the lock file. Dependabot
  updates them.
- **Signed-in screenshots need the operator's browser.** Until then, the built UI is shot from
  recorded fixtures.

## Delivery

**DELIVERY INCOMPLETE: proposed, awaiting the operator's look (C0) and decisions D1 to D3.**
