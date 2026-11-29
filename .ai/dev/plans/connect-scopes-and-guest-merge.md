# Connecting an AI: checkable permissions, and moving a guest account into yours

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-11-06: "one hub clear scopes layman friendly UI that has
  tooltips and popups to offer guidance", "get this properly forwarding the identity", "the
  jesse preset is not an acceptable preset … get it properly like a real commercial cloud
  service would". Decided 2026-11-29 (two questions in chat): **coarse checkable scopes**;
  **a guest account merges into the real one, specified now, built in program step 9**.
- PR: not_created
- Branch / baseline: `increment-304/connect-scopes-and-guest-merge`, from main `198e453`
- Objective: the spec for both decisions, placed in the program's order, so the engine work
  lands in step 9 (auth) and the screens in step 10 (Svelte on ColdLight).
- Non-goals: any code in this PR. New server-rendered pages (forbidden by
  [ui.md](../../patterns/ui.md)). Fine-grained per-tool or per-machine scopes (limits per
  machine stay grants and approvals, as today).
- Related: [program](program.md) steps 9 and 10; [path](path.md) rows 1.7, 1.9, 1.10, 2.6;
  [ui.md](../../patterns/ui.md) U8, U9, U10; `engine/hub/src/identity/`.

## What the four items are, on main `198e453`

| Item | State | Where it goes |
|---|---|---|
| 1. Clear scopes, layman UI, tooltips and popups | The hub advertises one scope (`mcp` + `offline_access`, `identity/web/oauth.rs` `SCOPES`); the Connect page reads "every tool on the machines you reach"; tooltips and popovers exist only on the landing page | Scopes: §A (step 9). Tooltip and popover: a ColdLight primitive, the glossary in content files (U8), used by the identity screens (step 10) |
| 2. Forwarding the identity | New connections are right: sign in first, back to the AI, token bound to that account (spec-first-connect, PR A2). Wrong: an AI connected as a guest stays a guest, and signing in from it is refused (`identity/accounts/identities.rs`: "that sign-in already reaches another account here") | §B (step 9; screen in step 10) |
| 3. Research and implement | Research: this page. Implementation: steps 9 and 10 | — |
| 4. The "jesse preset" | Dev tokens are loopback and tests only; hosted hubs use `operators` and a tenant per person. What is left is personal defaults and examples (`--person jesse`, `D:\localdev`, constants) | [path](path.md) row 2.6, unchanged |

Live evidence (2026-11-25): this operator's Claude connector is guest account
`acct_6yyr27umwjeo3sk2n2gdjs3m5y` ("New account", `human: false`) and holds machine
`proof-container`. It lapses 14 days after its last use (`tenancy.unsecured.idle_days`),
and its machine with it.

## A. Checkable permissions (decided: coarse scopes)

Who it is for: a person connecting Claude, ChatGPT or Cursor. They see five plain switches,
all on, and can turn any off. Agentic Factory Flow is one of them because its board is how
several AIs work together instead of against each other, and how one asks another for a
second opinion; an AI without it works alone.

| Scope | Switch reads | Tools |
|---|---|---|
| `machines.run` | Run programs on your machines | `run`, `operation_*`, `list_processes`, `kill_process`, `read_url` |
| `machines.files` | Read and change files on your machines | `read_file`, `read_multiple_files`, `read_image`, `list_directory`, `get_file_info`, `search_files`, `write_file`, `edit_file`, `create_directory`, `move_file`, `delete_file` |
| `machines.manage` | Add, update and request access to machines | `machine_add`, `machine_update`, `machine_inspect`, `request_access`, `wait_for_access`, `my_grants`, `capabilities_list`, `connections`, `connection_call` |
| `agenticff` | Work on your Agentic Factory Flow boards with other AIs | `board_*`, `lexicon_*`, `dictionary_get` |
| `approvals` | Ask you to approve risky steps | `approval_request`, `approval_wait` |

Always granted, no switch: `whoami`, `machines`, `machines_list`, `workflow_*`, `offers`,
`offers_accept`, and `offline_access`. They let an AI say who it is, what it can reach and
what it is missing.

Rules:
1. The map tool → scope is data in the identity domain (`model.rs`), one row per tool; a
   test fails when a tool exists without a row.
2. `scopes_supported` lists the five plus `offline_access`. A client that asks for `mcp`
   (every client today) gets all five; a client that names scopes gets those.
3. The person's switches narrow what the client asked for, never widen it. The token's
   `scope` claim holds the result; refresh keeps it.
4. `tools/list` returns only the tools the token's scopes allow, and the hub sends
   `notifications/tools/list_changed` when they change.
5. Calling a tool outside the scopes is refused, never silent (U9):
   `{code: "scope_missing", message: "This app was not allowed to <switch words>.", next: <account URL that turns it on>}`.
6. `whoami` adds `scopes` and `scopes_missing`.
7. The person changes an app's switches later, from the account's connected apps; the
   change applies to that app's live tokens at once and is on the chain.
8. Every word on the switches, their tooltips and the "what it can never do" popup (never
   your password, never another person's machines, never past an approval) comes from
   content files (U8).

Engine (step 9): the map, the `scope` claim, the filter and refusal in `interfaces/mcp`
dispatch, `whoami`, and the consent JSON in `identity/http.rs`:
`GET /api/v1/identity/consent?<the authorize query>` → `{app, origin, account, scopes:[{id, label, tip, on}], never:[…], lasts_days}`;
`POST` with the switches. Screen (step 10): `identity/connect` reads that JSON; the
current Rust Connect page is deleted when it ships.

## B. Moving a guest account into yours (decided: merge, built in step 9)

The person: an AI connected before they signed in, so the AI, its machines and its board
sit in a guest account. They sign in with their own account, from the guest's browser or
from the guest's `secure_url`.

1. Signing in with a sign-in already linked to account **B**, from a browser signed in to
   guest account **A**, is no longer refused. The engine answers
   `{code: "move_guest", message, next}` with what would move: A's machines, connected AI
   apps (their refresh families), boards, offers state.
2. One confirm moves it all into B, in one transaction: rows re-keyed to B's account and
   tenant, A marked `merged_into = B` and its sign-in sessions ended. The AI keeps working:
   its refresh family now issues tokens for B, with the same scopes.
3. Both tenants' chains record it (`account.merged`, with counts); the person sees the
   receipt (U11).
4. A name clash (a machine or board with the same name in B) is the U10 conflict popup:
   keep B's, keep A's under a new name, or both. Nothing is written before the person picks.
5. Refused, with `next`: A is not a guest; B is disabled; A belongs to another person's
   organisation. Only guests merge.
6. `docs/identity.md` already specifies this merge for `auth.mode devagotchi`
   (`identity.rs` `merged_into`); this is the same rule for the hosted hub's accounts.

Engine (step 9): `identity/service.rs` `move_guest(a, b, choices)`, the refusal in
`identity/accounts/identities.rs`, `identity/http.rs` preview and confirm. Screen (step 10):
the U10 pattern.

Until step 9 lands: the operator's guest lives while it is used. Using the connector at least
once every 14 days keeps `proof-container` enrolled.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| M1 | This spec and the path rows | none | operator decisions 2026-11-29; this PR | in review |
| M2 | §A engine: tool → scope map, `scope` claim, filtered `tools/list`, `scope_missing`, `whoami`, consent JSON | program step 9 | identity tests: a token without `machines.files` sees no file tools and gets `scope_missing` with `next`; a tool with no map row fails a test | pending |
| M3 | §B engine: `move_guest` preview, confirm, conflicts, refusals, chain events | program step 9 | identity tests: a guest with a machine, a client and a board moves into a real account; the AI's next refresh is B's; a clash writes nothing until chosen | pending |
| M4 | Screens: ColdLight Tooltip and Popover primitives, the glossary, `identity/connect`, connected apps, the move popup | program step 10, M2, M3 | stories for every state (U7); the Rust Connect page deleted | pending |
| M5 | Proof on Texas and the phone | M4 | the operator connects Claude with Files off, sees the refusal and turns it on; his guest connector moves into his account and `proof-container` stays online | pending |

## Risks and approved decisions

- Approved 2026-11-29: coarse checkable scopes; guest merge specified now, built in step 9.
- Behaviour change: tokens carry scopes, so an AI can lose tools. Rule 5 and `whoami` make
  every loss visible. Existing tokens (scope `mcp`) keep all five.
- Privacy: the merge moves one person's data between two of their own accounts, never across
  people (rule B5).

## Verification receipts

None: this PR is a plan. No code, test or device was run for it.

## Delivery

Implementation: pending (M2 to M5). Validation: not applicable to a plan page. Push: pending.
PR: not_created. Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
