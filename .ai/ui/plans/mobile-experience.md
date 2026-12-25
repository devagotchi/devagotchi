---
status: active
category: ui
type: plan
updated: 2026-12-24
---

# The phone: the tailored mobile experience

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-11-11: a tailored mobile experience; swipes and a popup
  overlay to travel effortlessly between AgenticFF, Overview and the other tabs.
- PR: not_created
- Branch / baseline: one `increment-N/<topic>` branch per milestone, from `main`
- Objective: everything a person does with their agents fits one thumb: see what needs them,
  decide, steer, and move on.
- Non-goals: a native app (the installed web app is the app); features that only make sense
  with a keyboard (those are the browser track).
- Canonical architecture / related plan: [spec P1](../archive/spec-phone-app.md),
  [mobile navigation](../archive/mobile-navigation.md), [roadmap](../../product/archive/roadmap.md). Code: `apps/hub/src/ui/web/app/`,
  `web/assets/app.js`, `web/hub.css`; the app's service worker and offline: `apps/web/src/service-worker/`,
  `apps/web/src/routes/worker.svelte.ts`, `apps/hub/src/ui/web/ui_build/http.rs` (`worker`).

## Rules every milestone keeps

- Every gesture has a tap that does the same (WCAG 2.5.1). Swipes start 24 px in from the
  edges (iOS Back) and never in something that scrolls sideways or is `[data-no-swipe]`.
- Server-rendered pages that work without JavaScript; the script only adds. One CSP, no inline
  script or style. Tap targets at least 44 px; text fields 16 px so the phone does not zoom.
  (Noted 2026-12-24: the first sentence contradicts accepted
  [ADR 0019](../decisions/0019-one-phone-shell-the-portal-with-the-assistant-as-one-surface.md)
  point 1, one shell, the SvelteKit app, with the server-drawn frame going, and
  [ui.md](../patterns/ui.md) U1. The ADR holds; this rule waits for its owner to rewrite it.)
- No sideways scroll at 390 px, checked in CI (`tests/app_browser.py`).

## Which phone first (recovered 2026-12-22)

The operator's words, in order:
- 2026-11-18: the phone app tailored to Android, his own phone ("true tailored experience for
  the ... phone I have android").
- 2026-12-19: "the ability to install the apps mobile to their android and eventual apple".
- 2026-12-22: "the mobile for android and eventual mac with the understanding it will tell them it
  has to be on the home screen and have code to help with that eventually but android for now".

So **Android first**. The iPhone follows later (his "eventual mac" is read here as Apple's
phone, because only an iPhone needs the Home Screen step), with the app telling the person it
must be added to the Home Screen and helping them do it (O5). The rows below that ask for a receipt on both
phones at once (P2g, O6, T2; POA&M 14 and 82) are proven on Android first, and their iPhone
receipt comes when the iPhone does. **Proposed**, for the operator to confirm:
[the playback](../../product/plans/vision-playback.md)'s M2 takes the Android receipt and moves the
iPhone's after it (rec-b there).

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| P1a–d | App shell, home, machine page, board and ticket pages, push | none | spec P1 | done |
| N1 | Tabs Overview, AgenticFF, Approvals, Machines, You; swipe between tabs; Go to sheet | P1 | PR #179, 13-check probe | done |
| P2a | Review queue: finished tickets and waiting approvals as cards with the summary, check results and diff or PR link; Accept, Send back with a note, Later; "Now" and "Later" groups. Buttons, not row swipes (row swipes fight the tab swipe) | factory F4 | app tests; browser test on an emulated iPhone | not started |
| P2b | Live ticket: the agent's activity line updates while the page is open; a reply box sends a note to that agent's inbox | factory F11 | inbox tests; browser test | not started |
| P2c | Notifications open the exact ticket or approval; counts per section on the Go to sheet's chips | P2a | push tests | not started |
| P2d | Search in the Go to sheet: boards, machines, tickets by title or id | N1 | app tests | not started |
| P2e | Offline: moved to O2 and O3 below. Notes and drafts queue; review decisions (Accept, Send back) need the hub, as ADR 0002 says of completion and review | P2a | O3 | moved |
| P2f | Budgets in CI: page weight, script size (app.js under 20 KB), an accessibility scan (axe) on every app page | N1 | CI job | not started |
| AI | Sessions on each machine, opened and resumed from the phone, with push and email: [ai-sessions.md](../../machines/archive/ai-sessions.md) | consent S1 | that plan | not started |
| P2g | Real devices: iPhone Safari installed to the home screen and Android Chrome, by the operator, recorded in the PR | P2a | operator receipt | not started |

## Offline, cache and sync

The operator, 2026-12-18: "the mobile PWA for proper true mobile with local workers for cache
and synch". [ADR 0002](../../agenticff/decisions/0002-bound-board-offline-cache-and-queued-drafts.md) is
the contract for anything queued: the hub is the only authority, a queued write is pending until
the hub acknowledges it, and claims, completion, review and approvals are never queued.

What phones do, checked 2026-12-18 (WebKit's Web Push notes; firt.dev's iOS PWA table):
- iPhone and iPad have no Background Sync, Periodic Background Sync or Background Fetch. An
  installed app sends what it queued when it opens or comes back to the front, never while it is
  closed. Android's Chrome has Background Sync, so there it also goes out with the app closed.
- Web Push on an iPhone reaches only an app added to the Home Screen (iOS 16.4 and later), and
  its permission may be asked only from a tap. Since iOS 26 every site added to the Home Screen
  opens as a web app.
- A browser may clear a site's storage under pressure. The app asks for persistent storage once
  installed, and everything kept on the phone is a copy that the hub can replace.

| Milestone | What | Where | Acceptance | State |
|---|---|---|---|---|
| O1 | **One worker, built by the UI.** `apps/web/src/service-worker/` replaces the hand-written `sw.js`, and the hub serves it at `/sw.js` (`web::ui_build::worker`, no browser cache; a hub without a UI build has none). It keeps every file of its build (all of them, or that version does not install and the one before stays), and each page of the build the hub lets it keep: pages answer `no-cache`, while the approval screen answers `no-store` for each request and is never kept. It keeps the hub's own phone pages working offline until they convert, shows pushes named from the hub's manifest (a hub with its own site shows its own name), and changes version only when the person taps Reload. It never keeps an account's data. | `apps/web/src/service-worker/`, `apps/web/src/routes/worker.svelte.ts`, `UpdateReady.svelte`, `apps/hub/src/ui/web/ui_build/http.rs` | `route.test.ts`, `notify.test.ts`; hub tests: `/sw.js` is the build's worker with `no-cache`, pages `no-cache`, the approval screen `no-store` | done |
| O2 | **Reads kept per account.** An endpoint says `offline: keep` in its Rust data (`http.rs`), generated into the client. `call` keeps its last answer in IndexedDB under the signed-in account; when the hub cannot be reached, the page shows it at once with its age ("as of 10:42, offline"). The copy is cleared at sign-out, on a 401 and when another account signs in. Endpoints with a `secret` field are never kept; there is a cap on entries per account and on age. | `devtool/api-codegen`, `apps/web/src/api/` | unit tests on an in-memory store; a browser test that goes offline | not started |
| O3 | **Writes queued (ADR 0002).** Only endpoints that say `offline: queue`: notes, drafts, feedback, new-ticket proposals. Never an approval, a claim, a completion or anything that grants or spends; those say at once that they need a connection. Each entry gets an operation id before it is stored. The hub keeps one receipt per id: the same id with the same payload replays its first answer, and a changed payload is refused (`operation_reused`). A pending entry shows as pending. The queue is sent on reconnect, on coming back to the front, and by Background Sync where the browser has it. A refusal keeps the draft for the person. | hub: a receipts table and its middleware; `apps/web/src/api/outbox.ts`; the worker's `sync` | ADR 0002's delivery gates: a duplicate, a lost acknowledgment, a changed payload, a restart, a revoked permission | not started |
| O4 | **Live and catching up.** The account's event stream ([sessions-and-events](../../engine/plans/sessions-and-events.md) E3) keeps kept reads fresh while the app is open; on reconnect it pulls after its cursor, and an expired cursor fetches afresh. | `apps/hub/src/engine/events/`, `apps/web/src/api/` | an event shows on the phone within a second; a phone back after 10 minutes catches up | after E3 |
| O5 | **Installed.** "Install on your phone": Android's install prompt; on an iPhone, the Share then Add to Home Screen steps (Safari has no prompt). The app knows when it runs installed (`display-mode: standalone`), asks for persistent storage then, and offers pushes only from a tap. | `apps/web/` (Home, You), with sessions-and-events E6 | a story per platform; the operator's check | not started |
| O6 | **Real phones**, by the operator: an iPhone and an Android phone, each installed; it opens offline, a queued note goes out on reconnect, and a push opens its page. | none | the operator's receipt, here | after O3, O5 |

## The phone as the assistant: what reaches you, and what you allow

The operator, 2026-12-19: "the entire purpose of the mobile is to have the phone as a true
assistant, and give the user the ability to naturally tune what triggers what does not as they
create exceptions with friendly UI that gives them grant scopes that can include an experimental
full access per project only global we make them work for it". References: iOS and Android
permission prompts (allow once, while using, never), Claude Code's allow, ask and deny rules per
project, GitHub's fine-grained tokens. Checklist: .ai/product/research/2026-12-19-commercial-bar.md section 11.

| Milestone | What | Acceptance | State |
|---|---|---|---|
| A1 | **What reaches you.** Per kind of event (an approval waits, a machine went offline, an agent finished, a build failed), per project: push, in-app only, or off; quiet hours; each from the event stream's catalog of kinds (sessions-and-events E1) | a kind switched off sends no push; quiet hours hold it until they end | not started |
| A2 | **Approvals answered with a scope.** Allow this once, for this task, always in this project, or never; "always" and "never" become rules the person sees in one list, by project, and takes back in one tap; the hub checks a rule before it asks | a rule made from the phone answers the next matching request without asking, and its removal makes the hub ask again | not started |
| A3 | **Full access, earned.** Per project only, marked experimental, for a set time (an hour to a week), shown on every screen of that project while it lasts. Everywhere at once only after a fresh passkey check, the person typing what it allows, an end time, and an audit line; never by default, never by an AI asking | a global grant without step-up is refused; every full-access grant ends by itself | not started |

## The phone app, tailored for staff and for customers (2026-12-19)

The operator, 2026-12-19: "the phone should have tailored mobile experiences for staff and users …
bleeding edge proven working UI and true separation yet working from the same clear API … weave in
AgenticFF … simple tap full screen views swipe left or right and that minimizes/closes and then
brings you back to your last view, you get a unique overlay that you can easily swipe left to right
and then tap or tap the enter button just below as a fall back and then pull up from the screen for
one view and pull down for another".

**Two experiences, one API.** The customer's phone app (their space on `app.`: what needs them,
approvals, their AgenticFF projects, machines, AI sessions) and the staff phone app (the panel on
`ops.`: sign-ups waiting, customers needing attention, the service's health and alerts). Each
installs from its own address and shows only its own; both call the same typed API under the same
permissions (operator-console C3, C6). Built in the app (ui.md U1), not the server-drawn pages,
which convert.

**The gestures**, each with the platform behaviour it follows, and each with a tap that does the same
(WCAG 2.5.1); no swipe from the screen's edge (iOS takes it for Back); reduced motion respected:

| Gesture | What it does | As the platforms do it |
|---|---|---|
| Tap a card | opens it full screen, the card growing into the page | a shared-element transition (the View Transitions API where the browser has it; the page works without) |
| Swipe left or right on a full-screen view | closes it and returns to the last view, the last view showing beneath as you drag | Android's predictive back, iOS's interactive back |
| The overlay | the views open, as cards: swipe left and right through them, tap one to open it, or the **Enter** button just below as the fallback | the app switcher (iOS, Android Recents) |
| Pull up from the bottom | one view (what needs the person) | a bottom sheet (Material 3, iOS sheets) |
| Pull down from the top | another view (notifications and search) | iOS's Notification Center |

"Bleeding edge, proven working": a feature is used only when it ships in iPhone Safari and Android
Chrome, or works fully without it; each gesture is proven on a real iPhone and a real Android phone
(P2g, O6) before it is done.

| Milestone | What | Acceptance | State |
|---|---|---|---|
| T1 | The customer's and the staff's phone apps: two shells, each its own install, one API | each installs from its own address and shows only its own; a staff screen refused to a customer by the API, not only hidden | not started |
| T2 | The gestures above in the app's shell, each with its tap | Playwright on an emulated phone; then the operator's iPhone and Android | not started |
| T3 | AgenticFF on the phone: each project's board, its tickets full screen, the AIs' notes as a thread, approvals, the handoffs between AIs as they happen (agenticff-factory-flow F18) | the operator follows and steers a project from the phone alone | not started |

## Risks and approved decisions

Research of 2026-11-11: Material allows swiping between tabs only where content has no other
swipeable parts, so review actions are buttons. iOS edge-swipe Back cannot be turned off in a
standalone web app, so the app never uses the edges.

## Verification receipts

Each milestone records its own. N1: probe on an emulated iPhone 13 against `hub serve` on
Postgres 18, 13 checks (PR #179).

## Delivery

Implementation: P1, N1 and O1 done. Push: verified for those (on main). PR: none, trunk on main.
**DELIVERY INCOMPLETE FOR P2 AND O2 TO O6: NOT STARTED**
