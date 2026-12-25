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
- `sign_up` (cloud only): `open` (an account at once), `early_access` (the service's staff let
  people in) or `closed` (only with an invite code from the service's staff);
- `claim`: present only while nobody has claimed the hub, cloud or self-hosted: its claim page.
  `claim_ai` beside it says what you do with the claim link.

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
- **cloud, `closed`:** only someone with an invite code makes an account; ask them for the link
  or code the service's staff sent them. Their sign-up page takes it.
- **with `claim`:** nobody has claimed the hub yet. If you installed it, or can run commands on
  its server, get the claim link (`devagotchi hub claim-link` on the server; the installer's last
  line is `claim_url=<link>`) and **paste it to the person now, as it is**. Say plainly: it is
  theirs, it works once, it expires in one hour, and it is not a secret to keep from them. Do not
  open it yourself. On it they choose the password of the hub's built-in account (username
  `admin`), then make their own account: username, email, first and last name, password and their
  age. If it expired or they got stuck, run `devagotchi hub claim-link --new` on the server and
  paste the new link. If you cannot reach the server, tell them whoever installed it has the link.
- **self-hosted, claimed:** the owner, or someone the owner added, signs in.

Wait for them to finish, then call `whoami`, and say who they are signed in as, on which hub, and
which edition it is (step 3's words). Only call it connected when `whoami` answers.

## 6. Next

Offer to connect the computer they are on, so you can run commands and work with its files: call
`machine_add` and give them the one line for their system (the **machines** skill has the rest).

## Asked to set up a server?

If the person asks you to install a hub on a server (theirs, or a new VM), do not improvise: follow
the repository's `deploy/SETUP.md`, whose plan is data in `deploy/setup.json`
(https://github.com/devagotchi/devagotchi/blob/main/deploy/SETUP.md when you do not have the
repository). It says what to ask, what you run and where, the check before the install, and for
each step only they can do, the link they open and the hub page where they type its secret.
Paste the claim link the moment the install prints it (step 5 above), then the rest of its
checklist in order.

## Rules

- Ask the person; never assume hosted or self-hosted.
- Never ask for, type or store a password, a token or a code for them. Sign-in happens in their
  browser. The address a browser ends on after signing in carries a code: it goes only into the
  client's own sign-in prompt, never into this conversation.
- If a step fails, say what failed and what to do next, in plain words.
