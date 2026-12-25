---
status: accepted
categories: [every]
decides: A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.
date: 2026-12-25
---

# ADR 0040: A business value is an input in Cloud Admin, never a file or a question

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". The operator gave this rule on 2026-12-11, "UI driven and built like
a proper commercial service" and, of prices kept in a file, "editing a json are you ... serious"; and
again on 2026-12-24. It stood in two finished plans ([plans and prices](../../commercial/plans/plans-in-postgres.md),
[who gets in](../../commercial/plans/sign-up-in-postgres.md)) and in `AGENTS.md`.

Plans, prices and who may sign up follow it. The cost to serve does not (POA&M 315: a file), nor do parts
of the site (rows 71, 327 and 328).

## Decision drivers

- The operator runs the service from its screens, without a developer.
- A change is in force at once and on the record.

## Decision

1. **Every value the business may change is an input in Cloud Admin,** with a sensible default, its range and a line of help.
2. **It is kept in Postgres** and in force at once; a file gives only the first value ([ADR 0022](../../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md) point 3).
3. **An agent that needs one builds the input with a default** and says so. It does not stop to ask for the number.
4. **A value that exists only as a file or an environment variable is unfinished,** except what the hub needs to start.

## Considered options

1. **A file on the server.** Simple to build; needs a developer and a restart. Refused by the operator.
2. **Asking for each value in chat.** Slow, and the answer lives nowhere. Refused by the operator.
3. **An input with a default (chosen).**

## Consequences

- Good: launching needs no code change to set a price.
- Bad: each value costs a screen, its help and its check.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| one list of the live settings, each with its default and range (ADR 0022 point 3 asks for it; not in the code on 2026-12-25) | new | points 1 and 2 |
| a review of each new setting | by hand | points 3 and 4 |

## The work it creates

- Row 315 (cost to serve); rows 71, 327 and 328 (the site).

## Accepted with

The operator's words of 2026-12-11 and 2026-12-24 above; written down at his request of 2026-12-25.

## Sources

- [Plans and prices in Postgres](../../commercial/plans/plans-in-postgres.md) and [who gets in](../../commercial/plans/sign-up-in-postgres.md), read 2026-12-25.
