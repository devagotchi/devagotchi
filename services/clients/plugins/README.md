# Devagotchi plugins

Two plugins, one marketplace (this repository):

| Plugin | What it gives the client | Needs on this computer |
|---|---|---|
| `devagotchi` | The Devagotchi connector (your hub's MCP endpoint, signed in with OAuth) and three skills: **connect** (hosted or self-hosted, then sign in), **agenticff** (take, keep, note, finish or hand off board tickets) and **machines** (run commands and work with files on your machines, ask for approval first) | nothing |
| `devagotchi-deploy` | Sets up a hub on your own server with your AI, step by step from the runbook, while you watch every step live (in the chat where it draws views, else on a page on this computer) and act on it: `devagotchi mcp --deploy` and the **deploy** skill | the `devagotchi` command on PATH |
| `devagotchi-agenticff` | Hooks: the board's state at session start, leases kept alive while you work, a Stop held while you still hold a ticket. Silent in projects without a board | the `devagotchi` command on PATH |

Your boards, notes and approvals live on your hub, so every client you install them in works
the same board.

**Hosted or self-hosted.** The plugin names no hub until you choose one. Hosted starts from
`https://devagotchi.com`: a free account, signed in with Google or email. Self-hosted is any
address of your own hub (its site, its app, its AI address, your own domain, or
`https://<ip>:<port>`); add a port only if it is not the default (443). Ask your AI to "connect
Devagotchi" and its **connect** skill walks you through it, and tells you whether you reached the
hosted service or a self-hosted hub.

**One address is enough.** Every client connects to your hub's MCP address, and the hub states it
at `/.well-known/devagotchi.json` (`mcp`) on every one of its addresses: `mcp.<your domain>/mcp`
when it has hosts of its own (`https://mcp.devagotchi.com/mcp` for hosted), else its own address's `/mcp`.
The connect skill reads it from whichever address you gave and sets your client to it; never put
`/mcp` after another address yourself, since that one may only redirect, which clients refuse
for sign-in. Your hub's **Connect** page (`/connect`) shows each client below with that address
already filled in, from the client catalog (`services/clients/connectors/catalog/`).

| Client | What to install | Section |
|---|---|---|
| Claude Code | the plugins (connector and skills; hooks) | [Claude Code](#claude-code) |
| Codex | the `devagotchi` plugin (skills), then the connector | [Codex](#codex) |
| Grok Build | the plugins from this marketplace (skills, hooks), then the connector | [Grok Build](#grok-build) |
| ChatGPT | a custom MCP server, no plugin | [ChatGPT](#chatgpt) |
| Claude Desktop, claude.ai | a custom connector, no plugin | [Claude Desktop and claude.ai](#claude-desktop-and-claudeai) |
| Meta Muse | a custom connector, no plugin | [Meta Muse](#meta-muse) |

## Setting up a server (`devagotchi-deploy`)

Install it when you set up a hub on a server of your own: `/plugin install devagotchi-deploy@devagotchi` in Claude Code, `codex mcp add devagotchi-deploy -- devagotchi mcp --deploy` with Codex, or a local MCP server running `devagotchi mcp --deploy` in any other client. Ask your AI to set up Devagotchi on your server: it pastes a link to the run's live page on this computer (a client that draws MCP Apps views shows it in the chat too), you approve the whole plan there before anything runs, and every step shows what it runs, what it printed and your own steps with their links. The commands are the runbook's (`deploy/setup.json`), run by your Devagotchi broker over SSH to the server you name; the files it copies are this program's own, checked there by SHA-256; no secret passes through the AI. The plan and its tests: `.ai/deployment/plans/ai-operated-deployment.md` (A10).

## Claude Code

```
/plugin marketplace add devagotchi/devagotchi
/plugin install devagotchi@devagotchi
/plugin install devagotchi-agenticff@devagotchi
```

Installing asks for the **Hub address**: any address of your hub, with `https://`
(`https://devagotchi.com` for hosted). Then ask Claude to "connect Devagotchi": the connect skill
reads your hub's MCP address and sets it (`claude plugin configure devagotchi@devagotchi
--values-stdin`, or you set it in `/plugin configure devagotchi@devagotchi`), you restart Claude
Code, and you sign in with `/mcp` (or `claude mcp login plugin:devagotchi:devagotchi` in a
terminal, `--no-browser` over SSH). Updates: turn on auto-update for the `devagotchi` marketplace
in `/plugin`, or run `claude plugin update`.
The same plugin installs in claude.ai, Claude Desktop and Cowork (Customize, Plugins); the
hooks plugin is Claude Code's only.

If you already added Devagotchi as a connector by hand, remove that one so the tools are not
listed twice.

## Codex

```
codex plugin marketplace add devagotchi/devagotchi
codex plugin add devagotchi@devagotchi
codex mcp add devagotchi --url <your hub's MCP address>
```

A Codex plugin cannot ask for your hub, so it brings the skills and you add the hub yourself
(`https://mcp.devagotchi.com/mcp` for hosted, or the `mcp` your hub's
`/.well-known/devagotchi.json` names); `codex mcp add` signs you in at once. So your hub knows the
plugin connected, add `http_headers = { "X-Devagotchi-Plugin" = "0.1.0" }` under
`[mcp_servers.devagotchi]` in Codex's `config.toml`. Or ask Codex to "connect Devagotchi" and it
does these with your OK. Sign in again with `codex mcp login devagotchi`. Updates:
`codex plugin marketplace upgrade`. Codex works the board as your account for now (no seat of its
own yet), so the hooks plugin is not offered there.

## Grok Build

```
grok plugin marketplace add devagotchi/devagotchi
grok plugin install devagotchi@devagotchi --trust
grok mcp add devagotchi --url <your hub's MCP address>
grok mcp login devagotchi
```

Grok Build reads this repository's Claude Code marketplace and installs the skills, but not the
connector: it cannot ask for your hub, so you add it (`https://mcp.devagotchi.com/mcp` for hosted),
or ask Grok to "connect Devagotchi". `grok mcp doctor devagotchi` checks it. Checked with grok
1.0.100 on 2026-12-11 in a throwaway home: the marketplace added from GitHub, the plugin
installed, and the hosted hub answered with its sign-in (`grok mcp doctor`); signing in is the
person's, in their browser.

## ChatGPT

ChatGPT takes your hub as a custom MCP server; there is no plugin of ours to install. Add a
custom MCP server, choose a public endpoint, paste your hub's MCP address
(`https://mcp.devagotchi.com/mcp` for hosted), keep OAuth as its authentication, and sign in when
ChatGPT asks. Your hub's **Connect** page lists ChatGPT's own steps with the address filled in.
Read from OpenAI's documentation (`openai/chatgpt.json`); not yet checked in a real ChatGPT
session.

## Claude Desktop and claude.ai

Both take your hub as a custom connector: Customize, Connectors, **+ Add**, **Add custom
connector**; enter a name and your hub's MCP address, then sign in. Read from Anthropic's
documentation (`anthropic/claude-desktop.json`, `anthropic/claude-web.json`).

## Meta Muse

Muse takes a remote MCP server as a custom connector: Settings, Connectors, **Add custom
connector**, paste your hub's MCP address, and sign in. It has no plugin of its own here; the hub's
OAuth is what Muse uses. Not yet checked in a real Muse session (Muse is US and Canada only).

## For maintainers

`apps/hub/src/clients/mcp/tests/plugins.rs` holds these files to the code: the hooks equal
`agenticff::cli::plugin_hooks()`, every tool a skill names is served by the hub, no manifest
names a hub until the person gives one (Claude asks at install; Codex ships no connector), and
Codex's version is the release's. `tests/plugins_connect.py` installs the `devagotchi` plugin from
this checkout's marketplaces into throwaway Claude Code and Codex homes and connects each, through
its own OAuth, from every address form of a commercial and a self-hosted hub, calling `whoami`,
`machines`, `board_bind` and `board_prime` (CI's e2e job, on Linux). Check a change with
`claude plugin validate services/clients/plugins/devagotchi` and that test. The plan and receipts:
`.ai/clients/plans/plugins.md`.
