# Devagotchi: what is being built

> ALPHA = PRE-RELEASE. Read [.ai/README.md](../.ai/README.md) first. The stage is `alpha` in
> [.ai/project.json](../.ai/project.json). Nothing is in production. The hub at
> app.devagotchi.com is a test deployment.

This page is the one description of the product. Every other document agrees with it. Where
another document says something different, this page holds and the other document is fixed.
The product statement below is the operator's, given on 2026-11-18. The status table was
checked against the code and tests at `main` 2b3feec.

## The operator's intent, 2026-12-19

In the operator's words, each stated as the industry states it, with where it stands (checked
2026-12-19) and the [POA&M](../.ai/poam.md) item that delivers it. This section holds
over any other document that says otherwise.

1. **Two releases to stand on.** "the solo/founder where they get postgres and optional clickhouse
   … then we have the commercial built version". *Open core*: a **self-managed** release, the more
   limited one (one owner and the people they add, on their own server: Postgres, ClickHouse
   optional), and the **SaaS** release, devagotchi.com, the official branded product with every
   feature. **The hosted service is the priority** (the operator, 2026-12-19: "the solo founder is
   important but the commercially available hosted version is the priority"): its work goes first,
   and the solo release follows from the same core. *Stands:* both run from one core; ClickHouse
   is always installed today (66).
2. **devagotchi.com is the server we work on, and it becomes production.** "I do not need preview
   … i am working on the same server that will eventually become the production". *One
   environment, promoted in place*: a VM runs Postgres, and that Postgres runs Devagotchi for every
   customer. No separate preview server. *Stands:* running on the server's address; its addresses were
   changed today by a preview install line (57).
3. **Each customer gets a truly tailored hub.** "users get the experience of a truly tailored
   hub". *Multi-tenant SaaS, pooled*: each customer a tenant in the shared Postgres, kept apart by
   row-level security, that feels like their own hub: their space, their address, their settings.
   *Stands:* the spaces are built; their own address is 44; the space's screens are 50 to 54.
4. **Thresholds that move a customer before they outgrow the shared database, and tiers that
   pay for the move.** "by the time i need to move them from maybe a shared postgres instance to
   their own dedicated vm or instance, their payment tier will align". *Pool and silo tenancy*
   (as AWS's SaaS guidance names them; ADR 0003): every tenant measured (machines, calls, storage,
   database load); thresholds named per placement; Cloud Admin shows who is near one; the tier
   that crosses it is the one that pays for a dedicated cell or VM; the move keeps their address.
   *Stands:* plans and their limits exist; nothing measures a tenant against a threshold (63);
   the move is 67.
5. **Stats from every self-managed install.** "I need to be able to get stats on deployed instances
   that are self-managed". *Product telemetry from self-managed installs*: each install sends one
   anonymous report a day (counts, build, OS, outcome codes; never content) to devagotchi.com,
   which shows installs, versions and activity. *Stands:* sending and receiving are built
   (`ops/telemetry`, `telemetry_received`); since 2026-12-22 each report carries the install's
   random id and Cloud Admin › Installation › Installs shows what was received (62).
6. **Measurements behind enforced roles.** "a product that has RBAC enforced UI that I can have
   for measurements". *RBAC*: every measurement screen and its endpoint checks a permission
   (`insights:read`, `customers:read` …), in Rust and in Postgres. *Stands:* the permission
   model is built; the measurement screens check "is staff", not a permission (64, then 31).
7. **AgenticFF is AgentHub.** "agenthub and agenticFF where the same thing". One product, renamed
   on 2026-11-29: the board and the factory flow, and what the Go agent-hub had (the AI gateway,
   Studio) is AgenticFF's to absorb, not a second product (commercial-launch 10.4).
8. **Honest and aligned.** "its not even representing the actual landing page at all nothing is
   honest anymore or aligned". *One source of truth for claims*: the landing page says only what
   the product does (anything else marked as coming), and the app looks like the landing page.
   *Stands:* the landing page's step "Ask for your server" promises a server on request, which
   nothing in this core does (the commercial site's claims are not yet checked one by one); the
   app's screens do not share the landing page's look (65).
9. **Friendly, organised screens, held to how the best products work.** "real world practices that
   will result in truly friendly UI that takes the time to bring quality of life efficiency and micro
   optimizations". One taxonomy, the same shape in every domain, drill-down, list views (ui.md U21;
   50 to 54); and quality of life on every screen: speed budgets, an answer to every press within
   0.1 s, skeletons, undo instead of "are you sure?", a command menu and shortcuts, remembered views,
   kept drafts, bulk actions, empty states that teach (ui.md U22; 68 to 70). *Stands:* none of these
   is in the app yet, but copy buttons.
10. **The Desktop Commander competitor, with the phone as the assistant: everything its users
    asked for, and more.** Every tool working on every machine, and each requirement of
    `.ai/machines/research/2026-10-17-desktop-commander-user-evidence.md` proven, not proposed (80). Tools including PDF,
    plugins in the AI marketplaces, messages into a running AI session, the app on Android then
    iPhone, and work kept moving from the phone while machines run (11 to 14, 18, 46, 58, 61).
11. **A solo founder may ask an expert, or have their own instance managed** (59, 60).
12. **A full management panel for growing the service.** "Once I claim the service I should have a
    full management panel SEO, everything for optimizing and growing devagotchi". *A growth
    console*: each page's search title, description and share image, the sitemap and the landing
    page's words edited from the panel; the funnel from visit to sign-up to first machine to first AI
    app. *Stands:* first-party visit counts and Insights exist; nothing of the site or its SEO is
    edited from a screen (71).
13. **The plugin keeps a local copy that syncs with the hosted space.** "the plugin have sqlite to
    synchronize with their account space we host for them". *Local-first sync, server
    authoritative* (ADR 0002): a SQLite copy on the person's machine, kept by change cursors, with
    queued writes acknowledged by the hub. *Stands:* not built (72).
14. **Always reachable, from anywhere.** "always available via wan where we can remind them to
    enable their phone devagotchi app". Machines connect out to the hub, so they are reachable
    with no port opened (built); the person is reminded, in the app and through their AI, to install
    the phone app (73).
15. **Every machine the plugin reaches widens the person's network, and becomes a place to work.**
    "expanding the network making it effortless to then have those systems run installs to setup
    those instances properly as devspaces". *Fleet enrolment and provisioning*: a machine joins in
    one step (built), and from it the hub sets up devspaces (a VM or container made and joined as a
    machine of its own). *Stands:* joining is built; making devspaces is not (74).
17. **The phone, tailored for staff and for customers, with AgenticFF woven in.** Two phone apps on one
    API; tap to full screen, swipe to close back to the last view, an overlay of views to swipe
    through with an Enter button below, pull up for one view and down for another; AgenticFF's
    projects, the AIs' notes and their handoffs on it; an AI that fails three times gets help from
    a different AI. (mobile-experience T1 to T3; agenticff-factory-flow F18; 81 to 83.)
16. **The person's AIs talk to each other across their machines.** "so AI can easily launch
    throughout their internal and have conversations with other instances of itself running on
    different machines". *Agent-to-agent messaging* (Google's A2A protocol is the emerging
    standard): addressed messages between AI sessions on different machines, through the account.
    *Stands:* AgenticFF notes reach an AI at its next tool call (`agenticff/src/inbox.rs`); live
    delivery is 58; conversations across machines are 75.

## The product

Devagotchi is the central point for a solo developer. It has four parts, joined by a hub
that the developer runs for themselves.

1. **A self-hosted Desktop Commander.** Claude, ChatGPT and Codex can run commands, read and
   write files, manage processes and use every other capability on the developer's own
   machines. The calls go through the developer's own hub. A broker on each machine does the
   work.
2. **AgenticFF.** A ticket board that AI agents share. Agents claim tickets, keep notes and
   hand work off. A person approves the steps that need a person.
3. **An Android phone app.** The developer sees their machines, boards and approvals and
   answers approvals from the phone.
4. **Plugins** for Claude Code, Codex and ChatGPT, VS Code and Claude Desktop. Each installs
   once. After that it raises notifications from the hub and tells the developer when an
   update is available.

## The experience it must give

The operator's bar for the whole product, given on 2026-12-05. Every screen, tool and plan
is checked against it. The table says where each part is built and checked, and what is
still open.

- **Driven by its UI, with a rich visual experience.** Everything the engine does has a
  screen. The UI is visual, has interactions and motion, and still loads fast, using the
  latest optimisations.
- **For people who are not developers.** A non-technical person is drawn in, and takes in
  how development works in small pieces, beside the work.
- **Better than Desktop Commander.** It does everything Desktop Commander does, written in
  Rust, and resolves its users' biggest complaints. It has a solo/founder base edition, a
  true mobile version, and clean code grouped by a clear taxonomy.
- **As easy as running as admin, made safe on purpose.** People get the experience of
  someone lazy enough to run everything as admin: their AI just works on their machines.
  That ease is authored, not assumed, so it is secure.

| Part of the bar | Where it is built and checked | Open |
|---|---|---|
| Every capability has a screen; the screen and the AI's tool are one call | [ui.md](../.ai/ui/patterns/ui.md), [api.md](../.ai/engine/patterns/api.md); actions in [agenticff-factory-flow.md](../.ai/agenticff/plans/agenticff-factory-flow.md) F2 to F7 (F2, F3 merged) | Most screens still convert to Svelte on ColdLight ([program](../.ai/product/plans/program.md) step 7) |
| Visual, with interactions and motion | ColdLight components with a story for every state; motion from the Motion tokens, `prefers-reduced-motion` honoured, 48 dp targets ([ui.md](../.ai/ui/patterns/ui.md)) | The factory floor's visuals (factory flow F8) |
| Loads fast | Interaction and frame budgets ([performance spec](../.ai/engine/plans/performance-and-experience.md) §5: admission and queries p95 ≤ 100 ms, frame work ≤ 16.7 ms); the UI's build is in the binary | **No page-load budget yet** (first paint, script size per page): to add to the performance spec |
| A non-technical person learns as they go | Terms, KnowledgeDrops and DidYouKnow beside the screens ([knowledge.md](../.ai/ui/patterns/knowledge.md)); practice hints once per person (factory flow F10) | Seen-once (knowledge K2); every screen's words and drops (K3) |
| Everything Desktop Commander does, its complaints resolved | The gate in [desktop-commander-parity.md](../.ai/machines/archive/desktop-commander-parity-plan.md): every tool proven through a hub on Linux, Windows and macOS, x64 and Arm64; complaints §2, §5 and §9 proven; telemetry (A11): one anonymous report a day from the hub alone, each one readable on `/admin/telemetry` ([docs/telemetry.md](telemetry.md)); feedback (A9): `give_feedback` and the `/feedback` page, which send nothing themselves | The views in the chat (A10, after the actions), complaints §1, §3, §4, §6, §7, §8 |
| Rust, a solo/founder edition, a true mobile version, clean taxonomy | Domain × layer folders, the 500-line cap and bebop ([layout.md](../.ai/engine/patterns/layout.md)); [Editions](#editions); the Android phone app ([mobile-experience.md](../.ai/ui/plans/mobile-experience.md)) | The phone confirmed on the operator's own phone |
| As easy as admin, secure by design | A machine's broker runs as its account by the operator's choice at install; trust by default, irreversible steps ask (2026-10-30); every call within the machine's grants, an approval bound to its exact content and target; secrets typed only on the hub's own page and sealed (factory flow F4); one audit line per action, whichever door it came through (F3); every refusal says what to do next | The opaque secret page (F4, in progress) |

## Where it runs

| Part | Platforms |
|---|---|
| The hub | Linux only, x86_64 and arm64 |
| Machines (the broker and its link to the hub) | Windows, Linux and macOS, x86_64 and arm64 |
| The phone | Android now; iPhone later, installed from the Home Screen (the operator, 2026-12-22: "android for now"; [mobile-experience](../.ai/ui/plans/mobile-experience.md), "Which phone first") |

The hub's image is built for `linux/amd64` and `linux/arm64` (`.github/workflows/image.yml`).
CI's `e2e` job also starts a hub on Windows to drive its probes. That is a test setup, not a
supported platform.

macOS is a target: its broker is built, but a Mac cannot be installed or joined yet. See the
table under "What works today".

## Editions

1. **The free self-hosted / indie edition**, released on GitHub. Each installation is one
   environment with its own owner and local users. It does not host multiple customer
   tenants. Local user permissions belong to this edition.
2. **Managed deployments.** The same release, run for a customer.
3. **The commercial cloud**, powered by Shippin.AI and built by wiredFRONT LLC and AngryVibes
   LLC. Later it becomes the public doorway: Cloudflare, Tailscale, Vaultix secrets, and
   integrations with Lovable, Replit and any AI project. The commercial module is separate
   and comes later, with a free tier and paid tiers. It reuses the accepted self-hosted
   release and adds public hosting and commercial optimizations. The tiers, among them the
   premium ones (a name the customer picks, self-branding), and the addresses are
   [cloud-edition](../.ai/commercial/plans/cloud-edition.md) decisions 3 and 6; the suite around it
   is that plan's "The suite around the service".

The line between core, multi-tenant and cloud code is kept in
[.ai/product/plans/editions.md](../.ai/product/plans/editions.md).

The operator clarified this boundary on 2026-11-20: **one environment is not one account**.
This supersedes the 2026-11-18 restriction against managing local users. Development must
exercise the self-hosted Docker deployment, with a deployment-local test owner credential;
that credential is never a default in the distributed image or source. Branch integration
and the deployment acceptance are tracked in
[release readiness](../.ai/deployment/archive/v0.1-release-readiness.md#self-hosted-baseline-2026-11-20).
These are requirements, not a claim that local-user management or deployment is complete.

## Repositories

| Repository | What it holds |
|---|---|
| `devagotchi/devagotchi` (this one) | The hub, the broker, the link, the local MCP adapter, the phone app's pages, the plugins |
| `devagotchi/agenthub` | AgenticFF. It is a git submodule at `agenticff` and keeps its own migration history |
| the commercial repository (private) | The commercial cloud: the control plane (panel), custom domains, placement and billing. Started 2026-12-06 at the operator's request, after the parity gaps in priority ([cloud edition](../.ai/commercial/plans/cloud-edition.md), "Decisions of 2026-12-06") |

## Licence and stage

- **Licence:** FSL-1.1-ALv2 ([LICENSE](../LICENSE)). Each version becomes Apache-2.0 on the
  second anniversary of its release.
- **Stage:** alpha, which means pre-release ([.ai/README.md](../.ai/README.md)).

## What works today

Status words come from [the path](../.ai/product/archive/path.md):

- **built**: code and a test exist;
- **partial**: some of it is built, and the gap is named;
- **absent**: no code.

The path counts a feature as **done** only when it works on the operator's own server and on their phone.
At 2b3feec the plans record no such receipt for any row below. "Built" here means a test
exists and CI is set up to run it. It does not mean this check ran the test.

| Capability | Status | Evidence at 2b3feec |
|---|---|---|
| Commands, files and processes through the hub, on Linux machines | built | `tests/e2e.py` drives `tests/adapter_probe.py` (local MCP) and `tests/hub_probe.py` (through the hub). The CI `e2e` job runs it on `ubuntu-24.04` and `ubuntu-24.04-arm` (`.github/workflows/ci.yml`). Gaps: reading PDF, DOCX and XLSX, Office writes, and `write_pdf` ([one-user edition](../.ai/product/archive/one-user-edition.md) increments 221, 222 and 223; [parity](../.ai/machines/research/2026-12-05-desktop-commander-gaps.md)) |
| The same, on Windows machines | built | Provider in `engine/machine-engine/src/execution/platform/windows.rs`. CI runs `tests/e2e.py` with the hub on `windows-2022` and `windows-2025`. `windows-11-arm` runs it with `--no-hub` |
| macOS machines | partial | The broker runs on macOS: `engine/machine-engine/src/execution/platform/macos/` (kqueue exits, libproc groups) on the POSIX core in `posix/`, terminal sessions, and the bounded child with a memory watchdog (`bounded/macos.rs`), so documents too ([macos.md](../.ai/machines/archive/macos.md) MAC1 to MAC4). Its tests run only on CI's `macos-latest` runner. The gap: no installer or updater for a Mac (MAC5), no Darwin branch in the hub's `/add` and `/join` (MAC6), and `dist-workspace.toml` `targets` lists no Apple target (MAC7) |
| Docker machine join | built | `engine/hub/src/machines/join/compose.yml`, served by `engine/hub/src/machines/join/compose.rs`. Test `a_container_is_never_asked_to_update_and_is_told_how_to_move` (`engine/hub/src/machines/link/tests/container.rs`). The Docker leg of `tests/compose_join.py` (`--docker`) runs only in `.github/workflows/image.yml` |
| Self-hosted users share one environment | local-user administration implemented; release acceptance tracked separately | `web::people` lets the owner add, edit, disable and reset local users through existing PostgreSQL accounts. `web::one_user` hides organization/invite pages and APIs in single mode. Domain and HTTP tests cover authority, versions and session revocation; hosted build separation remains open in [free edition](../.ai/product/archive/free-edition.md) R4. |
| AgenticFF board: claim, notes, handoff, approvals | built | `agenticff/src/tests/hosted.rs` `native_board_graph_filters_versions_handoff_and_approval_rules`; `agenticff/src/tests/approvals.rs` `an_approval_waits_for_a_person_and_records_the_verdict`. The hub serves the board tools from `engine/hub/src/agenticff/mcp/`. `tests/e2e.py` runs `tests/board_probe.py` |
| Board settings and workflow forms | built; development Docker accepted | Owners/admins edit lease/task defaults, states, work stages and manual moves through versioned PostgreSQL methods. Stale saves retain the draft; standing approvals and used-state meanings are preserved. PR277 passed CI and official-image browser/restart acceptance ([configuration plan](../.ai/agenticff/archive/october-board-configuration.md)). Shared catalogs and bindings are being integrated separately ([shared-workflow plan](../.ai/agenticff/archive/october-shared-workflows.md)). |
| AgenticFF as a software factory | mostly absent | [agenticff-factory](../.ai/agenticff/archive/agenticff-factory.md), milestone table: F12 done, F5a built, F1, F2 and F5 partial. Not started: F1b, F3, F4, F4b, F5b, F5c, F6, F8, F8b, F9, F10, F11 and F13 to F23 (completion gated on checks, plan before code, proof of work, review agents, the notification outbox, the project overview, and the rest) |
| Android phone app, installable | built, never on a real phone | `engine/hub/src/site/pwa.rs`. `tests/android_browser.py` claims a one-user hub on an emulated Pixel 7 in the runner's Chrome, driven by Playwright (`--channel chrome`), and checks `Page.getInstallabilityErrors`; CI runs it on `ubuntu-24.04`. No real-device test exists yet (increment 253) |
| Web push to the phone | built, tested only against a fake push service | `engine/hub/src/notify/push/mod.rs`. Test `notify_this_phone_then_an_approval_buzzes_it_encrypted` (`engine/hub/src/web/tests/mod.rs`) sends to a fake push service. Nothing has been sent through a real push service |
| Approval email | absent | The hub's mailer (`engine/hub/src/identity/web/email.rs`, over `engine/hub/src/notify/mail.rs`) sends sign-in links, the test message from `/admin` and the early-access "let in" notice. It sends no approval email. Increment 259 |
| Desktop notifications | absent | There is no `devagotchi watch` (262) and no companion popup (263). The hooks plugin (`plugins/devagotchi-agenticff/hooks/hooks.json`) has `SessionStart`, `PostToolUse`, `Stop` and `SessionEnd` only, with no notification hook (264) |
| Claude Code plugin | partial: installs and asks for the hub; no signed-in session recorded | Marketplace `.claude-plugin/marketplace.json`. Installing asks for the `hub_url` in `plugins/devagotchi/.claude-plugin/plugin.json` (required, no default), and the **connect** skill guides hosted or self-hosted (plugins plan F1). Codex brings the skills and no connector; the person adds their hub with `codex mcp add`. Test `no_manifest_names_a_hub_until_the_person_gives_one_and_claude_names_its_seat` (`engine/hub/src/mcp/tests/plugins.rs`). [plugins](../.ai/clients/plans/plugins.md) records an install into a throwaway config on 2026-11-13, made when the plugin still pointed at app.devagotchi.com, and no signed-in session (G7) |
| Codex plugin | partial: installs, cannot set the hub | `plugins/devagotchi/.codex-plugin/plugin.json` has no `userConfig`. Increment 211 |
| VS Code extension | absent | No VS Code extension exists in `plugins/` (increment 268). `engine/connectors/catalog/microsoft/vscode-copilot.json` is connect steps for VS Code's MCP config, not an extension |
| ChatGPT Desktop | absent | Increment 269. `engine/connectors/catalog/openai/chatgpt.json` is the web surface (`"surface": "web"`) |
| Claude Desktop | partial | `devagotchi setup` writes the MCP entry into Claude Desktop's config ([README](../README.md), "Install: one line, for you or your AI"). The local package (`.mcpb`, increment 269) does not exist |
| Update notice in the UI | absent | The hub has no release check (increment 240) and no update notice or button (241). The plugins' notice (270) is not built either. Machines already follow the hub's build (`tests/machine_update_probe.py`, run by `tests/e2e.py` on Linux when it is given two builds with `--update-builds`) |
| Connections: outside services through the hub (added at increment 337) | built, tested against stand-ins only | `engine/hub/src/connections/`: 27 key-based services (`catalog/model.rs`, each checked against its own API docs). Agents call them with `connection_call` and `email_send`; an app's server code calls them with an API key that names them (`POST /api/v1/connections/call`, `apps/`); a connection's key may stay in the person's Vaultix (`vaultix/`, set on `/admin`). The screen is `ui/src/routes/(app)/connections/`. An AI starts adding one with `connection_add` and the person types the key on the hub's own page, `/input?request=<id>` (`engine/hub/src/input/`, agentic factory flow F4). Tests `connections::tests::agents`, `::screen` and `::ask`, `input::tests`, `connections::apps::tests`, `connections::email::tests`, `connections::vaultix::tests`, all against a stand-in service and a stand-in Vaultix. No call has reached a real service or a real Vaultix yet ([connections gateway](../.ai/connections/plans/connections-gateway.md), X4 and X5 receipts). OAuth connections (X7b) are absent |
| Sign in with Shippin | partial: the card exists, untested end to end | The card is one of the Sign-in cards on `/admin`, in `engine/hub/src/identity/web/sign_in_cards.rs`. Tests `the_switch_hides_shippin_and_keeps_the_install_secret` and `a_fresh_hub_shows_shippin_off_until_an_issuer_is_saved` (`engine/hub/src/identity/web/tests/shippin.rs`). `tests/nomen_probe.py` signs in against a fake Nomen, but only in the hub's `nomen` auth mode. No test signs in through the card on a one-user hub (226). Nothing has signed in through the real Shippin issuer |

## What the code is

Measured at 2b3feec, with the `agenticff` submodule at its pinned commit 5c1499c.

How it was measured:

- Every file from `git ls-files`, plus the submodule's own `git ls-files`.
- Lines counted as `wc -l` counts them, blank lines and comments included.
- A **test** line is in a `tests/` directory, a `tests.rs`, a `*_tests.rs`, or the repository's
  top-level `tests/`. In any other Rust file, everything from a `#[cfg(test)]` line directly
  followed by a `mod` line, to the end of the file, is test.
- Counted: Rust under `crates/`; TypeScript, JavaScript, CSS and HTML under `apps/`;
  JavaScript and CSS under `engine/hub/src/`; and the Python under the top-level `tests/`,
  reported on its own.
- Not counted: `reference/` (the upstream Desktop Commander copy), generated files (`*.d.ts`,
  `apps/desktop/src/generated/`, `apps/desktop/src-tauri/gen/`), SQL migrations, lockfiles,
  SVG, the scripts under `scripts/` and `audit/`, and JSON, Markdown, YAML, TOML, shell and
  PowerShell files. The hub's site words (`engine/hub/site/`) are JSON, so they are not
  counted.

### Rust, per crate

| Crate | Non-test lines | Test lines |
|---|---:|---:|
| `engine/hub` | 54,214 | 37,002 |
| `agenticff` | 9,275 | 5,080 |
| `engine/machine-engine` | 8,759 | 4,967 |
| `engine/kernel` | 2,746 | 2,693 |
| `interfaces/mcp` | 2,444 | 1,016 |
| `platform/contracts` | 1,784 | 266 |
| `runtime/link` | 1,310 | 399 |
| `platform/ipc` | 1,175 | 158 |
| `runtime/devagotchi` | 843 | 2,212 |
| `platform/store` | 729 | 127 |
| `engine/connectors` | 83 | 445 |
| **Total** | **83,362** | **54,365** |

Other code, non-test: `apps/website` 1,723 lines, `apps/desktop` 1,245 (its Tauri Rust
included), `apps/turnkey-video` 736. The Python tests under `tests/` are 10,208 lines.

### The hub, per module

Non-test lines of Rust, JavaScript and CSS under `engine/hub/src/`. The Rust here is 54,208
lines; the other 6 of the crate's 54,214 are `engine/hub/build.rs`.

| Module | Lines | What it is |
|---|---:|---|
| `web` | 19,133 | Every page and form, split across the areas below |
| `identity` | 7,221 | Accounts, sign-in, sessions, the OAuth server, API keys |
| `site` | 4,804 | The site's words, brand, discovery files and the app manifest |
| `machines` | 3,609 | Machines, their link, join and update |
| `agenticff` | 3,493 | How the hub serves AgenticFF: MCP tools, registry, issue lifecycle |
| `tenancy` | 3,232 | Organisations, members, plans, the operator |
| `config` | 2,651 | Hub configuration and live settings |
| `ops` | 1,776 | Audit chain, analytics, ClickHouse statistics |
| `workflows` | 1,746 | One-link workflows such as "connect my server" |
| `login` | 1,608 | `devagotchi login` (device sign-in) |
| `mcp` | 1,546 | The hub's `/mcp` surface and machine tools |
| `kernel` | 1,244 | The lexicon and dictionary tools |
| `notify` | 991 | Web push, email, signals |
| `offers` | 959 | The site's network offers |
| `connections` | 784 | Outside services called through the hub |
| `serve`, `cli`, `extensions`, `store`, `lib`, `test_keys` | 1,232 | The running hub and its command line |
| **Total** | **56,029** | |

### Share by product area

All counted code, non-test: 88,887 lines. That is the Rust crates, the three apps, and the
hub's JavaScript and CSS. The Python tests are not in it.

| Area | Lines | Share | What is counted |
|---|---:|---:|---|
| Desktop Commander core | 27,347 | 30.8% | `machine-engine`, `ipc`, `link`, `mcp`, `contracts`, `connectors`, `runtime/devagotchi`, `apps/desktop`; the hub's `machines`, `mcp` and `workflows`, and the machine, connect and workflow pages |
| Accounts and sign-in | 16,320 | 18.4% | The hub's `identity` and `login`, the sign-in, passkey, OAuth, email-link, claim and device pages, the account and API-key pages, sign-in config, mail |
| AgenticFF | 14,425 | 16.2% | `agenticff`, the hub's `agenticff`, the approvals page, the board and ticket pages |
| Shared plumbing | 8,331 | 9.4% | `platform/store`, the hub's `serve`, `cli`, `store`, page shell, site words and style, audit, health, signals, the rest of `config` |
| Multi-tenant and commercial | 6,910 | 7.8% | The hub's `tenancy`, `offers`, `extensions.rs`, the organisation, operator, offers and hosted pages, tenancy config |
| Marketing site | 6,794 | 7.6% | `apps/website`, `apps/turnkey-video`, the hub's landing and public pages, discovery files, and the visit counts behind them |
| Kernel (lexicon, dictionary, AI capture) | 3,990 | 4.5% | `engine/kernel`, the hub's `kernel` |
| Admin (`/admin`) | 2,100 | 2.4% | The `hub_settings*` pages, live settings, the one-user switch |
| Phone | 1,625 | 1.8% | The `/app` shell and home, web push, the service worker, the app manifest |
| Connections gateway | 1,045 | 1.2% | The hub's `connections` and its page |

The phone's own share is small because the phone shows pages that belong to other areas. The
board and ticket pages count as AgenticFF, the machine page as Desktop Commander, and the
account pages as accounts.

## Where things are documented

| Subject | Canonical document |
|---|---|
| What is being built (this page) | `docs/product.md` |
| How every agent works in alpha | [.ai/README.md](../.ai/README.md), [AGENTS.md](../AGENTS.md), [lifecycle](../.ai/process/patterns/lifecycle.md) |
| Core, multi-tenant and cloud; the licence | [.ai/product/plans/editions.md](../.ai/product/plans/editions.md) |
| The order of work, and what "done" means | [.ai/product/archive/path.md](../.ai/product/archive/path.md) |
| The one-user edition's increments (208 to 269, and 270 from the operator's later clarification) | [.ai/product/archive/one-user-edition.md](../.ai/product/archive/one-user-edition.md) |
| Desktop Commander tools and gaps | [.ai/machines/research/2026-12-05-desktop-commander-gaps.md](../.ai/machines/research/2026-12-05-desktop-commander-gaps.md), [plan](../.ai/machines/archive/desktop-commander-parity-plan.md) |
| The AgenticFF board contract | [docs/agent-board.md](agent-board.md), [agenticff/README.md](../agenticff/README.md) |
| AgenticFF as a software factory | [.ai/agenticff/archive/agenticff-factory.md](../.ai/agenticff/archive/agenticff-factory.md) |
| The phone | [.ai/ui/plans/mobile-experience.md](../.ai/ui/plans/mobile-experience.md), [.ai/ui/archive/spec-phone-app.md](../.ai/ui/archive/spec-phone-app.md) |
| Plugins | [.ai/clients/plans/plugins.md](../.ai/clients/plans/plugins.md), [plugins/README.md](../plugins/README.md) |
| Sign-in and identity | [.ai/identity/archive/identity-model.md](../.ai/identity/archive/identity-model.md) |
| Security | [docs/security-baseline.md](security-baseline.md) |
| Running a hub | [docs/deploy.md](deploy.md), [deploy/compose/README.md](../deploy/compose/README.md), [engine/hub/README.md](../engine/hub/README.md) |
| The free and cloud editions' plans | [free edition](../.ai/product/archive/free-edition.md), [cloud edition](../.ai/commercial/plans/cloud-edition.md) |
| How code is written | [.ai/engine/patterns/shared-rules.md](../.ai/engine/patterns/shared-rules.md) |
| Decisions | [.ai/decisions/](../.ai/) |
| What changed | [CHANGELOG.md](../CHANGELOG.md) |
