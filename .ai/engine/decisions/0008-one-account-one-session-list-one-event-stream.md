---
status: proposed
categories: [engine]
decides: One account has one list of its sessions and one stream of what happened, and every surface is a view of them.
---

# ADR 0008: One account, one list of its sessions, one stream of what happened: every surface a view

Status: proposed, awaiting the operator's acceptance. Date: 2026-12-14. Builds on ADR 0001
(Postgres for hosted accounts), ADR 0003 (pooled free, per-instance paid) and ADR 0006 (one
Shippin ID, every app its own sign-in). The plan is [sessions-and-events](../plans/sessions-and-events.md).

## Authority and scope

The operator stated on 2026-12-14 (capitals lowered):

- "our main postgres instance for our customers data and their individual hubs once they sign up."
- "they should then be able to install their own custom tailored phone version of devagotchi that
  bridges the phone and the main instance they signed up for."
- "the plugin, and the phone both are reporting to the same exact end point and session but
  authored properly as a senior dev so it simply just states machine XXXX has responded."
- "we want this properly understood and authored so … their sessions are properly managed. so we
  can truly extend this service's capabilities."

Scope: how a person's account, everything that acts for it, and everything that happens to it are
modelled on a hosted hub, and how each surface (the dashboard, the installed phone app, an AI
app through the plugin, email) shows it. Machines' execution stays the broker's; sign-in stays
ADR 0006's.

## What the code has today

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

## Decision

1. **One instance, one Postgres, one account per person.** Every customer's data lives in the main
   instance's Postgres, each tenant behind row-level security, as it does today. A customer's "own
   hub" is their tenant, reached at their own address (`<name>.devagotchi.com`, C12) on that same
   instance. A process or database of its own is a paid tier's (ADR 0003), never a fork of the code.

2. **Every surface that acts for a person is a session of their account, in one list.** There are
   four kinds:

   | Kind | What it is | Its credential today |
   |---|---|---|
   | `browser` | a signed-in browser | the session cookie |
   | `phone` | the installed phone app | its browser session, plus its push subscription |
   | `ai` | an AI app's connection, through the plugin or a connector | its OAuth tokens and MCP sessions |
   | `machine` | a machine's link | its enrolment |

   Each row has the same fields:
   - what it is, in words ("Jesse's phone", "Claude", "laptop");
   - its kind;
   - when it started and when it was last seen;
   - when it ends.

   The person sees one Sessions page and ends any row there. Ending one revokes its credential.
   At first the list is a read model over the existing tables, not a new store, so nothing
   migrates.

3. **One stream of what happened, per account: `account_events` in Postgres.** It is
   append-only, tenant-scoped by row-level security, and numbered so a reader resumes from its
   cursor. Each event carries:
   - a kind from one catalog (`machine.responded`, `machine.online`, `machine.offline`,
     `ask.waiting`, `ask.answered`, `ai.connected`, `phone.installed` …);
   - its subject (a machine, an ask, an app);
   - its words, written once, from the catalog: "Machine laptop responded";
   - the link to its one page.

   Producers append in the same transaction as the change wherever they can (an outbox), so an
   event exists exactly when its change does.

4. **Every surface reads that one stream, from its own cursor, in the same words.**
   - **Dashboard and phone app:** `events_list` (from a cursor) and `events_stream`
     (server-sent events). A Postgres `NOTIFY` wakes every instance's streams, so it scales past
     one process.
   - **The phone in a pocket:** Web Push, for the kinds that need the person (an ask, a machine
     gone offline). It opens the event's page.
   - **The AI app, through the plugin:** an MCP notification on its open session, plus
     `events_since` (a cursor) to catch up, for the kinds its connection's switches allow.
   - **Email:** asks only (#399).

   Nothing writes its own sentence: when a machine answers, the dashboard, the phone and the chat
   all say "Machine laptop responded", because they all show the same row.

5. **The phone app is the customer's own, and it bridges their phone and the instance they signed
   up on.**
   - It installs from that instance (app.devagotchi.com) while signed in.
   - Its manifest is drawn for their account (`crossorigin="use-credentials"`): their hub's name
     and theme, starting on their Home.
   - Installing it registers their `phone` session, with its push subscription tied to their
     tenant (today's `push_subscriptions` is hub-wide).
   - It reads the same stream and the same asks.
   - Once people can sign in on their own address (ADR 0006, I9), it installs from there instead,
     with nothing else changed.

6. **Extending the service means adding to the catalog.** A new capability adds event kinds and
   their producers, and every surface shows them with no new surface code: Insights counts them,
   the feed lists them, push and the plugin carry them by their kind's rules.

## Options considered

- **Each surface polls its own endpoint** (today: Home polls four APIs every 5 s, the phone app
  its own cards, the plugin nothing). The same fact is worded three ways, and none of them is the
  record. Rejected.
- **A message broker (Redis streams, Kafka, NATS).** A second store, holding the very facts
  Postgres already holds transactionally. `LISTEN/NOTIFY` and a cursor over an append-only table
  give ordering and resumption at this scale. Revisit only when one Postgres cannot keep up
  (ADR 0004's optional cache stays optional).
- **A WebSocket per surface.** Server-sent events are one-way, pass through every proxy and
  reconnect on their own; nothing here needs the browser to stream back.

## Consequences

- One place to word an event, one place to count it, one place to end a session.
- The AI app sees only what its switches allow: the catalog marks each kind's scope, and the MCP
  delivery filters by the connection's scopes, as tools are filtered today.
- The stream is per tenant and never crosses one: row-level security and the cursor's scope hold
  that, and a test with two accounts proves it (launch L18).
- Retention: events are kept like visits (a setting, default 90 days). Insights rolls them up
  first.

## Open question for the operator

Accept as written, or say what to change.

*Redacted on 2026-12-23, as the repository is public: a machine's name in the examples, now `laptop`, replaced by generic words. Nothing decided changed.*
