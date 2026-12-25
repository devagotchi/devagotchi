---
status: accepted
categories: [ui]
decides: The UI and the engine exchange three typed signals only: actions, events and intents.
date: 2026-12-22
---

# ADR 0017: The UI takes three typed signals only: actions, events and intents

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). Builds on
[ADR 0008](../../engine/decisions/0008-one-account-one-session-list-one-event-stream.md) (one event stream per account;
itself proposed), [ADR 0002](../../agenticff/decisions/0002-bound-board-offline-cache-and-queued-drafts.md) (what may queue),
[ui.md](../patterns/ui.md) U2, U9, U11, U15 and U22 Q5, [api.md](../../engine/patterns/api.md),
[measurement](../../ops/patterns/measurement.md) and [sessions-and-events](../../engine/plans/sessions-and-events.md)
E3. Evidence: [the UI audit](../research/2026-12-22-ui-audit.md).

## Context and problem statement

The operator, 2026-12-22: "you need to have our ADRs established for all of this to start linking and
providing our true architecture, the signal/types so we can truly have UI fabric that works with
existing established plumbing, from other tools and established practices for our stack". On
2026-12-15: "MCP baked in so machine code and AI both work as one and the user will not be able to
tell the difference" (U15).

The operator set this out for Shippin's panel on 13 December
(`shippin-platform/docs/blueprints/frame-and-phone.md`, decisions 2 to 4): three kinds of signal,
each listed once and typed: an **action** ("do this"), an **event** ("this happened"), an **intent**
("show this"); a button and the AI send the same ones; the page keeps one connection to the event
stream and a section refreshes when its entities change; "a value the panel does not know is shown
as unknown or stale, never as zero".

What Devagotchi has: actions, as the client generated from the hub's Rust (`apps/web/src/api/generated/`),
sent by `call` and `stream`, each endpoint carrying how an AI may call it (`ai`: tool, scope, effect);
ESLint refuses `fetch` anywhere else. Events: `events_list` is generated and read by no page; the
live stream (E3) is not built; seven pages poll with `setInterval`. Intents: none; the dock that
would send them is not built. Refusals arrive as `ApiError {code, message, next}` and 89 route files
render them, each its own way.

## Decision

1. **Actions: the typed endpoints, and nothing else changes data.** Every change is one endpoint
   generated from the hub (`ui/src/api/generated/<domain>.ts`), sent through `call` or `stream`, and
   the same operation is the MCP tool the AI calls (U15). Its `ai.effect` (read, write,
   irreversible) sets how strict its confirmation is, for a button and for the AI alike.

2. **Events: the account's one stream, typed by kind.** The catalog of kinds (`events::model::Kind`,
   ADR 0008) is generated into `apps/web/src/api/generated/events.ts` as a union on `kind`, each with its
   typed `facts`. The event itself is the envelope every surface reads: `seq`, `kind`, `actor`
   (machine, person, AI or system, with its name), `subject`, `session`, `client`, `facts`, `words`
   (written once, from the catalog), `link`, `at`. The UI never writes its own sentence for an event.

3. **Intents: requests to the frame to show something; they never change data.** One typed list,
   `ui/src/api/intents.ts`, short on purpose and grown only by review:
   - `navigate` (go to a page by its route);
   - `open_panel` (the dock, a sheet, a side panel);
   - `focus` (bring one item of a section into view and light it);
   - `propose_action` (open an action's form, filled in, for the person to read and confirm);
   - `show_progress` (follow a running operation until it ends).

   The AppShell handles every intent. The assistant's answers map to exactly one intent or one
   action and render as the app's own components (U16); the AI never writes markup or reaches into
   the page. A test fails when an intent has no handler.

4. **How a component stays live.** One connection per browser to `events_stream` (server-sent events,
   E3), shared by the tabs, in `apps/web/src/api/live.ts`. A section names the entities and kinds it shows;
   `live(endpoint, input, { kinds, subject })` reads once and re-reads (or patches) when a matching
   event arrives, and the shell says what changed and who did it. A reconnect resumes from the last
   `seq`; a cursor too old re-reads. Views stay pure: data comes in as props from the page. No
   `setInterval` in a route (ESLint). Offline, reads kept and writes queued follow ADR 0002
   (mobile-experience O2, O3).

5. **Nothing invented.** A value the UI does not know shows as unknown, and a kept value shows its age
   ("as of 10:42"), never as zero or as fresh.

6. **One way to show a refusal.** A ColdLight block, `Refusal`, takes an `ApiError`: its title from the
   page's `content.ts` by code (the hub's message when there is none), the hub's message as the
   reason, and `next` as a link when it is a page, a Button when it names an action the person may
   take, and a sentence otherwise (U9). A refusal about a field shows at the field. "The hub cannot
   be reached" and "signed out" are handled once, by the shell. Routes do not render
   `error.message` themselves (a check refuses it).

7. **The browser's own signals go one way.** The UI's measurements (`devagotchi.ui.interaction`, web
   vitals, errors, quest steps; [measurement](../../ops/patterns/measurement.md)) are sent first party in
   batches by `ui/src/api/signals.ts`, only where measurement is on and consented. They use
   measurement.md's names and bounded labels; when the observability work (in progress, not yet on
   main) defines its envelope for telemetry, this sender takes it.

## Considered options

- **Polling per page (today).** Each page decides how often, none is live within a second, and the
  hub is asked when nothing changed. Rejected.
- **A WebSocket per feature.** Two channels for one stream, and a protocol of its own. Rejected; ADR
  0008 chose server-sent events woken by Postgres `NOTIFY`.
- **A client data cache library (TanStack Query, a GraphQL client).** Solid, but a second model of
  the data beside the generated client, and the stream already says what changed. Rejected; `live`
  is a few dozen lines over `call` and the stream.
- **Let the AI write the UI (free HTML, or A2UI from any component).** The operator's rule is that
  the AI uses exactly what a button would. Rejected; an answer maps to one intent or action and
  renders the app's components.

## Consequences

- A person, a teammate, the AI and the phone change the same row, and every open view shows it
  within a second, in the catalog's words.
- Building `live` needs E3 (the stream); until then the polling stays, and is removed page by page
  as E3 lands.
- The intent list is new code in the UI only; the hub is unchanged by it.
- ADR 0008 is still proposed; this decision depends on its points 3 and 4.

## The work it creates

Proposed POA&M items ([the POA&M](../../poam.md)), added there on 2026-12-22 and open until this
decision is accepted:

- **127** The signals: `apps/web/src/api/live.ts` on `events_stream`, the event kinds generated as types,
  `intents.ts` with its handlers in the AppShell, reads refreshed by kind, no `setInterval` in a
  route, unknown and stale shown as such.
- **128** One Refusal block for every `ApiError`; unreachable and signed-out once in the shell.

## Sources

The Shippin blueprint 2, "the frame, the phone and the panel's signals" (13 December 2026); ADR 0008;
WHATWG HTML, server-sent events and `Last-Event-ID`; MDN, BroadcastChannel; GOV.UK Design System,
error messages; OpenTelemetry semantic conventions (measurement.md).
