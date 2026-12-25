---
status: active
category: engine
type: plan
updated: 2026-12-15
---

# One account, one list of its sessions, one stream of what happened

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Decision: [ADR 0008](../decisions/0008-one-account-one-session-list-one-event-stream.md),
  proposed 2026-12-14.
- Issue / request: operator, 2026-12-14. Customers' data and their own hubs live on the main
  Postgres instance. Each customer installs their own phone app, which bridges their phone and
  the instance they signed up on. The plugin and the phone report to the same endpoint and
  session, and say it plainly: "Machine XXXX has responded". Sessions are properly managed, so
  the service can keep growing. Clear dashboards throughout.
- Objective: one stream of events per account, worded once, read by the dashboard, the phone app,
  the AI plugin and email from their own cursors; one list of every session that acts for the
  account; the phone app installed from the customer's own address. A machine that answers shows
  up at the same moment, in the same words, everywhere.
- Non-goals: a message broker beside Postgres; per-customer databases or processes (a paid tier's,
  ADR 0003); changing how machines execute (the broker's) or how people sign in (ADR 0006).

## Today

Read 2026-12-14 at main `67f98813`.

- **Browser sessions.**
  - `devagotchi.auth_sessions` (`hash, account, passkey, created_at, last_seen, expires_at`), tenant-scoped. 30 days idle, 90 days at most, 50 per account.
  - No device label.
  - No list of a person's sessions anywhere: `end_sessions` exists but is unused, and `/app/me` ends only the current one.
- **AI apps.**
  - Each connection is an OAuth token family (`identity/apps/store.rs` `Connection`), listed and ended on the Apps page.
  - Open MCP sessions are held in memory by account (`mcp/service.rs` `Sessions`).
  - The only thing the hub can tell an AI app is `notifications/tools/list_changed`.
  - Ending a connection does not close its open MCP session.
- **The phone.**
  - The phone app (`web/app/`, `/app`), with one manifest per hub (`site/pwa.rs`) and a service worker that handles push.
  - It signs in with the browser's own cookie: there is no phone session of its own.
  - `push_subscriptions` is hub-wide: no tenant, no row-level security, no link to a session.
- **What happened.**
  - No per-account stream.
  - The audit (`audit_entries`) is hub-wide and the owner's.
  - Each tenant has a hash chain of its own changes (`tenancy_events`).
  - Signals go to the operator's sinks; each board has its own events (`board_events`, `board_wait`).
  - A machine connecting is audited, and pushed only when it has just joined.
  - Offline is pushed after 10 minutes.
  - **An operation finishing is recorded nowhere.**
  - The only stream a browser can read is a board's (`/api/v1/stream`).
- **A customer's own address.**
  - `tenancy_hosts` maps a host to its tenant, and the middleware lets it through.
  - Sign-in stays on the hub's own address, and the session cookies are `__Host-`, so a browser on a customer's address has no session.
  - That is ADR 0006's to change (I9).

## Milestones

| Milestone | What | Where it lives | Acceptance | State |
|---|---|---|---|---|
| E1 | **The stream**: `events_stream` (migration 0059, tenant row-level security, a `seq` for cursors kept in commit order per account by an advisory lock on append, a `NOTIFY` on `devagotchi_events` per insert carrying ids only). Each event is kept as facts: who acted (a machine, the person, an AI app or the hub, with its name then), its subject, the AI client and MCP session it came through, and the kind's own facts as JSON; its words are written as it is read. The catalog of kinds and their words (`events::model::Kind`); `Events::append_for` (its tenant found from the account) and `store::append_in` for producers already in a transaction; `events_list` after a cursor. Its first producer is the one the request named: an operation reaching a final state, seen through a machine's link (`machines::link::calls::jobs_saw`), appends "Machine laptop responded: exit 0" to the machine owner's stream, credited to the client and session whose tool call started the operation (`events::service::acting`, set by the MCP handler around each call) | `apps/hub/src/engine/events/` (scaffolded by `bebop new domain` and `bebop new endpoint`), `migrations/0059_events_stream.sql`, `machines/link/calls.rs` | catalog test (words from facts); Postgres tests: each account reads its own events, with who acted, from its cursor and never another's, even under the other's tenant; an append waits while an earlier one for the account is uncommitted | done |
| E2 | **The producers**: a machine came online, went offline, responded (an operation settled); an ask is waiting or was answered; an AI app connected or ended | each owner (`machines/link/presence`, the broker's settle path, `input::asks`, `identity/apps`) | each producer's test writes one event, in words from the catalog | after E1 |
| E3 | **Live**: `events_stream` (server-sent events, woken by Postgres `NOTIFY`); Home's activity and the phone app's feed read the stream, not their own polls | `apps/hub/src/engine/events/http.rs`, `apps/web/src/routes/(space)/home/`, the phone app | an event appears on Home and the phone within a second, in the catalog's words | after E2 |
| E4 | **The plugin**: an MCP notification on the account's open sessions for the kinds its switches allow, and `events_since` (a cursor) to catch up | `apps/hub/src/clients/mcp/`, `identity::model::TOOLS` | a connected AI app is told "Machine laptop responded" the moment the dashboard is | after E3 |
| E5 | **Sessions**: one list of the account's browsers, phone apps, AI apps and machines, each ended there (revoking its credential) | `apps/hub/src/identity/`, `apps/web/src/routes/(space)/account/` | the list matches what can act for the account; ending one stops it at once | after E1 |
| E6 | **The phone app, the customer's own**: installed from the instance they signed up on, its manifest drawn for their account (their hub's name, theme, start on their Home); installing it registers their `phone` session, and its push subscription gains their tenant; "Install on your phone" on Home. It moves to their own address with ADR 0006 I9 | `apps/hub/src/ui/web/app/`, `site/pwa.rs`, `notify/push`, `apps/web/` | installed, it opens their Home signed in, names their hub, and receives only their pushes | after E5 |
| E7 | **Dashboards from the stream**: the customer's "What happened" (machines responding, asks answered, apps connected) and Cloud Admin's Insights counting events by kind over time | `apps/web/src/routes/(space)/home/`, `apps/web/src/routes/(ops)/cloud/insights/` | each chart's numbers are the stream's | after E3 |
| E8 | **Proven live**: one machine's answer shows at the same moment, in the same words, on the dashboard, the installed phone app and Claude's chat | a run on app.devagotchi.com | the operator's run, recorded here | after E4, E6 |

## Validation

- Increment 412 follows up [#408](https://github.com/devagotchi/devagotchi/pull/408). The signed-in account reads `GET /api/v1/activity`. AgenticFF serves board history at `GET /api/v1/events`.
- Build the startup router for both tenancy modes without Postgres. With Postgres, read the account feed over HTTP from a cursor, check its tenant boundary, and exercise board history through its existing API tests.
- Each producer's test.
- UI check, lint, tests and build for each screen.
- E8 is the operator's live run.

## Risks

- Writing an event on every operation adds rows. They are small, retention prunes them like
  visits do, and Insights reads rollups.
- A surface that misses `NOTIFY` (a dropped connection) resumes from its cursor; nothing is lost
  because the row is the record.
- An AI app must never see another account's events, nor kinds its switches do not allow: the
  stream is tenant-scoped and the MCP delivery filters by scope.

## Delivery

E1 reached main in #408. Its [Postgres CI job](https://github.com/devagotchi/devagotchi/actions/runs/49192449421/job/151330579173) reported the duplicate GET after merge. Increment 412 reproduces the panic with the old route. The new route passes the startup test in both tenancy modes, account and board isolation tests on disposable Postgres, and generated client verification.

**The correction before any release carried 0059 (increment 412, 2026-12-14).** Read against how event logs are kept elsewhere, the first E1 had three flaws, and since #408's release failed, 0059 was corrected in place:
- **Its cursor could lose events.** A sequence is drawn at insert, not at commit, so two appends for one account could commit out of order. A reader past the later one would never see the earlier one. Each append now holds its account's advisory lock until it commits.
- **It kept sentences.** "Machine laptop responded: exit 0" was the row. A reworded catalog, another language or a dashboard counting exit codes could not use it. The row now keeps facts, and the words are written as it is read.
- **It had no author.** Nothing said which machine, AI client or session acted. The row now keeps the actor, and the client and session whose call caused it.

**DELIVERY INCOMPLETE. E2 remains open.**
