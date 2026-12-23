---
status: active
category: identity
type: plan
updated: 2026-12-13
---

# Claude works on the first try: an AI identity at connect

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-11: "we are focusing on proving claude works first"; "make
  sure it is using the latest plugin"; and, asked how long Claude's connection should last: "a
  guided friendly workflow that allows the user to not have to understand technical but when we
  offer 30-60-custom days we suggest an AI identity for claude created, we offer a
  template/pre-tailored baseline configuration for claude, meta, grok, codex/chatGPT and
  custom/openAI we want to then have it so the plugin automatically receives the pushed
  certificate for the AI. The plugin will not only bridge and have local UI, but also features
  like evolving from https to being tailscale like so they can have their own intranet and have
  UI that makes it easy to integrate cloudflare tunnel, tailscale, or devagotchi".
- What the proof found (2026-12-11, Claude Code through the claude.ai connector to
  app.devagotchi.com, account on the free plan, machine `laptop` online):
  - Signing in works; `whoami` and `machines` answer.
  - The connection had been refused before it: an AI connection ends after at most 24 hours
    (`AI_SESSION_HOURS` 1, 8, 24; operator decision 2026-11-29), so Claude signs in again daily.
  - `run`, `machines_list`, `capabilities_list` all refuse: "machine access needs a person or
    credential-bound registered agent". Before Claude can touch a machine the person must create
    an agent (`/app/agents/new`: kind, roles, version), bind Claude's OAuth client to it, allow
    unsandboxed execution where the machine has no sandbox (`/api/v1/sandbox-policies`: no page
    at all) and approve Claude's request (`/app/access`). Only CI's scripts
    (`tests/compose_join_access.py`) get through it.
  - The Devagotchi plugin was not installed in the operator's Claude Code; it now is (user scope,
    `hub_url` https://app.devagotchi.com, `plugin:devagotchi:devagotchi`, needs sign-in).
- PR: increment 385 merges this plan (absorbed 2026-12-13); A1 to A4 in later increments, then A6, A7
- Since written (reconciled 2026-12-13):
  - #384: the person's own approved AI app acts as them on the machines their own account added,
    with no agent, grant or sandbox policy to set up.
  - #401: Claude, through app.devagotchi.com, used every Desktop Commander tool's counterpart on
    the operator's own machine ([docs/parity/desktop-commander.md](../../../docs/parity/desktop-commander.md)).
  - So A5's outcome holds, by that route. A2 to A4 remain for what #384 leaves to grants: shared
    machines, other people's machines, and a standing baseline an identity carries.
- Objective: a person connects Claude (or Muse, Grok, Codex/ChatGPT, a custom OpenAI client) and
  in the same approval gives it an identity and a baseline of what it may do, for 1, 8 or 24
  hours or 30, 60 or a chosen number of days; Claude then works on their machines with nothing
  else to set up. Every word on that screen is plain; nothing asks the person to know what an
  agent, a scope, a sandbox level or a client ID is.
- Non-goals here: the pushed certificate (A6) and the private network (A7), next; the Rust
  agents and access pages (they stay for operators until the app's own replace them).

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| A1 | Session lengths: 1, 8, 24 hours as now, and, when the connection gets an AI identity, 30 days, 60 days or a number of days the person picks (up to 365); the connection then ends at that time, the Apps page ends it sooner | none | consent and token tests on the end; `AiSession` refuses other lengths | not started |
| A2 | The AI identity: approving a connection creates (or reuses) the account's registered agent for that client (`claude`, `muse`, `grok`, `codex`, `chatgpt`, or a name for a custom client) and binds the OAuth client to it, in the approval's own transaction; the Apps page gives an existing connection one | A1 | identity tests: after approve, `whoami` names `@agent:<account>:claude` and `run` no longer refuses `not_granted` | not started |
| A3 | Templates: a baseline per client (Claude, Meta Muse, Grok, Codex/ChatGPT, custom/OpenAI): what it may do (run commands, read and write files in its workspace; reach the network or the whole disk only when chosen), shown in plain words on the approval screen, each line one the person can turn off | A2 | the templates as data with tests that each names only catalog capabilities; the screen's stories and tests | not started |
| A4 | The baseline applied: standing grants on each of the person's machines, machines added later included, until the session ends; where a machine has no sandbox, one plain sentence and a checkbox on the same screen take the place of the API-only sandbox policy | A3 | e2e: the journey connects Claude through the guided screen alone and `run` answers, with no scripted agent forms (`compose_join_access.register` retired from it) | not started |
| A5 | The operator's proof: Claude Code with the plugin, signed in to app.devagotchi.com, runs a command and writes a file on their machine with nothing but sign-in and the one approval | #384 | `hostname` and a file round trip on the operator's laptop (2026-12-11), then the whole parity run (#401) | done, by #384's route |
| A6 | The pushed certificate: the plugin receives a client certificate bound to the AI identity, renewed by the hub, so the connection is the identity's own and not only a bearer token | A2 | a design note first (what the client presents, where it is kept, how it is revoked) | later |
| A7 | The private network: from HTTPS to a tailnet-like intranet; a page that sets up Cloudflare Tunnel, Tailscale, or Devagotchi itself as the host | A6 | a design note first | later |

## Validation

Focused identity and consent tests; the UI's check, lint, test and build for the screen; CI's e2e
journey for A4; the operator's run for A5.

## Risks

- Standing grants for 30 or more days widen what a leaked token reaches: the identity's grants
  end with the session, the Apps page ends both at once, and every call stays audited.
- The 2026-11-29 decision (1, 8 or 24 hours) is revised by the operator's 2026-12-11 answer for
  connections with an identity only.

## Delivery

Implementation: A5 done by #384's route; A1 to A4, A6, A7 not started. **DELIVERY INCOMPLETE**
