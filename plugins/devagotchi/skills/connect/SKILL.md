---
name: connect
description: Connect this AI client to the person's Devagotchi hub, hosted or self-hosted, and sign in. Use right after the Devagotchi plugin is installed, whenever its tools are missing or ask to sign in, or when the person asks to set up, connect, change or check their Devagotchi hub.
---

# Connect to Devagotchi

Devagotchi is the person's own hub for their machines and their AgenticFF board. This plugin
names no hub until the person chooses one. Your job is to get this client connected and signed
in, in as few steps as possible, without guessing anything.

One address is enough: whichever address of their hub the person gives (its site, its app, its
AI address, their own domain, or `https://<ip>:<port>`), the hub itself says where AI clients
connect (step 3). Never assume it is `<the address>/mcp`.

## 1. Already connected?

If the Devagotchi tools are available, call `whoami`. If it answers, say who they are signed in
as and on which hub, and stop here unless they asked to change hubs.

## 2. Ask one question

> Do you want Devagotchi **hosted** (we run your hub; a free account, sign in with Google or
> email) or **self-hosted** (your own hub, on your own server or domain)?

- **Hosted:** start from `https://devagotchi.com`; step 3 finds its AI address.
- **Self-hosted:** ask for any address of their hub. Then:
  - add `https://` when they give no scheme;
  - keep a port only when they give one (a hub behind its edge answers on 443, so most
    addresses need none);
  - drop a trailing `/mcp` or `/`.

  Never make up or suggest a hostname; use exactly the one they give.

## 3. Check the hub answers, and which hub it is

Fetch `<address>/.well-known/devagotchi.json` if you can (a shell or a web fetch). The answer says:
- `edition`, which you tell the person in plain words:
  - `cloud`: "You reached the hosted Devagotchi service: anyone can sign in or make a free
    account there.";
  - `self-hosted`: "You reached a self-hosted hub: one owner's hub, for the owner and the people
    they add.";
- `mcp`: its MCP address, the one every client connects to. Call it `<mcp>` below, and the same
  without its `/mcp` `<mcp-base>`. It may be on another host than the address they gave
  (`https://mcp.devagotchi.com/mcp` for the hosted service): use it as it is. A client given
  another address follows a redirect into a sign-in that names a different host, and refuses it;
- `sign_in`: where to sign in;
- `sign_up` (cloud only): `open` (an account at once) or `early_access` (the service's staff let
  people in);
- `claim`: present only while nobody owns a self-hosted hub yet.

No such answer: fetch `<address>/.well-known/oauth-protected-resource/mcp` instead. A JSON answer
naming a `resource` means it is a Devagotchi hub on an older build, and `<mcp>` is that resource.
Anything else: tell them what came back (no answer, a certificate error, a page that is not a hub)
and ask them to check the address. Do not go on with an address that does not answer.

## 4. Connect this client

Use the steps for the client you are running in. Show the person the exact text to enter, with
their `<mcp>` filled in.

- **Claude Code:** the plugin's **Hub address** must be `<mcp-base>`.
  `claude plugin configure devagotchi@devagotchi --json` shows the one it has. To change it, with
  the person's OK, pipe `{"hub_url": "<mcp-base>"}` into
  `claude plugin configure devagotchi@devagotchi --values-stdin` in a shell; or ask them to run
  `/plugin configure devagotchi@devagotchi` and set **Hub address** to `<mcp-base>`. The change
  applies when Claude Code starts again: ask them to restart it, then run `/mcp`, choose
  `plugin:devagotchi:devagotchi`, and sign in. Signing in from a terminal works too:
  `claude mcp login plugin:devagotchi:devagotchi` (add `--no-browser` over SSH, then paste the
  address the browser ended on).
- **Codex:** with the person's OK, run `codex mcp add devagotchi --url <mcp>`, which finds the hub
  asks for a sign-in and opens their browser. Then, so the hub knows this plugin connected, add
  `http_headers = { "X-Devagotchi-Plugin" = "0.1.0" }` under `[mcp_servers.devagotchi]` in Codex's
  `config.toml` (in `CODEX_HOME`, else `~/.codex`). To sign in again: `codex mcp login devagotchi`
  (add `--no-browser` over SSH, then paste the address the browser ended on). If the Devagotchi
  tools do not appear afterwards, ask them to restart Codex (the app's Restart, or a new CLI
  session).
- **Grok Build:** with the person's OK, run `grok mcp add devagotchi --url <mcp>`, then
  `grok mcp login devagotchi`, which opens their browser to sign in. Grok installs this plugin's
  skills but not its connector (it cannot ask for the hub), so the hub is added this way.
  `grok mcp doctor devagotchi` says whether it is reachable and signed in.
- **Meta Muse:** the person opens Settings, Connectors, **Add custom connector**, and pastes
  `<mcp>`; Muse asks them to sign in. You cannot open Muse's settings yourself; ask them to.
- **Another client:** add a remote MCP server at `<mcp>` in that client's connector
  settings, and sign in when it asks.

## 5. Sign in

Signing in opens the hub in their browser. What they see depends on the hub (step 3):
- **cloud, `open`:** their first sign-in creates their free account.
- **cloud, `early_access`:** it puts them on the list, and the service's staff let them in.
- **self-hosted with `claim`:** nobody owns it yet. Its owner claims it with the link their
  install printed (it is also in the hub's log). The code in that link only proves they
  installed it. Never ask them for the code, and never guess it. They then choose a password and
  their username.
- **self-hosted, claimed:** the owner, or someone the owner added, signs in.

Wait for them to finish, then call `whoami`, and say who they are signed in as, on which hub, and
which edition it is (step 3's words). Only call it connected when `whoami` answers.

## 6. Next

Offer to connect the computer they are on, so you can run commands and work with its files: call
`machine_add` and give them the one line for their system (the **machines** skill has the rest).

## Rules

- Ask the person; never assume hosted or self-hosted.
- Never ask for, type or store a password, a token or a code for them. Sign-in happens in their
  browser. The address a browser ends on after signing in carries a code: it goes only into the
  client's own sign-in prompt, never into this conversation.
- If a step fails, say what failed and what to do next, in plain words.
