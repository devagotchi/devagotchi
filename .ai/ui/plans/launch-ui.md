---
status: active
category: ui
type: plan
updated: 2026-12-19
---

# Launch: the Devagotchi look, claim in the UI, machines through the plugin, the chat overlay

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-12: "I do not care if I have to break app.devagotchi.com, I
  want it right for launch." In full: machines added by an AI go through each client's
  marketplace plugin (Claude first): the AI sends the person to the browser, the request queues
  on the dashboard and by email, and the phone pulls the UI through the installed app. The UI
  gets surface material: unique flat vector 2.0 visuals in co-located code; tooltips, popup
  modals, motion and effects, organised and clearly named for app-wide use. Svelte 5 runes,
  SvelteKit, SvelteFlow and motion set up properly, for easy-to-absorb visuals and logs, with a
  tailored phone version. Colours **#A8370B, #68E4AD, #C5EF5D, #E66570** (on 2026-12-15 the
  operator replaced #A8370B with spring **#CCFC93**, the light gradient; see L1). References created and
  kept co-located. The commercial version is claimed in the UI itself, an AI may paste the claim
  link in chat with plain words that the claim code is only an installation formality, and the
  built-in admin password must be changed at first login. Signing in to the cloud opens a
  friendly dashboard with charts in the Devagotchi theme, the base of a hypermodular matrix
  later. Code co-located, boring and repeated, so the build's tabs read as a taxonomy. The
  commercial version offers a chat overlay with its dashboard.
- Objective: each milestone below, merged and running on app.devagotchi.com.

## Milestones

| Milestone | What | Where it lives | State |
|---|---|---|---|
| L1 | **The Devagotchi theme**: the four colours as ColdLight palette ramps (ember #A8370B, mint #68E4AD, lime #C5EF5D, coral #E66570) mapped to the semantic colours in light and dark, every pair WCAG AA (the token build refuses less); the server-rendered pages' palette (`apps/hub/site/default/tokens.json`) the same | `apps/web/src/coldlight/tokens/`, `apps/hub/site/default/tokens.json` | done with ember; redone with spring `#CCFC93` in place of ember (the operator's, 2026-12-15) in [components.md](components.md) C1, with the MCP cards |
| L2 | **Motion and effects**, app-wide and named: `Reveal` (motion's `inView` and `animate`), `CountUp` (`svelte/motion` Tween), `Pulse`; reduced motion respected | `apps/web/src/coldlight/primitives/{Reveal,CountUp,Pulse}/` | done |
| L3 | **Charts**: `Sparkline`, `BarChart`, `Donut`, SVG on tokens (the chart series `--cl-color-series-1..4`), drawn in with CSS | `apps/web/src/coldlight/primitives/{Sparkline,BarChart,Donut}/` | done |
| L4 | **Flat vector 2.0 visuals**: `Visual` (hub, machine, ai, phone, person, connect, empty), its style reference beside it | `apps/web/src/coldlight/blocks/Visual/` (`references.md`) | done |
| L5 | **Flows** with SvelteFlow: `ConnectionMap`, the person, their AI apps, the hub and their machines as a live map | `apps/web/src/coldlight/patterns/ConnectionMap/` | done; the machine-add flow drawn as it happens comes with L8 |
| L6 | Home and the console's Overview on L1 to L5: counting figures, calls over time, the setup map, calls by tool, plan mix, visuals in empty states, sections in order | `apps/web/src/routes/(app)/home/`, `.../tenancy/overview/` | done |
| L7 | **Claim in the UI**: a hosted hub nobody is set to run is claimed in the browser like a one-owner hub, and its owner runs it (`HubConfig::claim_allowed`, `Hosting::is_operator`). The claim link in its log (and in the chat, when an AI installed it) says the code is only an installation formality; there is no built-in password: the claimer sets their own (or a passkey) at once, and the code ends | `apps/hub/src/engine/config/mod.rs`, `identity/web/claim.rs`, `serve/mod.rs` | done; a Svelte claim page with the theme next |
| L8 | **Machines through the plugin**: the AI's `machine_add` gives the person the line; the machine asks to join under that name; it queues on Home's **Waiting for you** (`machines_waiting_get`: only names this person asked to add) and is approved there with the code the machine shows (`machines_approve`, RFC 8628's check that the machine in front of the person is the one joining). Next: the same request by email and as a push to the phone app | `apps/hub/src/machines/http.rs`, `machines/devices`, `identity/accounts/oauth/device.rs`, `apps/web/.../home/Waiting.svelte` | dashboard done; email and phone next |
| L9 | **The phone version**: layouts tailored to the phone, installed as the app | `apps/web/` | next |
| L10 | **The chat overlay** on the commercial dashboard | the cloud edition's `ui/` | next |

## Second wave (operator, 2026-12-12 evening)

The request, in short:
- Claiming is tested for real on the commercial server, on its Postgres. The first-run steps are:
  - the claimer sets the built-in admin's new password;
  - they give a username, checked for availability as it is typed, plus their email and name, or take all of these from Google;
  - all of it is written to Postgres.
- Google sign-in, and username and password sign-in.
- A Desktop Commander that answers its users' complaints and does more.
- An approval asked by the AI (through the plugin) is answered on the dashboard, by email, on the phone, or from the chat. Wherever it is answered, it is the same view and the same endpoint.
- The plugin shows stylized visuals in the chat that still load fast.
- The look is flat vector 2.0 with depth: text has elevation, and buttons change surface with motion when used.
- Each role sees its own features:
  - a customer whose role allows it has **Cloud Admin** in the avatar menu (top right), and a way back to the customer view;
  - Cloud Admin is a panel with a left menu: a primary taxonomy with nested routes.
- Dashboards with charts, plus an overview that combines them. Own tracking or AdSense, and the AI marketplaces' data, ahead of submitting the plugins to every marketplace.
- The AI prompts the person to add a machine, they click yes, and the machine activates. On request, the AI installs Claude or Codex from the vendor's latest stable release. For Claude, the person clicks a link in the chat to approve the install, as its terms require, and that click is effortless.
- Each person's data and machines are strictly grouped under their identity.
- PDF and every Desktop Commander feature, plus the most requested ones, working and proven.
- A way to turn measurement on, so the service can be measured and improved.

How each is built (the decisions; the sources behind L14, L15 and L17 are in
[launch-ui-research.md](../research/2026-12-12-launch-ui.md)):

- **One ask, every surface.** Every decision waits in one list, `GET /api/v1/asks`, and is answered through one endpoint. The kinds:
  - a machine asking to join;
  - a request for access to a machine;
  - a root step;
  - an AI's `approval_request`;
  - installing an AI's command line.

  The dashboard card, the phone page, the email, the push and the in-chat card are all views of the same ask, and all link to its one page, `/asks/<id>`. Answered anywhere, it is answered everywhere, because the state is the row in Postgres. Each kind keeps its own owner and store; asks is a read model over them, not a second store.

  Deciding stays the person's act, signed in to the hub, with a passkey for a root step. It is never a tool call from the chat: an AI cannot approve its own request, and a chat client's tool call carries the AI's token, not the person.
- **Roles in the shell.** The avatar menu (top right) holds:
  - who is signed in;
  - Your account;
  - **Cloud Admin**, for staff and operators only;
  - Sign out.

  Cloud Admin is its own shell at `/cloud/…`. Its left menu is built from nested `meta.ts` files, sections and then their pages, so the folders are the taxonomy:
  - Overview;
  - Customers: accounts, sign-ups, staff;
  - Revenue: plans, payments;
  - Product: marketplaces, releases;
  - Insights;
  - Settings.

  Its menu has a way back to the customer view. The engine refuses whatever a role may not do, so the menu only mirrors the engine.
- **First run.** Claim, then the password, then **Finish your account**:
  - a username, checked live: unique hub-wide, case-insensitive, letters, digits and dashes;
  - the name and email;
  - or **Continue with Google**, which fills them.

  Then Home. Sign-in takes a username or an email.
- **Measurements.** Turned on and off in Cloud Admin, Settings, in the same build; no internal build. They are first party, kept in the hub's own store, with no third-party tracker on the dashboard and its CSP kept strict.

  AdSense shows ads; it does not measure. If ads are wanted, they belong on the marketing site, not in a customer's console.
- **In-chat UI.** Small cards rendered in the chat (MCP Apps, `ui://`), each one self-contained, on the same tokens. A decision shown there links to its ask page.
- **Machines and AI command lines.** `machine_add`, then the person runs the line, then the ask, then online. Installing Claude Code or Codex is an ask carrying the vendor's own installer, latest stable, and runs only once the person approves it.
- **Proof.**
  - Desktop Commander parity: a matrix of its tools and its users' top complaints, with each row proven on a real machine through app.devagotchi.com.
  - Isolation: two accounts on the commercial server, each seeing only their own machines and data.

| Milestone | What | Where it lives | State |
|---|---|---|---|
| L11 | **Cloud Admin shell and the avatar menu**: the left menu from nested `meta.ts` (Overview; Customers; Revenue; Settings), the operator console moved into it (`/tenancy/*` is now `/cloud/*`), the way back, buttons and headings with depth and motion | `apps/web/src/routes/(cloud)/`, `apps/web/src/coldlight/patterns/UserMenu/` | done |
| L12 | **First run**: the claim (and an owner link) lands on `/welcome`: a username checked as it is typed (one namespace across the hub, migration 0058, `devagotchi.username_tenant`), the name and email, or **Fill from Google**, which links Google and fills the blanks; Home asks until it is done; sign-in takes a username or an email | `apps/hub/src/identity/accounts/profile/`, `identity/profile/`, `migrations/0058_usernames.sql`, `apps/web/src/routes/(app)/welcome/` | done; its username lookup never matched (the SQL function's parameter lost to the `name` column), so no sign-in by username worked until migration 0060 (increment 412), and the Google-link page said "Email, username or password is wrong." where only a password is typed |
| L13 | **One ask, every surface**: `asks_list` reads every kind from its own owner (a machine joining, an AI's access request, a root step, a board approval, an AI's request for input) into one list; each ask names its one page, where its owner decides it as before (no second way to decide); Home and `/asks` (built for the phone) show the list and reread it, so an ask answered anywhere leaves every list. Every new ask is announced the same way (`Push::announce`): pushed to the person's phones and, when the hub can send mail, emailed to their address with the link to its page (root steps, approvals, access requests and requests for a key; the hub's other pushes stay pushes). In the chat, `request_access`, `approval_request` and `connection_add` show the ask card, whose one button opens the same page | `apps/hub/src/agenticff/input/asks/`, `notify/push/service.rs`, `mcp/apps/ask.html`, `apps/web/src/routes/(app)/asks/` | done |
| L14 | **In-chat cards** (MCP Apps): the MCP server serves `ui://hub/machines` and `ui://hub/usage` (`resources/list`, `resources/read`), and `machines` and `get_usage_stats` name them in `_meta.ui.resourceUri` (and ChatGPT's `openai/outputTemplate`). Each card is one HTML file on the hub's palette, flat with depth, counting and rising where motion is allowed, following the chat's theme, fetching nothing, opening the dashboard through the chat. The ask card comes with L13 | `apps/hub/src/clients/mcp/apps/` | done (machines, usage); the ask card with L13 |
| L15 | **AI sets up the machine and its AI command line**: `ai_cli_install` asks the person first (an input request naming the machine, the vendor's own installer, stable where the vendor has a channel, and its source), announced like every ask; asked again with the request it says `approved` and the command, which the AI runs with `run` on the person's own machine as them, then the vendor's sign-in in the person's browser. The machines skill tells Claude to install only this way. The tool list still shrank (`lexicon_handoff` takes Clyffy's bundle as JSON) | `apps/hub/src/machines/clis/`, `services/clients/plugins/devagotchi/skills/machines/` | done |
| L16 | **Insights and measurements**: Cloud Admin's Insights (`/cloud/insights/overview`) draws every chart at once over 7, 30 or 90 days from `ops_insights_get` (the operator's analytics report, staff-readable, totals only): visitors, accounts made, active this week and waiting as counting figures; visitors day by day; the way in from a visit to a first command; the AI apps and sign-ins people joined with; devices; the pages most visited; referrers and campaigns. Measurement is first party, kept in the hub's own store, with no outside tracker (no AdSense: it shows ads, it does not measure); Settings, Measurements opens how long visits are kept (`/admin#visits`), and counting itself is set at deploy (`analytics.enabled`). Marketplace data next, once the plugins are listed | `apps/hub/src/ops/analytics/http.rs`, `apps/web/src/routes/(cloud)/cloud/insights/` | done; marketplace data next |
| L17 | **Desktop Commander parity, proven live**: every Desktop Commander tool's counterpart called for real by Claude as the person, through app.devagotchi.com, on the operator's Windows laptop, with no setup: commands, an interactive REPL, a 75 s job, processes, files, search, PDF (write, read, draw, edit), Word, Excel, URLs, config and usage. It found `read_multiple_files` and `read_image` refused there (their file session ignored #384's own-machine case): fixed, and the journey test covers it | `docs/parity/desktop-commander.md`, `apps/hub/src/clients/mcp/callers/files.rs` | done on Windows; Linux, macOS and the new build next |
| L18 | **Isolation, proven live** with two accounts | a proof run on app.devagotchi.com | next |
| L20 | **Claim the panel, and start over** (operator, 2026-12-14: "we reload from scratch if necessary … so i can effortlessly claim the true panel to manage this effectively with non technical staff"). The installer:
- `--operators none` clears the operators, so a hosted service is claimed in the browser by whoever installed it;
- `--reset DOMAIN` takes a last backup, deletes the data and installs fresh, unclaimed, keeping the TLS certificates;
- a re-run keeps the image the hub follows (before, a re-run without `--track` would have moved app.devagotchi.com onto core's image) and its domain;
- the install ends with the claim link and what to do with it.

The chain was checked in code: a claim teaches the hub its owner, and a hosted hub's owner is its operator, so Cloud Admin is in their menu | `deploy/compose/install.sh`, `deploy/compose/README.md` | done; the reset of app.devagotchi.com is the operator's run |
| L21 | **The plugin knows which hub it is pointed at** (operator, 2026-12-14: one plugin on every marketplace, "based on their endpoint knows if its commercial or self-hosted"). Every hub answers `/.well-known/devagotchi.json` with:
- its edition: `cloud` (devagotchi.com) or `self-hosted` (one owner's);
- its MCP address and where to sign in;
- whether anyone may sign up;
- its claim page, only while it is claimable.

Nothing about anyone on it. The connect skill reads it first and guides each person by it. The editions doc sets out how each edition is claimed and run | `apps/hub/src/site/web/discovery.rs`, `services/clients/plugins/devagotchi/skills/connect/`, `.ai/commercial/plans/editions.md` | done |
| L22 | **CI on the operator's CI server** (operator, 2026-12-15: "[it] is the CI server for now", to see results on the home base server sooner). Measured before:
- a pull request's checks took about 45 minutes, set by the Windows e2e legs (32 to 45 minutes);
- merge to the home base server took 2 to 2.5 hours: the Release took 98 minutes, most of it the macOS builds (54 to 68 minutes), then the cloud image and follow-core.

The CI server's runners live in a VM of their own. Each one has GitHub's Ubuntu runner image, its own Docker daemon sharing its network, sccache, its crates and rustup kept, and a clean start before each job. The Ubuntu x86_64 legs run there for trusted events only; a fork's pull request runs on GitHub. Pull requests keep the whole matrix (2026-12-03). Main's runs no longer cancel each other.

Next: sccache on GitHub's macOS and Windows release builds (the image must carry all six, since a hub hands its build to joining and updating machines), and the cloud's follow-core started by the core Release | `.github/workflows/ci.yml`; on the CI server, its runners' own script | runners up; routing in review |
| L19 | **app.devagotchi.com keeps up with main** (operator, 2026-12-13: "have it where [the server] pulls the latest changes and lets us see as we get the saas"). The path: a merge, then core's Release builds it, then the hub image (`sha-<core7>`), then the cloud's follow-core pins it and checks it, then the cloud image `:main`, then the home base server pulls it within 5 minutes. What held it back, and the fix: the macOS builds now run as a job of their own (`build-local-artifacts-apple`), but the image still waits for them, because it carries them: #402 let it go ahead without them, so a3ef2d7a's image failed to stage the macOS archives, and #406 restored the wait; queued Releases piled up behind each other (now one runs and only the newest waits); merged pull requests' CI kept the macOS runners (`closed.yml` cancels it); and the cloud's 10-minute schedule fired three times in 30 hours, because GitHub throttles it, so core's image job must start follow-core itself (`hosted`, which needs `CLOUD_FOLLOW_TOKEN`: the operator's step) | `.github/workflows/release.yml`, `.github/workflows/closed.yml`, `.github/workflows/image.yml` | done but for `CLOUD_FOLLOW_TOKEN` |

## Validation

Each milestone: the UI's check, lint and build; its stories in Storybook; then what it shows on
app.devagotchi.com.

## Delivery

**DELIVERY INCOMPLETE: L1 to L8 (dashboard part) and L11 to L17 done, L19 done but for `CLOUD_FOLLOW_TOKEN`; L9 (phone), L10 (chat overlay) and L18 (isolation, proven live) next.**
