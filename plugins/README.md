# Devagotchi plugins

Two plugins, one marketplace (this repository):

| Plugin | What it gives the client | Needs on this computer |
|---|---|---|
| `devagotchi` | The Devagotchi connector (your hub's MCP endpoint, signed in with OAuth) and three skills: **connect** (hosted or self-hosted, then sign in), **agenticff** (take, keep, note, finish or hand off board tickets) and **machines** (run commands and work with files on your machines, ask for approval first) | nothing |
| `devagotchi-agenticff` | Hooks: the board's state at session start, leases kept alive while you work, a Stop held while you still hold a ticket. Silent in projects without a board | the `devagotchi` command on PATH |

Your boards, notes and approvals live on your hub, so every client you install them in works
the same board.

**Hosted or self-hosted.** The plugin names no hub until you choose one. Hosted is
`https://app.devagotchi.com`: a free account, signed in with Google or email. Self-hosted is
your own hub's address; add a port only if it is not the default (443). Ask your AI to
"connect Devagotchi" and its **connect** skill walks you through it.

## Claude Code

```
/plugin marketplace add devagotchi/devagotchi
/plugin install devagotchi@devagotchi
/plugin install devagotchi-agenticff@devagotchi
```

Installing asks for the **Hub address** (without `/mcp`): `https://app.devagotchi.com` for
hosted, or your own hub. Then `/mcp` and sign in to Devagotchi. Change it later with
`/plugin configure devagotchi@devagotchi`. Updates: turn on
auto-update for the `devagotchi` marketplace in `/plugin`, or run `claude plugin update`.
The same plugin installs in claude.ai, Claude Desktop and Cowork (Customize, Plugins); the
hooks plugin is Claude Code's only.

If you already added Devagotchi as a connector by hand, remove that one so the tools are not
listed twice.

## Codex

```
codex plugin marketplace add devagotchi/devagotchi
codex plugin add devagotchi@devagotchi
codex mcp add devagotchi --url <your hub>/mcp
codex mcp login devagotchi
```

A Codex plugin cannot ask for your hub, so it brings the skills and you add the hub yourself
(`https://app.devagotchi.com` for hosted), or ask Codex to "connect Devagotchi" and it runs
these with your OK. Updates: `codex plugin marketplace upgrade`. Codex works the board as your
account for now (no seat of its own yet), so the hooks plugin is not offered there.

## Grok Build

Grok Build reads Claude Code marketplaces: `grok plugin marketplace add devagotchi/devagotchi`,
then install `devagotchi`. Not yet checked in a real Grok session.

## For maintainers

`engine/hub/src/mcp/tests/plugins.rs` holds these files to the code: the hooks equal
`agenticff::cli::plugin_hooks()`, every tool a skill names is served by the hub, no manifest
names a hub until the person gives one (Claude asks at install; Codex ships no connector), and
Codex's version is the release's. Check a change with
`claude plugin validate plugins/devagotchi` and an install into a throwaway `CODEX_HOME`. The
plan and receipts: `.ai/dev/plans/plugins.md`.
