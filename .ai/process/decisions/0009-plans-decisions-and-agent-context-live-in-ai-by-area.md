---
status: accepted
categories: [every]
decides: One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
amended-by: "0034, 0035"
date: 2026-12-21
---

# ADR 0009: Plans, decisions and agent context live in `.ai/`, by area

## Context and problem statement

By 2026-12-21 the repository held 117 plan files in one flat folder (`.ai/dev/plans/`), named
four ways (by topic, by batch code, by date, by sprint), eight decision records in a second place
(`docs/adr/`), and process contracts in a third (`.ai/docs/`). Nothing tied a plan to the code it
governs. 45 were live, 44 done, 41 superseded and 7 stale; 17 groups covered the same topic
twice or more; the plans index named five different places to start. Every session, human or AI,
started new documents instead of finding the right one (the operator, 2026-12-21: "all of my
planning has been bullshit and wasted as you keep working it new and never being consistent").

## Decision

1. **One work order:** [`.ai/poam.md`](../../poam.md). Only its active sprint is worked.
2. **One decision log:** `.ai/decisions/NNNN-<what-was-decided>.md`, numbered once and never
   reused, MADR 4 front matter (`status`, `areas`, `date`). An accepted decision is not edited:
   a new one supersedes it, and the old one's status says by which.
3. **Plans and research by area:** `.ai/areas/<area>/<slug>.md`, one area per code boundary: a
   hub domain is `hub-<domain>` (it governs `engine/hub/src/<domain>/` and its route in
   `apps/web/src/routes/(access)/`), a layer or crate keeps its name (`agenticff`, `machine-engine`, `ui`,
   `deploy`, `devtool`, `product` for what crosses every boundary). Each area has a card
   (`README.md`): what it governs, its live documents and its decisions.
4. **Front matter on every plan:** `status` (proposed, active, done, superseded, stale), `area`,
   `kind` (plan, research, work-order, history), `updated`, and `superseded-by` when one is.
5. **Done is archived, not deleted:** `.ai/archive/<area>/` keeps what is done, superseded or
   stale, with its history (`git mv`). Live documents and agents read it only when pointed there.
6. **How work flows:** `.ai/process/` (lifecycle, the delivery contract, capture, adapters, the
   retry lifecycle, the plan template). How code is written stays in `.ai/patterns/`; what is
   enforced stays in `.ai/rules/`, each rule checked by bebop.
7. **Instruction files route, they don't hold:** `AGENTS.md` (with `CLAUDE.md` importing it)
   points to `.ai/README.md`, the work order and the area for the code at hand.
8. **The structure is checked, not remembered:** bebop rules (docs category) check the front
   matter, that every link in `.ai/` resolves, that live documents do not lean on the archive,
   and that each area card's generated lists match its documents. A failure says how to fix it.

## Parallel agents

An agent takes one POA&M item, works in its own worktree, and writes into that item's area only:
its plan's progress, and a new decision when one is made. At merge the plan's status and the
card's lists change in the same commit as the code, and a plan that is finished moves to the
archive. Two agents never edit one plan; a second plan on the same topic is a defect the review
removes by naming one canonical and superseding the other.

## Consequences

- An agent working in `apps/hub/src/identity/` reads `.ai/areas/hub-identity/README.md` and
  finds every live plan and decision for it there; nothing about identity lives anywhere else.
- Old paths (`.ai/dev/plans/…`, `docs/adr/…`, `.ai/docs/…`) are gone; every link was rewritten.
- 85 documents left the agents' default reading (done and superseded) without losing history.
- The overlapping groups are named but not yet merged: each live plan that still overlaps another
  is folded into its canonical one as its area is next worked.

## Considered options

- **Keep the flat folder and write an index.** Tried on 2026-11-19 (`docs/documentation-map.md`):
  an audit nobody enforced, stale within weeks.
- **Colocate plans in each code folder.** Rejected: the hub's domain folders hold only their role
  files (bebop `naming.domain-role-files`), and a central tree is what agents search first.
- **Spec-per-feature folders (Spec Kit, Kiro).** Kept as an idea for one large feature; as the
  default it multiplies files and drifts when the spec is not maintained (Böckeler, 2025).

## Sources

MADR 4.0 (adr.github.io/madr); Nygard, "Documenting architecture decisions" (2011); Fowler,
"Architecture Decision Record" (2026); log4brains (monorepo ADRs); AGENTS.md (agents.md) and
Claude Code memory (code.claude.com/docs/en/memory); Anthropic, "Effective context engineering
for AI agents" (2025); Chroma, "Context rot" (2025); OpenAI, "Harness engineering" (2026:
AGENTS.md as a map, a knowledge base checked by CI); Google SWE book ch. 10 (docs with the code,
owners, freshness); Diátaxis.

## Amendment, 2026-12-24: nothing is archived

Amended by [ADR 0035](0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md), on the operator's words of 2026-12-24, "why is it in archives when you where told to have them organized by taxonomy first under .ai and then notes with clear self describing standardized patterns that are proven platform industry aligned": points 5 and 8: done, superseded and stale documents no longer leave for an archive. Every document stays in its category and says its state in its front matter, and what an agent reads first is chosen by that status.
