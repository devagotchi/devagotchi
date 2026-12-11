---
name: connect
description: Connect this AI client to the person's Devagotchi hub, hosted or self-hosted, and sign in. Use right after the Devagotchi plugin is installed, whenever its tools are missing or ask to sign in, or when the person asks to set up, connect, change or check their Devagotchi hub.
---

# Connect to Devagotchi

Devagotchi is the person's own hub for their machines and their AgenticFF board. This plugin
names no hub until the person chooses one. Your job is to get this client connected and signed
in, in as few steps as possible, without guessing anything.

## 1. Already connected?

If the Devagotchi tools are available, call `whoami`. If it answers, say who they are signed in
as and on which hub, and stop here unless they asked to change hubs.

## 2. Ask one question

> Do you want Devagotchi **hosted** (we run your hub; a free account, sign in with Google or
> email) or **self-hosted** (your own hub, on your own server or domain)?

- **Hosted:** the hub is `https://app.devagotchi.com`.
- **Self-hosted:** ask for their hub's address. Then:
  - add `https://` when they give no scheme;
  - keep a port only when they give one (a hub behind its edge answers on 443, so most
    addresses need none);
  - drop a trailing `/mcp` or `/`.

  Never make up or suggest a hostname; use exactly the one they give.

## 3. Check the hub answers

Fetch `<hub>/.well-known/oauth-protected-resource/mcp` if you can (a shell or a web fetch). A
JSON answer naming `<hub>/mcp` means it is a Devagotchi hub. Anything else: tell them what came
back (no answer, a certificate error, a page that is not a hub) and ask them to check the
address. Do not go on with an address that does not answer.

## 4. Connect this client

Use the steps for the client you are running in. Show the person the exact text to enter, with
their hub filled in.

- **Claude Code:** the person runs `/plugin configure devagotchi@devagotchi` and sets
  **Hub address** to the hub (without `/mcp`). Then `/mcp`, choose `devagotchi`, and sign in.
  You cannot change the plugin's settings yourself; ask them to.
- **Codex:** with the person's OK, run `codex mcp add devagotchi --url <hub>/mcp`, then
  `codex mcp login devagotchi`, which opens their browser to sign in. If the Devagotchi tools do
  not appear afterwards, ask them to restart Codex (the app's Restart, or a new CLI session).
- **Grok Build:** with the person's OK, run `grok mcp add devagotchi --url <hub>/mcp`, then
  `grok mcp login devagotchi`, which opens their browser to sign in. Grok installs this plugin's
  skills but not its connector (it cannot ask for the hub), so the hub is added this way.
  `grok mcp doctor devagotchi` says whether it is reachable and signed in.
- **Meta Muse:** the person opens Settings, Connectors, **Add custom connector**, and pastes
  `<hub>/mcp`; Muse asks them to sign in. You cannot open Muse's settings yourself; ask them to.
- **Another client:** add a remote MCP server at `<hub>/mcp` in that client's connector
  settings, and sign in when it asks.

## 5. Sign in

Signing in opens the hub in their browser. The first sign-in on the hosted hub creates their
free account; on a new self-hosted hub, the first person to sign in claims it as its owner. Wait
for them to finish, then call `whoami`, and say who they are signed in as and on which hub. Only
call it connected when `whoami` answers.

## 6. Next

Offer to connect the computer they are on, so you can run commands and work with its files: call
`machine_add` and give them the one line for their system (the **machines** skill has the rest).

## Rules

- Ask the person; never assume hosted or self-hosted.
- Never ask for, type or store a password, a token or a code for them. Sign-in happens in their
  browser.
- If a step fails, say what failed and what to do next, in plain words.
