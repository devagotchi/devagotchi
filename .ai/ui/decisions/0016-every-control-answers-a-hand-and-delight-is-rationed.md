---
status: accepted
categories: [ui]
decides: Every control answers a hand, and delight (quests, milestones, celebrations) is earned and rationed.
date: 2026-12-22
---

# ADR 0016: Every control answers a hand, and delight is earned and rationed

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). Builds on
[ADR 0012](0012-the-original-coldlight-is-absorbed-not-reinvented.md) (the original's behaviours,
knowledge games and presence come over), [ADR 0015](0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md)
(motion tokens, the effects tier), [ui.md](../patterns/ui.md) U14, U19, U22 (Q2, Q4, Q6) and U23's
states, [components](../plans/components.md) D5 and C1b,
[operator-console](../../ops/plans/operator-console.md) C4 (a setup guide that rewards the effort),
[measurement](../../ops/patterns/measurement.md) and [ADR 0008](../../engine/decisions/0008-one-account-one-session-list-one-event-stream.md)
(the event catalog). Evidence: [the UI audit](../research/2026-12-22-ui-audit.md).

## Context and problem statement

The operator, 2026-12-22: "not even providing true interactive buttons with depth, interactions";
"we are targeting non technical users who need to have UI that has depth and motions, interactions,
and gamify the whole experience to some degree while keeping it tasteful highly informative".

What exists in Devagotchi's ColdLight: Button and Switch answer a hand in layers and phases
(`motion/interaction.ts`: `tap`, `commit`, `go`, `toggle`, `caution`); two tab-bar items and the
unused RouteMap do too; nothing else. No optimistic change, undo, toast, haptics or drag on a page.
CountUp, Pulse, Heartbeat, Reveal, the Visual drawings, DidYouKnow, KnowledgeDrop and Term exist;
the last three on one page. Progress is a bar; nothing marks a milestone; no interaction is counted.

What the original has: behaviours for every kind (`behaviors/`, including drag and drop, drop
zones, toaster and notification centre); interaction overlays as tokens (hover, active, selected,
disabled); knowledge games (`blocks/knowledge/`: a card, multiple choice, ordering by Move Up and
Move Down buttons because "drag-and-drop is hostile to keyboard and screen-reader users"); a
presence layer (`overlays/MinionOverlay.svelte`: characters driven by the product's signals);
DevPulse's interactive pieces inside the chat (`layouts/chat/styles/interactions.css`: options,
choices); Clyffy's presence (`cw/presence.js`: idle, listening, thinking and talking, the talking
driven by the voice's loudness, reduced motion respected).

## Decision

1. **The states a control can be in are data.** Each control's `.variants.ts` lists the states it
   has, from: `rest`; `lit` (under a pointer, or keyboard focus with its ring); `pressed`; `on`
   (a toggle, a selected row); `disabled` (saying why); `busy`; `invalid` (its message below it);
   `dragging`; `target`. Each has its entry in the control's tokens, its story, and its contrast
   checked in every scheme. The original's interaction overlays (hover, active, selected, disabled)
   become the families' state tints.

2. **Every surface a person can act on answers a hand, through ColdLight.** Two interactions join
   the five: `pick` (a card or row that opens: it rises a pixel, the sheen follows the pointer, it
   sinks when pressed, then grows into its page) and `drag` (it lifts to `raised`, its shadow widens,
   it follows the pointer and settles where dropped). Card, List and Table rows that open, Tabs, the
   navigation, chips and the map's nodes carry `interaction()` themselves, on the absorbed
   behaviours; a page never attaches physics.

3. **An answer to every press, on time** (Q2): the pressed state at once; `busy` only past 300 ms, so
   quick acts do not flicker; progress past 1 s; past 10 s the work goes on in the background and a
   notification says when it is done.

4. **Optimistic where it can be undone, and undo instead of "are you sure?"** (Q4, Q6). An endpoint
   whose Rust data names its reverse (generated into the client) may be called through
   `optimistic()` in `apps/web/src/api/`: the change shows at once, the hub's answer settles it, a refusal
   puts it back and shows the Refusal ([ADR 0017](0017-the-ui-takes-actions-events-and-intents-as-typed-signals-only.md)).
   A toast (the absorbed toaster) offers Undo for ten seconds. Approvals, grants, claims and anything
   that spends are never optimistic ([ADR 0002](../../agenticff/decisions/0002-bound-board-offline-cache-and-queued-drafts.md)).

5. **Haptics on phones, sparingly.** Haptic tokens (`tap`, `commit`, `toggle`, `caution`,
   `milestone`) are vibration patterns `interaction()` plays where the Vibration API exists (Chrome on
   Android), for a commit, a toggle, a caution, a finished drag and a milestone, never every tap.
   iPhone Safari has no Vibration API; Switch uses the native `<input type="checkbox" switch>` where
   Safari has it, whose own haptic is to be proven on a real iPhone (mobile-experience P2g). A person
   can turn haptics off.

6. **Every drag has another way** (WCAG 2.2, 2.5.7), as the original's ordering card does: Move Up
   and Move Down or a move menu with one tap, and the keyboard (Space picks up, arrows move, Space
   drops, Escape puts back), announced in a live region.

7. **Delight is earned, informative and rationed.** It marks what a person achieved and says what is
   next; it is never a score.
   - **Quests.** A journey whose steps the hub checks, never ticked by hand (operator-console C4):
     Cloud Admin's setup guide; the customer's first run (account, first machine, first AI app,
     first ask answered, phone installed); Add a machine; U19's nine stages. One ColdLight pattern,
     `Quest`: steps (locked, ready, active, done), the next step as the screen's one main action, a
     progress ring, the reward at the end. Its state comes from the hub, so the phone and the
     person's AI show the same quest.
   - **Milestones** are kinds in the event catalog (ADR 0008): the first machine online, the first AI
     action, the setup done, a hundred calls, a week with every machine online. Each in plain words
     on Home's "What happened", announced once.
   - **Streaks only where they help, never to shame:** "your machines stayed online all week",
     "every ask answered within the hour". Never about time in the app or money spent.
   - **Celebrations, rationed:** palette shapes in inline SVG, at most 40, transform and opacity only,
     at most 1.2 s, for a finished quest, a first machine online and the setup done; once per
     milestone per person, kept by the hub; the `full` tier's glow and shimmer where allowed. Under
     reduced motion, a still badge and the words. No sound.
   - **Presence: the mark has moods.** The original's presence layer and Clyffy's presence states
     become the Devagotchi mark's: calm, at work (an AI is acting), waiting for you (an ask), talking
     (the assistant answering aloud, driven by the voice's loudness as Clyffy's is), pleased (a
     milestone). Inline SVG in the palette, from the event stream; it asks for attention once and
     never blinks on. The same mark launches the assistant on the phone ([ADR 0019](0019-one-phone-shell-the-portal-with-the-assistant-as-one-surface.md)).
   - **Learning as play.** The original's knowledge games (KnowledgeCard, multiple choice, ordering)
     join DidYouKnow and KnowledgeDrop, shown while people wait (a machine joining, a build, an
     install) and as the AI's way to check an understanding in the chat; Term wherever a word may be
     new (U14).

8. **Measured, to keep what helps and cut what annoys** (consented, first party, bounded labels):
   `interaction()` counts `devagotchi.ui.interaction` (control, interaction, route template, plan)
   once for every control; quests count `devagotchi.ui.quest.step` (quest, step, outcome) with the
   time to finish; `devagotchi.ui.celebration` counts each shown and each dismissed early.

## Considered options

- **Points, levels and leaderboards.** Rewards activity, not outcomes; wrong for a tool that runs a
  person's machines. Rejected: quests and milestones carry the meaning.
- **No gamification.** The operator asked for it "to some degree". Rejected.
- **Drag as the only way to reorder or connect.** Fails keyboard and screen-reader users, as the
  original's own ordering card says. Rejected.
- **A confetti library on a canvas.** Its own colours outside the tokens. Rejected.
- **A native wrapper for haptics (Capacitor).** The installed web app is the app
  ([mobile-experience](../plans/mobile-experience.md) non-goals). Rejected.

## Consequences

- Every card, row, tab and button feels like something to pick up; what a person achieved is marked
  once, in words; the product's mark is alive without being noisy.
- The hub gains milestone kinds, quest state and reverse endpoints; each is an endpoint and an MCP
  tool, so the AI can say "your setup is done" in the same words (U15).
- Amends components D5 (`pick` and `drag`); U23's state list takes `dragging` and `target`.
- A celebration that measures as annoying is cut; the numbers decide, not taste alone.

## The work it creates

Proposed POA&M items ([the POA&M](../../poam.md)), added there on 2026-12-22 and open until this
decision is accepted:

- **125** Every interactive surface carries `interaction()` with its states as data, on the absorbed
  behaviours; `pick` and `drag`, each drag with a single-pointer and keyboard way; haptic tokens.
- **126** The Quest pattern on the setup guide, the first run, Add a machine and U19's stages;
  milestone kinds; rationed celebrations; the mark's moods; the knowledge games where people wait;
  the interaction, quest and celebration counters.

It follows batches B and D (116, 118), and meets **68** (undo notices, skeletons, kept drafts, the
command menu) and **69** (optimistic changes where lists allow).

## Sources

The original's `behaviors/`, `blocks/knowledge/`, `overlays/`, `theme/interaction.css`; DevPulse
`layouts/chat/styles/interactions.css`; Clyffy `cw/presence.js`; WCAG 2.2 (2.5.7, 2.5.8, 2.3.3);
Nielsen Norman Group, response-time limits and undo over confirmation; MDN, Vibration API; WebKit,
the `switch` attribute (Safari 17.4); Shopify's and Stripe's setup checklists (operator-console).
