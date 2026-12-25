---
status: accepted
categories: [every]
decides: Work goes straight to `main` the same day; it is organized before it is compiled; and no CI runs until the operator says there is a real product, so the checks are run by hand and reported.
date: 2026-12-25
---

# ADR 0038: Work goes straight to main, organized before it is compiled, and checked by hand until there is a product

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". How work is delivered was the operator's rule in `AGENTS.md`,
the workflow pattern and the work order, and in no decision. His words:

- 2026-12-16, recorded in commit d487a491: work on main, commit and push the same day, no branch, pull
  request or worktree unless he asks.
- 2026-12-25: no CI until there is a real product; it is his call to "go fast and loose until i see
  it" moving, and his call when it comes back.
- 2026-12-25: "the compiling needs to happen only after you have actually organized the code".

## Decision drivers

- CI spent the operator's minutes and time and did not move the product.
- A build early in a move proves nothing about where the code belongs.
- Honest reports: with no CI, what was not run has to be said.

## Decision

1. **Trunk only.** Work is committed to `main` and pushed the same day. No branch, pull request or worktree unless the operator asks for one.
2. **Organize, then compile.** Code, screens and notes reach their folders first. A build is no step toward that and no evidence of it.
3. **No CI until the operator says there is a real product.** Nothing in the core runs on a push or a pull request; the release workflows start from a version tag. No agent adds one.
4. **Checks are run by hand** before a push, those the change needs, and the report names each one run and each one not run.
5. **It ends at his word.** When he says there is a product, a new record says what CI runs.

## Considered options

1. **CI on every push**, as before 2026-12-25. Costs minutes on every small move. Withdrawn by the operator.
2. **CI on his own runners only.** No charge, but the same wait and the same noise. Not taken now.
3. **Checks by hand (chosen).** Relies on honest reports; the layout check needs no build once its tool is built.

## Consequences

- Good: a move takes minutes and nothing waits on a queue.
- Bad: a break in code no one ran is found late, at the compile that follows organizing.
- Bad: no image is built from a push, so a server that follows `main` stays at its last image until a release is started ([ADR 0010](../../deployment/decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md) resumes with it).

## Confirmation

| Rule | State | Holds |
|---|---|---|
| no workflow in `.github/workflows/` has a `push` to branches, `pull_request` or `schedule` trigger | by hand | point 3 |
| [the workflow pattern](../patterns/workflow.md) | exists | points 1 and 4 |

## The work it creates

- The commercial repository's own workflows still run on a push to its `main` and every ten minutes: the operator says whether point 3 covers them, since one of them builds the image his server pulls (POA&M 330).

## For the operator to decide

1. Whether point 3 holds for the commercial repository. Recommended: stop its timer and pull request checks, keep the image build, started by hand.

## Accepted with

The operator's words of 2026-12-16 and 2026-12-25 above are the decision; this record writes them down at his request of 2026-12-25. The last section's choice is open.

## Sources

- Commit d487a491; `AGENTS.md`, "Where the work stands"; the workflows of both repositories, read 2026-12-25.
