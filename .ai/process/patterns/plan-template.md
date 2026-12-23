---
status: proposed
category: <category>
type: plan
updated: YYYY-MM-DD
---

# Plan template: <what this plan makes true, in a sentence>

- Work order: POA&M item(s) <nn> in `.ai/poam.md`
- Governs: `<code paths this plan changes>`
- Decisions: <links to the decision records it follows or makes, in `.ai/<category>/decisions/`>
- Objective: <measurable: what a person or a test can see when it is done>
- Non-goals: <what it does not do>

## Milestones

| Id | Milestone | Depends on | Evidence that closes it | State |
|---|---|---|---|---|
| M1 | <a change a person or a test can see> | none | <test name, screen, command output> | pending |

## Progress

Dated lines, newest last: what was done, what was proven and how, what is next.

## Decision log

Each choice made while working, with why. One that outlives this plan becomes a record in
its category's `decisions/` in the same commit.

## Outcome

Filled when it is done: what is true now, what was left, and where that went (a POA&M item or
another plan). Then `status: done`, and the file moves to its category's `archive/` (`.ai/<category>/archive/`).
