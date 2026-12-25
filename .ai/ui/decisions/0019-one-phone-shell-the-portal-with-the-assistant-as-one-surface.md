---
status: accepted
categories: [ui]
decides: One phone shell: the portal to every service and AI, with the assistant as one surface.
date: 2026-12-22
---

# ADR 0019: One phone shell: the portal to every service and AI, with the assistant as one surface

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). Builds on
[ADR 0012](0012-the-original-coldlight-is-absorbed-not-reinvented.md) (the chat overlay, orb and
presence come over), [ADR 0017](0017-the-ui-takes-actions-events-and-intents-as-typed-signals-only.md)
(actions, events, intents), [ui.md](../patterns/ui.md) U1, U15, U16 and U22 Q16,
[mobile-experience](../plans/mobile-experience.md) (T1 to T3, O1 to O6, P2g),
[components](../plans/components.md) C2 and D3, [launch-ui](../plans/launch-ui.md) L9 and L10,
[chat-space](../../product/plans/chat-space.md) D6 and D13, and
[ADR 0008](../../engine/decisions/0008-one-account-one-session-list-one-event-stream.md) point 5. Evidence:
[the UI audit](../research/2026-12-22-ui-audit.md).

## Context and problem statement

The operator, 2026-12-22: "the UI still not even providing … the tailored mobile experience that was
more of a portal/tunnel for all of our services and frontier AI to integrate with our chat overlay".
On 2026-12-19: "the entire purpose of the mobile is to have the phone as a true assistant"; "simple
tap full screen views swipe left or right … a unique overlay … pull up from the screen for one view
and pull down for another".

Two phone shells exist today:
- **The server-drawn frame**, still routed: `apps/hub/src/ui/web/app/` (`/app`, `/app/machines`,
  `/app/boards`, `/app/attention`, `/app/focus`, `/app/offline`), its script
  `apps/hub/src/ui/web/assets/app.js` (install banner, swipes between tabs, the Go-to sheet, the focus
  lease) and `web/hub.css`. The installed app opens it: `start_url: "/app"` in
  `apps/hub/src/site/pwa.rs`.
- **The SvelteKit app at phone width** (`apps/web/src/routes/(space)/AppNav.svelte`): a tab bar, the Go-to
  sheet and swipes, rebuilt on 2026-12-20, beside the frame.

Neither has the assistant, an AI to talk to or a portal into the services. The operator's earlier
work already shows the shape: chatmaton's portal ("on a phone a mode is a place you go, not a
dropdown you hunt", `docs/66-portal-modes-and-the-edge.md`), the Shippin blueprint's phone ("a screen
of large tiles, one per part of the panel, to tap into; a tab bar for the places used most; swipe
between related screens"), DevPulse's floating chat (`ChatOverlay.svelte`) and Clyffy's orb and
presence (`overlay.js`, `cw/presence.js`).

## Decision

1. **One shell. The server-drawn phone frame goes.** The SvelteKit app's AppShell is the only shell on
   every device. Each feature of the frame is carried into it first, then the frame's routes, its
   script, its rules in `hub.css` and their tests are deleted (components C2: nothing is deleted
   before its feature works in the shell; `hub.css` itself stays for the other server-drawn pages
   until they convert, C3 and C7):

   | The frame's feature | In the shell |
   |---|---|
   | `/app` home and `/app/attention` | the portal Home (point 3) and Asks |
   | `/app/machines`, `/app/boards` | Machines; Projects (AgenticFF, POA&M 46) |
   | `/app/focus` (the focus lease) | a full-screen view in the shell |
   | `/app/offline` | the service worker's offline page (O1, built) |
   | install banner, pull to refresh, swipes, the Go-to sheet | the shell's install guide (O5), `AppNav`'s gestures (built) |

   The manifest's `start_url` moves to the shell's Home. The customer's and the staff's installs
   (T1, POA&M 81) are two addresses of the same shell, each showing only its own; the API refuses the
   rest.

2. **The assistant is one surface with the machine.** The AssistantDock is a view of the person's
   `assistant` channel (chat-space D13), built from the absorbed chat: the chat blocks and
   components, DevPulse's overlay, Clyffy's orb and presence. It knows the screen (the route and what
   is selected, sent with each message). Its answers render as the app's own components (the machine
   card, the file preview, the terminal, the ask card, a quest), and what it does goes through the
   same actions and intents as a button (U15, ADR 0017). It is glass, the `float` step, solid where
   transparency is reduced.
   - **On a computer:** docked at the right, collapsible, and it can be pulled off to float and be
     dragged, as DevPulse's does; Ctrl+J opens it anywhere (the C0 board).
   - **On a phone:** the Devagotchi mark (its presence, ADR 0016) sits above the tab bar; a tap or a
     pull up opens the dock as a sheet (a peek with the composer, half, full). The conversation opens
     on what needs the person: the waiting asks as cards. This merges mobile-experience's "pull up:
     what needs the person" with the assistant, so there is one place to go, not two.

3. **The phone's Home is the portal.** Large live tiles, one per place, each a place you go:

   | Tile | Shows live | Opens |
   |---|---|---|
   | Waiting for you | the asks, oldest first | each ask's page |
   | Machines | how many online, what each is doing | a machine, its terminal and files one tap away |
   | Projects | the agents at work, the approvals waiting | a board, a ticket |
   | AI | the AIs this person can talk to (their apps, their machines' sessions, keys, local models; chat-space D6) and which are talking now | a channel with that AI |
   | Connections | the services reached, any that failed | a connection |

   A tile opens full screen, growing into its page (ADR 0015); a swipe sideways goes back; the overlay
   of open views (mobile-experience T2) switches between them, with its Enter button; pull down from
   the top opens notifications and search. Every gesture has a tap; no swipe starts at the screen's
   edge.

4. **Installed, and reached by push.** Web Push reaches the installed app (iPhone from the Home Screen,
   16.4 and later; Android) and opens the exact view (P2c). The shell knows when it runs installed
   (`display-mode: standalone`), asks for persistent storage then, and asks for pushes only from a
   tap. The app's badge carries the count of waiting asks where the Badging API exists (installed
   iPhone apps, desktop Chromium); Android's long-press shortcuts open Waiting for you, Machines and
   the assistant.

5. **Fast on a phone.** The shell's first view meets ADR 0015's budgets on the phone profile; the
   dock's code loads when it first opens; the mark and the composer are a few KB; a phone that asks
   to save data gets the `lite` tier.

## Considered options

- **Keep both shells.** Two looks, two code paths, features drifting apart; the installed app keeps
  opening the older one. Rejected.
- **Keep the server-drawn frame and drop the Svelte phone layout.** ui.md U1: server-drawn pages are
  converted, never extended. Rejected.
- **Native apps (React Native, Capacitor).** The installed web app is the app (mobile-experience
  non-goals); one codebase. Rejected.
- **The assistant as its own tab or page.** U16: never a page of its own. Rejected; `/chat` lists
  channels (chat-space), the dock is everywhere.
- **Clyffy's overlay as a script tag on the page.** Vanilla script with colours written inline.
  Rejected as code; its behaviour and states are kept in the Svelte dock.

## Consequences

- One shell, one look, one set of gestures; the installed app is the product the operator sees on
  the desktop, tailored for a thumb.
- The phone becomes the way into every service and AI, and the assistant is in reach on every screen.
- Deleting the frame removes about 1,500 lines of Rust and script (`web/app/`, `app.js`) and the
  frame's rules in `hub.css`, once each feature is proven in the shell on a real iPhone and Android
  phone (P2g, O6).
- Amends mobile-experience's gesture table (pull up opens the assistant, on what needs the person).
  The dock waits on chat-space's Q1 to Q4 for its channels; until then it opens on the asks and the
  page's context, with the person's AI apps reached through the plugin.

## The work it creates

Proposed POA&M items ([the POA&M](../../poam.md)), added there on 2026-12-22 and open until this
decision is accepted:

- **131** One phone shell: the frame's features carried into the AppShell, the manifest opening the
  shell, the frame's routes, script, rules in `hub.css` and tests deleted; the app badge and
  shortcuts.
- **132** The portal Home: live tiles for each place and AI, opening full screen; the mark and the
  dock's sheet above the tab bar.

The dock itself is batch C (117) with chat-space's M2 (POA&M 102). It meets **14**, **46**, **73**,
**81** and **82**.

## Sources

Chatmaton `docs/66-portal-modes-and-the-edge.md` and `docs/70-the-portal.md`; the Shippin blueprint 2
(13 December 2026); DevPulse `layouts/app/ChatOverlay.svelte`; Clyffy `ui/web/static/overlay.js` and
`cw/presence.js`; WebKit, Web Push for Home Screen web apps (iOS 16.4) and the Badging API; MDN, Web
App Manifest `shortcuts`, `display-mode`, `navigator.storage.persist()`; Material 3 bottom sheets;
WCAG 2.2 (2.5.1 pointer gestures).
