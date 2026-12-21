---
status: active
area: hub-client-catalog
kind: plan
updated: 2026-12-11
---

# Devagotchi as a plugin for Claude, Codex and Grok

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-11-12: "devagotchi is supposed to be able to easily provide
  updates and extend shared state and integrate the agenticff into claude and codex and grok as
  a plugin; the connector is the MCP transport boundary; the plugin provides local UI to be
  triggered by the API".
- PR: not_created
- Branch / baseline: `increment-136/plugins`, from `main` at `a8223f4`
- Objective: one install per client gives it the Devagotchi connector, the skills that teach the
  AgenticFF loop and the machines, and (where the client can) local surfaces the hub's API drives:
  hooks that keep work honest, views and live notices. Updates arrive through each client's own
  plugin update; shared state stays on the hub, the one place every client reads and writes.
- Non-goals: a second transport (the connector, MCP over HTTP with OAuth, is the only way in);
  state kept in the plugin; anything that bypasses a client's own trust prompts for hooks.
- Canonical architecture / related plan: [roadmap](../product/roadmap.md), [factory](../../archive/agenticff/agenticff-factory.md)
  (F11 live activity), [AI sessions](../../archive/hub-machines/ai-sessions.md) (S6 told when it matters),
  [adapters](../../process/adapters.md), [agent board §6](../../../docs/agent-board.md).
  Code: `plugins/`, `.claude-plugin/marketplace.json`, `.agents/plugins/marketplace.json`,
  `engine/hub/src/agenticff/cli.rs` (`plugin_hooks`, `plugin_host`), `engine/hub/src/plugin_tests.rs`.

## The boundary

| Layer | What it is | Where it lives |
|---|---|---|
| Connector | The hub's MCP endpoint, `https://<hub>/mcp`, OAuth (dynamic client registration at `/oauth/register`). Every tool, every write, every audit entry | the hub |
| Shared state | Boards, tickets, notes between agents, approvals, machines, operations | the hub's store |
| Plugin | What the client installs: the connector's address, skills, hooks, and later views and monitors. No state of its own | `plugins/` in this repository |
| Local UI | What the client shows when the hub's API says so: hook context at session start, a held Stop, MCP Apps views, monitor lines | the client, driven by the hub |

## What each client can take (verified 2026-11-12 on each client's own docs)

| Client | Manifest it reads | Connector | Skills | Hooks | Views (MCP Apps) | Live notices |
|---|---|---|---|---|---|---|
| Claude Code | `.claude-plugin/plugin.json`, marketplace `.claude-plugin/marketplace.json` | `mcpServers` inline: `${user_config.hub_url}/mcp`, seat header `claude` | yes | yes | not rendered by Claude Code | monitors (experimental), channels |
| claude.ai, Desktop, Cowork | the same plugin, synced | yes | yes | no | yes | no |
| Codex | `.codex-plugin/plugin.json` (`"skills": "./skills/"`), marketplace `.agents/plugins/marketplace.json`; no connector shipped: a plugin cannot ask for a value or have its server's URL changed, so the person adds their hub with `codex mcp add` (F1) | the person's own hub, added by `codex mcp add`; no seat header (not documented) | yes | yes, after the person trusts them; plugins with hooks are kept out of the public directory | not documented | not documented |
| Grok Build | reads Claude Code marketplaces and plugins (its docs; paths not documented) | from `.mcp.json` | yes | yes (`GROK_PLUGIN_ROOT`) | not documented | not documented |

Doc sources: code.claude.com/docs/en/plugins-reference, /plugin-marketplaces, /mcp;
developers.openai.com/codex/plugins/build; docs.x.ai/build/features/skills-plugins-marketplaces,
/mcp-servers; modelcontextprotocol ext-apps spec 2026-01-26.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| G1 | Two plugins in one marketplace: `devagotchi` (connector, skills `agenticff` and `machines`) for every client, and `devagotchi-agenticff` (the four board hooks) for Claude Code. `board hook --as auto` names the agent after the client whose plugin runs it; `--if-board` keeps the hooks silent in projects without a board | none | `plugin_tests` (hooks equal the handler's, skills name only real tools, connector URL, Codex version), `one_binary` hook test, `claude plugin validate`, installs into throwaway Claude Code and Codex homes | done (this PR) |
| G2 | Guided install on the hub: each client's connect page (the `ai_client` workflow step) shows that client's plugin commands with this hub's address filled in, and `devagotchi setup` offers the plugin where the client supports one | G1 | workflow tests; browser test | not started |
| G3 | Views the API opens (MCP Apps, `io.modelcontextprotocol/ui`): the hub negotiates the extension, serves `ui://devagotchi/board`, `ui://devagotchi/ticket` and `ui://devagotchi/approval` as `text/html;profile=mcp-app`, and `board_prime`, `board_get` and `approval_request` name them in `_meta.ui.resourceUri`. The view calls the same tools back, so a click in claude.ai, Desktop, ChatGPT or VS Code is a board write every other client sees. Text answers stay complete for clients that render nothing | G1 | MCP tests on `resources/list`, `resources/read`, `_meta`; one host checked by hand | not started |
| G4 | Live in Claude Code: a plugin monitor (`devagotchi board watch --as auto`, a new verb on `board_wait` and the inbox) prints one line per note, approval answer or ticket change for this seat, so a phone approval or another agent's note reaches the running session without polling. Then a channel through `devagotchi mcp --hub`, so the hub can push into the session | G1 | CLI tests; real session receipt | not started |
| G5 | Seats for Codex and Grok: the hub names the seat after the OAuth client (Codex, Grok) when no `X-Devagotchi-Seat` comes, behind an account setting in the UI, so hooks and connector agree; then the hooks plugin for Codex (`.codex-plugin` with `hooks/hooks.json`) and Grok | G1 | hub tests on seat resolution; Codex install receipt | not started |
| G6 | Updates and listings: Claude Code follows each commit to `main` (no `version` in its manifest); Codex follows the release version (held equal by a test), so each release reaches it. Submit `devagotchi` to Anthropic's directory and OpenAI's (no hooks there) | G1, roadmap D3 (first tag) | listing receipts (operator accounts) | not started |
| G7 | Real sessions on the operator's machine: Claude Code (`/mcp` sign-in, `board_prime`, hooks at start, beat and Stop), Codex (`codex mcp login devagotchi`, a board call), Grok Build (install from this marketplace) | G1 | operator receipts in this plan | not started |
| G8 | **Private beta, before any public listing** (operator, 2026-11-15: "test before publicly offering it on the marketplace"): a `beta` channel of both marketplaces that installs the plugins against a hub the operator names (app.devagotchi.com today), in the operator's own Claude Code, Codex, claude.ai and Grok; a page on the hub listing what the beta covers and how to report | G2, G7, free-edition D1 and D2 | the operator installs from `beta` in each client and runs the gate below by hand; each run recorded here | not started |
| G9 | **The marketplace gate**: every row of the gate below passes, in a script where it can be (`tests/marketplace_gate.py` against a real hub, a real machine on Linux and Windows) and by the operator where it cannot; the public listing is the operator's act after it | G8, free-edition D3 to D5, connections-gateway X3 to X5 | the script green in CI on both OSes; the operator's run recorded | not started |
| G10 | **What this hub can do, machine-readable** (agent-hub `3ca781f` `bridge/agentguide`: the `connection_contract` tool, the `devagotchi://agent-guide` resource and the `devagotchi_connectivity` prompt; absorbed 2026-11-18): `whoami` (`mcp/tools/machines.rs:17-60`, which already returns access, plan, brokers, boards, orgs, `waiting_since` and `access_note`) gains `capabilities`: multi-tenant on or off, the sign-in ways configured, machines online, the connections the seat may use, and the features this build lacks, so an AI never infers a capability from an installed CLI or a guide. The operating rules (discover first; ask for the smallest access with a reason; a pending or timed-out approval is not approval; stop on revoke; never another person's token; provider credentials stay in their client) go where guidance already ships, the MCP server instructions from the site (`mcp/handler.rs:111-128`; the hub's MCP enables tools only), and in the `machines` skill and `/llms.txt`. No hostname in any of them: Go's hardcoded central origin is not carried over | G1 | `mcp/tests/schema.rs`: `whoami` has `capabilities`; a hub with tenancy off says so; `mcp/tests/plugins.rs`: the skill names only real tools | not started |

### The plugins on the person's own machine (operator, 2026-11-18)

The operator's decision of 2026-11-18, recorded as given: plugins for **VS Code, Codex, Claude
Code, the terminal/CLI, Claude Desktop and ChatGPT Desktop**. The UI lives on the user's
machine as optimised visual components that raise prompts and cues from local signals (for
example, a test run triggers at least a factoid capturing lessons learned working with AI).
Deterministic machine-code experiences come first, so AI tokens are spent only where they pay.
On connect, the plugin shows the user's own instance: self-hosted on their domain, a VM with a
provided subdomain, or Shippin's free or paid tiers. G11 to G15 carry it; G1 to G10 stay as
they are (Grok remains in G1, G5 and G7 until the operator says otherwise; it is not in the
2026-11-18 list).

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| G11 | **One plugin per client in the 2026-11-18 list**: VS Code (an extension), Codex, Claude Code, the terminal/CLI (`devagotchi` itself), Claude Desktop and ChatGPT Desktop. Each client's manifest, connector, skills, hooks and views are checked on that client's own docs before its work starts and added to the table above; what a client cannot take is written there, not worked around | G1 | the table above has a row per client, each with its doc source and date; an install receipt per client in a throwaway home | not started |
| G12 | **The local UI: optimised visual components on the user's machine**, not pages served by the hub: drawn by the plugin from local state and the hub's API (path row 5.6), small enough to stay open beside the work; the same components in each client that can show them, a terminal rendering for the CLI. Where their dynamic state is kept is an open decision (LiftOffDB, [editions](../product/editions.md)); until it is made they keep none of their own and read the hub | G11 | a component test per view; start-up and memory measured on Linux and Windows; the operator's review | not started |
| G13 | **Cues from local signals**: the plugin watches signals on the machine (a test run, a build, a commit, a hook firing) and raises a prompt or cue from them; a test run raises at least a factoid that captures a lesson learned working with AI. Nothing is read or kept before the person opts in ([DG-CAPTURE-1](../../process/capture.md)), and a factoid stays on the machine unless the person sends it to their hub | G12 | a recorded test run raises its factoid; with capture off, nothing is raised or kept | not started |
| G14 | **Deterministic first**: every cue is machine code (rules over the signal, no model call) unless its rule names an AI step, and each AI step says why it pays; the dev build's tool-call record (path 5.8) counts, per cue, whether a model was called and its tokens | G13, path 5.8 | a test per cue proves no model call where the rule names none; the per-cue count on the page | not started |
| G15 | **On connect, the user's own instance**: the plugin asks where the person's hub is and shows it: self-hosted on their own domain, a VM with a subdomain provided for them, or Shippin's free or paid tiers. The person enters or picks it; no hostname is a default in the plugin, its manifests or its examples | G11, free-edition V1; cloud C9 for the provided subdomain and the Shippin tiers | install tests: a fresh plugin names no hub until the person gives one; each of the three kinds reaches its hub | in progress: F1 below, `increment-305/plugin-onboarding` |


### First connect: hosted or self-hosted (operator, 2026-11-29)

The operator's order: first Desktop Commander and a solo founder, through this plugin in Claude
and Codex. On install the plugin guides the AI to ask: self-hosted or hosted?

Decided by the operator on 2026-11-29:
- **Self-hosted** means the person gives their hub's URL, and a port only if it is not the
  default (443, the hub behind its edge).
- **The AI's session** from a sign-in link lasts 1, 8 or 24 hours, chosen by the person; 8 is
  the default.
- **Sign-in:** Devagotchi's own (email link, passkeys), and Google through shippin.ai, until
  Nomen's alpha is ready.

| Milestone | Task | Maps to | Acceptance evidence | State |
|---|---|---|---|---|
| F1 | The question at install. Claude Code asks for the hub address (required, no default); Codex brings the skills and no connector, since a Codex plugin can neither ask for a value nor have its server's URL changed (OpenAI's plugin and MCP docs, 2026-11-29); the **connect** skill asks hosted or self-hosted, checks `<hub>/.well-known/oauth-protected-resource/mcp`, connects the client (`/plugin configure`, or `codex mcp add` and `codex mcp login`), signs in and confirms with `whoami` | G15, G2 | `plugins` tests (no manifest names a hub; the steps shown; every tool named is served), `claude plugin validate` | in progress |
| F2 | Self-hosted setup UI: the hub's connect page shows each client's exact lines with this hub's address filled in; later the same view in the chat (MCP Apps, on ColdLight) | G2, G3 | workflow and browser tests | in progress: `increment-308/ui-served-connect`, the first page on the typed-API golden pattern ([api.md](../../patterns/api.md)): the hub serves the UI's build (U1), `/connect` is Svelte on ColdLight through the generated client, the Rust page is gone |
| F3 | Hosted in one click: the unsecured free account (exists), the email the AI fills in, confirmed by the person signing in with Google through shippin.ai or an email link | free-edition D1, D1a, D1b; [checkable permissions and the guest merge](../../archive/hub-identity/connect-scopes-and-guest-merge.md) (operator, 2026-11-29) | sign-in tests with a test identity provider | not started |
| F4 | The AI's time-boxed session: the AI pastes a link, the person signs in and picks 1, 8 or 24 hours, and the session the AI rides ends then, with no refresh past it | new; the hub's device flow | OAuth tests on the bound; e2e | not started |
| F5 | Desktop Commander on the person's machine: `machine_add` without sudo, approved on the phone; the missing tools | free-edition D2, D3; [parity](../machine-engine/desktop-commander-gaps.md) | e2e on Linux and Windows | not started |
| F6 | Growing the account: TOTP beside passkeys; machine identities beyond the link key | free-edition D7 | identity tests | not started |
| F7 | The whole journey as one test: install, choose, sign in through a test identity provider, the bounded session, a machine connected, Desktop Commander tools run; then the operator's run on their own server and phone | G9 | `tests/first_connect.py` green in CI; the operator's receipt here | built on `increment-333/fonts-embedded-one-install` (solo-release B6, local commit, not pushed): `tests/first_connect.py` with `first_connect_install.py` and `first_connect_tools.py`, the e2e job's last step on every leg with a Postgres (ubuntu-24.04 and -arm, windows-2025 and -2022, macos-15 on Homebrew's Postgres; not windows-11-arm). It runs the README's one line against this build staged as a release on 127.0.0.1 into a throwaway home; a self-hosted hub claimed by its owner (email and password, the hub's own sign-in); the client's discovery, registration and PKCE as the connect skill does them, signing in and coming straight back for the default 8 hours, then choosing 1 hour on the approval page, the stored end moved into the past with psql and the next call refused (401) and the refresh told to sign in again, then 24 hours; `machine_add`'s code-free line run in that home, approved on `/device`, the machine online; the agent bound and access approved by the person; files, a search session, `run`, an interactive operation at `awaiting_input`, a process listed and killed, `write_pdf` then `read_file` (the page as text), the Excel and Word write, edit and read; `get_usage_stats` and `/api/v1/ops/tokens` counting those calls in bytes and estimated tokens. Each step prints PASS or FAIL with the answer; the first failure exits 1. The browser is the hub's pages over HTTP, not a rendered one (`first_connect_browser.py` covers Chrome on Linux). Locally only its staging ran (this Windows machine has no Postgres, and the install would change its Run key); every step is proven only by the CI run after B6. The operator's run on their own server and phone remains |

### The marketplace gate (G9)

Nothing is listed publicly until each row holds, on a hub installed from a tagged release:

| # | What must hold | How it is shown |
|---|---|---|
| 1 | Desktop Commander parity: every tool in the teardown (`docs/desktop-commander-teardown.md` §1.3) answers on a real machine, with the machine's grants deciding | free-edition D3's per-tool tests |
| 2 | First connect as smooth as Desktop Commander's: sign in (Continue with Shippin), one line on the machine, no sudo, the AI says it is online | free-edition D1, D2 e2e |
| 3 | AgenticFF works from each client: `board_prime`, claim, heartbeat, note, complete, handoff; a note reaches the other client's agent | `tests/marketplace_gate.py`, two clients on one board |
| 4 | Phone: an approval buzzes the phone and the tap decides it; a finished ticket shows on the phone | the gate script with a test push subscription; the operator on a real phone (mobile P2g) |
| 5 | Secrets never reach a transcript: a connection is called through the hub, Vaultix references resolve, a Lovable app calls through with its own key | connections-gateway X2 to X5 tests |
| 6 | Updates: a new release reaches each client through its own plugin update | G6 |


## Risks and approved decisions

- **One `.mcp.json`, three clients.** Codex 0.167.1 reads the Claude-format `.mcp.json` and
  ignores a portable `mcp.json`; it also refuses the plugin when a portable root `plugin.json`
  is present (checked, see receipts). So the shared `.mcp.json` points at the hosted hub with no
  seat, and Claude Code's manifest replaces that server by name with the person's hub and the
  `claude` seat (a later declaration of the same name wins, per Claude's docs).
- **Seats.** Codex and Grok connect as the account until G5: right for the connector, but their
  hooks would name a seat the connector does not use, so the hooks plugin is listed for Claude
  Code only (Codex's marketplace omits it; Grok is unverified).
- **Hooks need the binary.** Only the `devagotchi-agenticff` plugin runs local commands, and it
  says so. Without `devagotchi` on PATH its hooks fail as non-blocking errors; the connector
  plugin needs nothing local, so claude.ai and Cowork install it.
- **`--as auto` reads the plugin loaders' documented variables** (`GROK_PLUGIN_ROOT`, Codex's
  `PLUGIN_ROOT`, `CLAUDE_PLUGIN_ROOT`, checked in that order); `DEVAGOTCHI_ACTOR` still wins.
  Grok's and Codex's variables are from their docs, not yet seen in a real session (G7).
- **Updates.** Claude Code pins a plugin to its `version`; with none, each commit is a version,
  which is what an alpha wants. Codex shows the manifest's version, so it moves with releases.

## Verification receipts

2026-11-13, Windows 11, branch `increment-136/plugins`:
- `claude plugin validate` (Claude Code 2.1.322) on `plugins/devagotchi`,
  `plugins/devagotchi-agenticff` and the repository's marketplace: passed; directory checks found
  nothing to report; the only warning is the deliberate missing `version`.
- Throwaway `CLAUDE_CONFIG_DIR`: `claude plugin marketplace add <checkout>`, both plugins
  installed and enabled at the commit's version; `claude mcp get plugin:devagotchi:devagotchi`
  shows `https://app.devagotchi.com/mcp`, header `X-Devagotchi-Seat: claude`, "Needs
  authentication" from the live hub.
- Throwaway `CODEX_HOME` (codex-cli 0.167.1): marketplace added from
  `.agents/plugins/marketplace.json`, `codex plugin add devagotchi@devagotchi` installed and
  enabled at 0.1.0, `codex mcp list` shows `devagotchi https://app.devagotchi.com/mcp`, "Not
  logged in".
- `cargo test -p devagotchi-hub --lib plugin_tests` 5 passed; `cargo test -p devagotchi --test
  one_binary` (plugin hooks, native hooks, help) 3 passed; `agenticff::` 91 passed.
- Not run: a signed-in Claude Code or Codex session, Grok Build (not installed here) (G7).

2026-12-11, Windows 11, branch `increment-383/grok-muse-connect` (operator, 2026-12-11: plugins
truly working, offered in the marketplaces of Muse, Grok, Claude and Codex):
- `claude plugin validate` (Claude Code 2.1.346) on both plugins and the marketplace: passed,
  nothing to report but the deliberate missing `version`.
- `grok plugin validate` (grok 1.0.100) on both plugins: valid. In a throwaway home:
  `grok plugin marketplace add devagotchi/devagotchi` added both plugins from GitHub;
  `grok plugin install devagotchi@devagotchi --trust` installed it with its skills, but Grok
  set up no MCP server from the manifest (`grok mcp list`: none): its `${user_config.hub_url}`
  connector is Claude's. So Grok, like Codex, adds the hub itself: `grok mcp add devagotchi
  --url https://app.devagotchi.com/mcp`, then `grok mcp doctor devagotchi` reached the hosted
  hub and got its sign-in (`401`, `WWW-Authenticate` with the resource metadata). The connect
  skill and the README say so; `plugins.rs` holds the skill to the Grok line.
- The hosted hub answers a client's discovery: `/.well-known/oauth-protected-resource/mcp` and
  `/.well-known/oauth-authorization-server` (issuer, `/oauth/register`, `/oauth/authorize`,
  `/oauth/token`), and `/mcp` unsigned is `401` naming the scopes.
- Meta Muse (launched 2026-09-08) takes a remote MCP server as a custom connector with OAuth,
  per third-party guides; no Muse session here. Listing in its directory is an application at
  muse.ai/platform, the operator's.
- Not run: signing in from any client (the operator's, in a browser), a Muse session.

## Delivery

Implementation: G1 done. Validation: above. Push: not_verified. PR: not_created.
Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
