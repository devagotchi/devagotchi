---
status: active
category: identity
type: plan
updated: 2026-12-25
---

# Connecting an AI: checkable permissions, and moving a guest account into yours

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-11-06: "one hub clear scopes layman friendly UI that has
  tooltips and popups to offer guidance", "get this properly forwarding the identity", "the
  jesse preset is not an acceptable preset … get it properly like a real commercial cloud
  service would". Decided 2026-11-29 (two questions in chat): **coarse checkable scopes**;
  **a guest account merges into the real one, specified now, built with the hosted account** (program step 7a, [plugins](../../clients/plans/plugins.md) F3).
- PR: not_created
- Branch / baseline: `increment-304/connect-scopes-and-guest-merge`, from main `198e453`,
  rebased onto `c2d0dc3` (the program's 2026-11-29 order)
- Objective: the spec for both decisions, placed in the program's order (step 7a: Desktop
  Commander for a solo founder), so the engine work lands with the plugins plan's F3 (the
  hosted account) and F2 (connecting), and the screens on the typed-API pattern
  ([api.md](../../engine/patterns/api.md)), Svelte on ColdLight.
- Non-goals: any code in this PR. New server-rendered pages (forbidden by
  [ui.md](../../ui/patterns/ui.md)). Fine-grained per-tool or per-machine scopes (limits per
  machine stay grants and approvals, as today).
- Related: [program](../../product/plans/program.md) step 7a; [plugins](../../clients/plans/plugins.md) F2 and F3; [path](../../product/plans/path.md) rows 1.7, 1.9, 1.10, 2.6;
  [ui.md](../../ui/patterns/ui.md) U8, U9, U10; `engine/hub/src/identity/`.

## What the four items are, on main `198e453`

| Item | State | Where it goes |
|---|---|---|
| 1. Clear scopes, layman UI, tooltips and popups | The hub advertises one scope (`mcp` + `offline_access`, `identity/web/oauth.rs` `SCOPES`); the Connect page reads "every tool on the machines you reach"; tooltips and popovers exist only on the landing page | Scopes: §A (engine, with F3). Tooltip and popover: a ColdLight primitive, the glossary in content files (U8), used by the identity screens (with F3) |
| 2. Forwarding the identity | New connections are right: sign in first, back to the AI, token bound to that account (spec-first-connect, PR A2). Wrong: an AI connected as a guest stays a guest, and signing in from it is refused (`identity/accounts/identities.rs`: "that sign-in already reaches another account here") | §B (engine and screen, with F3) |
| 3. Research and implement | Research: this page. Implementation: program step 7a, plugins F2 and F3 | — |
| 4. The "jesse preset" | Dev tokens are loopback and tests only; hosted hubs use `operators` and a tenant per person. What is left is personal defaults and examples (`--person jesse`, `D:\localdev`, constants) | [path](../../product/plans/path.md) row 2.6, unchanged |

Live evidence (2026-11-25): the operator's own Claude connector is a guest account ("New
account", `human: false`) and holds one of their machines. It lapses 14 days after its last
use (`tenancy.unsecured.idle_days`), and its machine with it.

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

Engine (with F3): the map, the `scope` claim, the filter and refusal in `interfaces/mcp`
dispatch, `whoami`, and the consent JSON in `identity/http.rs`:
`GET /api/v1/identity/consent?<the authorize query>` → `{app, origin, account, scopes:[{id, label, tip, on}], never:[…], lasts_days}`;
`POST` with the switches, declared as endpoints in `identity/http.rs` (api.md). Screen (with
F3): `identity/connect` reads that JSON through the generated client; the
current Rust Connect page is deleted when it ships.

## B. Moving a guest account into yours (decided: merge, built with F3)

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
6. `.ai/identity/research/2026-11-01-identity-model.md` already specifies this merge for `auth.mode devagotchi`
   (`identity.rs` `merged_into`); this is the same rule for the hosted hub's accounts.

Engine (with F3): `identity/service.rs` `move_guest(a, b, choices)`, the refusal in
`identity/accounts/identities.rs`, `identity/http.rs` preview and confirm. Screen (with F3):
the U10 pattern (`ConflictResolver`).

Until F3 lands: the operator's guest lives while it is used. Using the connector at least
once every 14 days keeps its machine enrolled.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| M1 | This spec and the path rows | none | operator decisions 2026-11-29; this PR | in review |
| M2 | §A engine: tool → scope map, `scope` claim, filtered `tools/list`, `scope_missing`, `whoami`, consent JSON | plugins F3 | identity tests: a token without `machines.files` sees no file tools and gets `scope_missing` with `next`; a tool with no map row fails a test | implemented on `increment-309/connect-scopes` (notes below); CI not yet run |
| M3 | §B engine: `move_guest` preview, confirm, conflicts, refusals, chain events | plugins F3 | identity tests: a guest with a machine, a client and a board moves into a real account; the AI's next refresh is B's; a clash writes nothing until chosen | implemented on `increment-310/guest-merge` (notes below); its Postgres tests run in CI |
| M4 | Screens: ColdLight Tooltip and Popover primitives, the glossary, `identity/connect`, connected apps, the move popup | plugins F3, M2, M3 | stories for every state (U7); the Rust Connect page deleted | implemented: Tooltip, Popover and the move screen on `increment-311/move-guest-screen`; the approval screen (Rust page deleted) and connected apps on `increment-334/friendly-screens` (notes below); their Postgres tests and the browser run only in CI |
| M5 | Proof on the operator's own server and phone | M4 | the operator connects Claude with Files off, sees the refusal and turns it on; their guest connector moves into their own account and its machine stays online | pending |

### M2 notes (what the engine does, and what it left for later)

- The map is `identity/model.rs` `TOOLS`, one row per served tool, held by
  `identity/tests/scopes.rs`. Tools the table above does not name: `delete_file` is
  `machines.files`; `get_config` and `set_config_value` are `machines.manage` (a machine's
  broker settings); `get_recent_tool_calls` and `get_usage_stats` are always granted (the
  app's own calls, read back; they change nothing).
- The claim is the `scope` column the token family already had: no migration. A token
  holding `mcp` holds all five. The token endpoint now answers each scope by name
  (`machines.run … approvals offline_access`), not `mcp offline_access`.
- An unknown scope is refused (`invalid_scope`) at `/oauth/authorize`, the consent JSON and
  `/oauth/device`; a request with no tool scope, or `mcp`, asks for all five.
- The switches are on the existing approval page (`identity/web/consent.rs`); its form is
  the POST that applies them until M4's screen posts its own. The device page has none yet:
  a terminal gets what it asks for.
- The board REST face (`agenticff/http/access.rs`, board operations and their stream) refuses
  a token without `agenticff` the same way. Other REST routes are not held to scopes yet.
- Left for M4: rule 7 (changing an app's switches later, from the account's connected
  apps), with `notifications/tools/list_changed` when they change; `next` points at
  `/account#apps`, which that screen makes real (now `/apps`: M4 notes, second part). Rule 8: the words are data in
  `identity/model.rs` (`WORDS`, `NEVER`), ready to move to content files.

### M3 notes (what the engine does, and what it left for later)

- Where: the decisions and the SQL are `identity/accounts/merge/` (`service.rs` decides,
  `store.rs` reads and moves, `boards/` copies boards); `identity/service.rs` `move_guest`,
  `move_guest_preview` and `move_guest_offer` are the entry points; the endpoints are
  `identity_move_guest_preview` (`GET /api/v1/identity/move-guest`) and
  `identity_move_guest_confirm` (`POST`) in `identity/http.rs`. Migration 0046 adds
  `auth_accounts.merged_into`.
- Rule 1: `link_identity` on a live guest whose sign-in already reaches another account
  answers `move_guest` (it was `identity_taken`); a non-guest is still refused. The sign-in
  callback answers with the preview's words, a link to `/account/move-guest` (M4's screen)
  and a sealed `dg_move` cookie (15 minutes) naming the guest and the account. The preview
  and the confirm need the guest's session and that cookie, and the confirm the hub's own
  page (`Origin`). A plain sign-in (not "link") from a guest's browser is unchanged: it
  signs in to the other account and leaves the guest as it was.
- Rule 2: one transaction reads what the guest holds again, decides, and moves: every
  `oauth_tokens` row of the guest's is re-keyed to the account and its tenant (same family,
  client, scope, expiry and `family_ends_at`), its unexchanged codes and its sessions end,
  its machines' `owner` and unused join codes name the account, and the guest is
  `merged_into` the account and disabled. A board's history is append-only, so a board is
  copied, rows and chain intact, into the account's tenant and the guest's is retired (its
  undelivered outbox marked handed over). A moving board's published workflows go with it
  in the guest's owner namespace; a binding to a workflow that stays is refused. The offers
  yes moves only when the account's tenant has none. The confirm opens a new session for
  the account (K4) and clears the cookie.
- Machines keep their stored name (`t<guest tag>-laptop`): the machine uses it on the link.
  The account reaches a moved machine by the name the guest gave it (`own_machine` falls
  back to an owned machine whose name, untagged, is that name); lists show the stored name.
- Rule 3: `account.merged` on both chains, with counts; the receipt carries both records
  and the audit has one line (`identity_move_guest_confirm`).
- Rule 4: a clash is a machine or board name both use. Choices: `keep_yours` (the guest's
  does not move: a machine is revoked, a board stays with the closed guest), `rename`
  (boards only, the new name given) and `keep_both` (the guest's comes in as `both_as`: a
  board's `<name>-2`, a machine's stored name). Every clash needs an answer; there is no
  default, and a refusal writes nothing.
- Rule 5: `same_account`, `not_a_guest` (secured, disabled or lapsed), `account_disabled`,
  `guest_in_organisation` (another account in its tenant, an organisation tenant, or a
  member of an organisation outside the account's tenant).
- Left with the closed guest: its tenant's own chain, settings, catalogs, machine access
  records, API keys and registered agents (an AI's agent binding does not follow it).
- Left for M4: the move screen at `/account/move-guest` (the link the sign-in gives answers
  404 until then), with a way to decline and simply sign in; B's machine and board limits
  are not re-checked when things move in.

### M4 notes, first part (`increment-311/move-guest-screen`)

- ColdLight gains **Tooltip** and **Popover** (primitives, in Button's shape) and two tokens:
  `layer.overlay` (their z-index) and `size.popover` (their widest).
- The glossary is not a content file: the engine serves the switches' words and the "never"
  lines in the consent JSON (`identity_consent_get`: `scopes[].label`, `scopes[].tip`,
  `never`), from `identity/model.rs` `WORDS` and `NEVER`. The connect screen reads them there.
- `/account/move-guest` is `ui/src/routes/account/move-guest/`: loading, refused with the
  engine's `{code, message, next}` (a `next` that is a page is a button), the preview with its
  counts and lists, each clash answered with one of the choices the engine offers (none chosen
  for the person; the move waits until every clash is answered), the confirm's refusal, and the
  receipt with both chain records.
- The hub serves the UI build's pages under `/account/` as private, as under `/app/`: noindex
  and no discovery head (`web/ui_build/http.rs` `private`).
- The confirm's same-origin `fetch` carries the page's `Origin` and `Sec-Fetch-Site:
  same-origin`, which `from_own_page` takes; the HTTP tests now send exactly that.
- Not done: declining the move and signing in to the account without it. The engine has no
  way to: the move cookie opens nothing but the move, so the screen offers only "Not now" (the
  account page, still as the guest). Still to come in M4: the consent screen, the connected
  apps (rule 7), and deleting the Rust Connect page.

### M4 notes, second part (`increment-334/friendly-screens`)

- **The approval screen** is `ui/src/routes/oauth/authorize/`, served by the hub's own
  `GET /oauth/authorize` once the request checks out (`web/oauth.rs` `authorize`): a request
  that does not check out, someone who must sign in first and someone just signed in for it
  are still answered there, and everyone else gets the UI build's page, private, with its CSP
  `form-action 'self' <the app's origin>` (`web/ui_build/http.rs` `page_leading_to`). A hub
  without the UI build answers 503 with what to do, never a grant without a screen.
- The screen reads `identity_consent_get` for the same request and posts, as a browser form
  (so the hub's redirect to the app is followed where the person is), exactly the form the
  answer describes: `form.hidden` (the checked request and the `switches` field), one checkbox
  per scope asked (`scopes[].field`, each with its ColdLight Tooltip), the session length
  (`session_hours.field`, 1, 8 or 24, 8 chosen) and `decision` approve or deny. What the app can
  never do is a Popover. `POST /oauth/authorize` is unchanged: origin checked, a form without
  the switches or a length refused, never granted by default.
- The consent wire types moved to `identity/consent/`, which builds the answer (`answer`);
  the Rust HTML (`consent::switches`, `ai_session::choices`) is deleted. The tests that read the
  page read the consent JSON now, and the UI fixture build carries `oauth/authorize.html`.
- **Connected apps** (rule 7) are `identity/apps/`: `identity_apps_list`,
  `identity_app_scopes_set` and `identity_app_end`, over token families
  (`identity/apps/store.rs`). A change sets the claim on every token of the family at once
  (the app's next call is held to it), or deletes the family; it needs this hub's origin, writes
  a line on the account's chain (`client.switches`, `client.disconnected`) and the audit, and
  answers what it recorded. The person may turn a switch back on (`Scopes::switched`): the
  asked set is not stored, and every client asks for `mcp` today. The screen is `/apps`
  (`ui/src/routes/(app)/apps/`), and `scope_missing`'s `next` points there (`APPS_PATH`).
- **The UI is embedded in the binary** (decided 2026-12-02, as the font pack, DOC1c): every
  install path must serve the approval screen. `rust-embed` (=8.14.0, MIT, the canonical
  crate for it, the operator's choice of 2026-12-02 over the first hand-written
  `include_bytes!` table) embeds the folder `engine/hub/build.rs` names: the build
  `DEVAGOTCHI_UI_EMBED` names, checked to be one, else an empty folder, so a plain
  `cargo build` compiles and embeds nothing. A release build carries the files; a debug build
  reads the folder from disk at start (`rust-embed`'s default), so a fresh `npm run build`
  shows on a restart without rebuilding. The release (`release.yml`), the hub image (the Dockerfile,
  whose `/usr/share/devagotchi/ui` copy and `ui_build::BUILT_IN` are gone) and CI's e2e build
  `ui/` first and embed it; e2e no longer sets `DEVAGOTCHI_HUB_UI`. The hub serves, in order:
  `DEVAGOTCHI_HUB_UI` or `ui` in its config (a development override), the embedded build, else
  none, and `/oauth/authorize` answers 503 saying the build has no UI and how to fix it
  (`ui_build::load`). The embedded build is 262,568 bytes in 49 files today, the bytes it adds
  to the binary; a release build was not run here. Tests: `web::ui_build` (a table held to what a
  directory is, and the embedded build holding the approval screen and `/connect`, run here with
  `DEVAGOTCHI_UI_EMBED` set) and `runtime/devagotchi/tests/embedded_ui.rs` (the binary alone, no
  UI directory, serves both: Postgres and an embedded UI, so it runs in CI's e2e step with
  `DEVAGOTCHI_TEST_REQUIRE_UI=1` and says SKIPPED here).
- Not done: `notifications/tools/list_changed` when an app's switches change (rule 4): the
  change holds from the next call, and a client sees the new list when it lists again. The
  device page still has no switches. Nothing here ran against Postgres or in a browser on this
  machine: `identity/tests/apps.rs` and the adapted consent tests run in CI's hub-postgres job.

## Risks and approved decisions

- Approved 2026-11-29: coarse checkable scopes; guest merge specified now, built with F3.
- Open (found in M3's review): the move does not re-check the receiving account's plan
  limits (machines, connected apps), so moving guests in can take an account past them. To
  close: the preview reports it and the confirm refuses with `plan_limit` and a `next`.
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
