---
status: active
category: ui
type: plan
updated: 2026-12-04
---

# Knowledge beside the product: Terms, KnowledgeDrops and DidYouKnow

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-12-03: "true working golden patterns"; tooltips that trigger
  off our knowledgeDrops and DidYouKnow factoids so people understand dev processes; a file and
  folder taxonomy, canonically aligned and grouped, that leads to a clearly grouped UI and a
  boring, predictable structure.
- PR: not_created
- Branch / baseline: `increment-336/knowledge`, from main `5b880c9`
- Objective: the golden pattern ([knowledge.md](../patterns/knowledge.md)) and its first
  working slice end to end: content, checks, endpoint, generated client, ColdLight blocks, one
  real screen.
- Non-goals: remembering which help a person has seen (K2); the factory floor's PracticeHint
  ([agenticff-factory-flow.md](../../agenticff/plans/agenticff-factory-flow.md) F10, which builds on K2); editing
  knowledge from the UI (K4).
- Related: [ui.md](../patterns/ui.md), [api.md](../../engine/patterns/api.md),
  [layout.md](../../engine/patterns/layout.md), [agenticff-factory-flow.md](../../agenticff/plans/agenticff-factory-flow.md) §2.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| K1 | The pattern; `content/knowledge.json` merged by id and checked at start; the `knowledge` hub domain and `knowledge_list`; the generated client; `Term`, `KnowledgeDrop`, `DidYouKnow`; `/machines/add` wired | none | hub tests `knowledge::`, `site::`; UI `npm run verify` and Storybook; bebop | built on this branch |
| K2 | Seen once: the account remembers which drops and hints a person has opened or dismissed; a reset in Settings | K1 | store and endpoint tests; the screen stops offering what was dismissed | pending |
| K3 | Every converted screen names its terms and drops, domain by domain, as program step 7 converts it | K1 | each screen's tests include "works the same with no knowledge" | pending |
| K4 | Knowledge edited from the UI by an operator, versioned, merged into the site's file | K2 | the operator adds a fact from the phone | pending |

## Risks and approved decisions

- A fact must say what its source says; each built-in fact was read against its source on
  2026-12-03 (Google's Software Engineering book ch. 9, DORA's small-batches page, Wikipedia's
  Kanban and Secure Shell pages, the FIDO Alliance's passkeys page).
- Knowledge is public content (no sign-in), like the docs: nothing personal goes in it.

## Verification receipts

Recorded in the PR: the commands run and their results.

## Delivery

Implementation: K1 built. Validation: see the PR. Push: pending. PR: not_created.
Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
