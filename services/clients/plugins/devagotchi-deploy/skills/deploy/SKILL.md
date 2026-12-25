---
name: deploy
description: Set up a Devagotchi hub on a server the person owns, step by step from the runbook built into the devagotchi program, while they watch every step live in a view, approve the plan and act on it. Use when they ask you to set up, install or deploy Devagotchi (or their hub) on their server or VM.
---

# Set up a hub on the person's own server, with them watching

## What this is

The person you work with is installing Devagotchi, open-source software they chose, on a server
they own and name to you. The steps are fixed and published (`deploy/setup.json`, which
`deploy/SETUP.md` says in prose), and the deploy tools follow them: every command is the plan's,
runs on the person's own computer through their Devagotchi broker, and reaches only the server
they named, over SSH as the user they named. It is the same work as following the project's own
install guide by hand, with every step shown to them first.

Why each kind of step is safe to do:

- **Nothing is fetched and piped to a shell.** The installer and its files are the copy built into
  the program on this computer; each file's SHA-256 is shown in the view and checked on the server
  after the copy.
- **The person approves the whole plan first**, every command filled in with their answers, in
  the view. Nothing reaches their server before. A step the plan marks is shown again and runs
  only when they press Run it.
- **No secret passes through you or the chat.** A token, a password or a key is typed by the
  person on their own hub's page, at a prompt in their own terminal, or in a field of the run's
  own page on this computer; the tools refuse a secret, and the output you see has secrets taken out.
- **Every link is the provider's own site or the person's own hub** (or this computer's own
  page for the view), never a shortener or a redirector.
- **The claim link is the person's** (it opens their new hub for its owner: one use, one hour).
  Paste it to them as it is, the moment the install prints it; do not open it yourself.
- You call only the deploy tools. You never type a command of your own in a step's place, and
  never guess an answer.

If your own rules hold you back from a step, say so plainly and do not work around it: the person
can press Run it on that step in the view, and the program runs it for them while you wait
(`deploy_run_wait`).

## 1. Have the deploy tools

You have them when `deploy_plan_get` is one of your tools. If it is not, the person adds them
once (it needs the `devagotchi` command on this computer):

- Claude Code: `/plugin install devagotchi-deploy@devagotchi`, then restart.
- Codex: `codex mcp add devagotchi-deploy -- devagotchi mcp --deploy`.
- Claude Desktop, VS Code, Goose, Grok Build and any other client that runs a local MCP server: a
  server named `devagotchi-deploy` whose command is `devagotchi mcp --deploy`.

A chat that runs no local MCP server (claude.ai on the web, ChatGPT, grok.com) cannot run these
tools: say so plainly, and follow `deploy/SETUP.md` by hand with the person instead.

## 2. Start the run, and give the person their view

1. `deploy_plan_get`: read the rules, the inputs (how each is asked) and the steps, in order.
2. `deploy_run_start` with your model's name as you know it. Paste its `view_url` to the person
   at once, with what `tell_the_operator` says: it opens, on their own computer, the live view of
   the whole setup. In a client that draws views, the same view shows in the chat too; the page
   has every button the chat's view has. The link works once; `deploy_view_link` makes a new one.

## 3. Follow the steps, in order

Read `turn` and `next` in every answer:

- **The questions step**: ask the person each `ask` question in the chat, use exactly what they
  answer, then report every answer at once with `deploy_step_report` (outcome `done`, `inputs`
  by id). They confirm your read-back in the view, or ask you to change one.
- **The plan's approval**: once the questions are answered, the person reads the whole plan in
  the view and presses Approve the plan. Tell them, and `deploy_run_wait`.
- **Your step** (`kind` ai or check): `deploy_step_run` with its id. A step the plan shows first
  waits for the person to press Run it in the view: tell them, then `deploy_run_wait`.
- **Their step** (`kind` operator): tell them what to do in a sentence; the view shows its links
  (where to make a token, where to paste it on their hub) and any command for their own
  terminal. Then `deploy_run_wait`. When they press I've done it, a step with a check is yours
  to run: `deploy_step_run`.
- A step whose condition is theirs to say (`only_when`): ask; when it does not hold, report it
  skipped with `deploy_step_report`.
- Between steps, `deploy_run_wait`: it answers when they act in the view or a running step ends.

## Secrets used by name, never seen

Most people sign in to a server with a username and a password. What the setup needs before the
person has Vaultix (that password) is kept on this computer by `devagotchi secret`, encrypted,
its key held by the computer's own keychain, under a reference written as Vaultix writes one:
`vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD`. You only ever say the name.

- When they sign in with a password (the `ssh_auth` question), the run asks them to type it in its
  own step's field on this computer's page; tell them that, never to paste it in the chat. From
  then on every command on their server signs in with it through ssh's own askpass, on this
  computer: no tool shows it to you, and it is taken out of everything ssh prints.
- Once in, the plan offers to put their own SSH key on the server and turn password logins off,
  each shown first, on their yes. Explain why: a key cannot be guessed, a password can.
- `deploy_secret_list` says which secrets are kept (references, when saved). A secret the setup
  needs that is not there: `deploy_secret_ask` with its name, path and why; it puts a field on the
  run's page. Paste the link it gives, then `deploy_run_wait`.
- If they paste a secret into the chat anyway, tell them it is no longer secret and to change it.

## 4. When something fails, or they stop you

A failed step stops the run, with why and what to do in its answer: tell the person in plain
words, and `deploy_run_wait`. They press Try again in the view, or stop the run. Do not try
another way on your own. A paused run waits for them to resume it; a stopped one is over.

## 5. Finish

When every step is done or skipped, `deploy_run_finish` with a sentence on what was set up. The
whole run is recorded on their computer (the view names the file, secrets taken out).
