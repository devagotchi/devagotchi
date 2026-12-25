---
status: implemented
category: deployment
type: plan
updated: 2026-12-25
---

# Intel macOS e2e: PostgreSQL without upgrading the runner

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: CI, 2026-12-11. Every PR's `e2e (macos-15-intel)` was cancelled at its hour in
  "Start a throwaway Postgres (macOS)": Homebrew builds no bottles for Intel macOS since
  September 2026, so `brew install postgresql@17` auto-updated, then compiled PostgreSQL, 4 new
  dependencies and upgrades of 9 the image already had (cmake alone over 12 minutes) from
  source. No test ran. It blocked every merge (operator, 2026-12-11: the server pulls each
  merge, so merges must go through).
- PR: increment 382
- Branch / baseline: `increment-382/macos-intel-postgres` from `main` at `9bfcd4fd`
- Objective: on macOS, `tests/throwaway_postgres.sh` installs only what PostgreSQL is missing,
  against the image's formulae (`HOMEBREW_NO_AUTO_UPDATE`, `HOMEBREW_NO_INSTALL_UPGRADE`,
  `HOMEBREW_NO_INSTALLED_DEPENDENTS_CHECK`); the Intel macOS e2e leg gets 100 minutes for the
  compile that remains.
- Non-goals: dropping Intel macOS from the matrix (a support decision; Apple and GitHub drop it
  in 2027); a prebuilt PostgreSQL from another source (a supply-chain choice for the operator).

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| M1 | The script's Homebrew settings; the Intel leg's timeout | none | `e2e (macos-15-intel)` passes in this PR's CI; `e2e (macos-15)` unchanged | done, CI pending |

## Validation

Only CI can show it: the macOS legs of this PR.

## Risks

- Compiling PostgreSQL, icu4c and openssl may still take most of the 100 minutes. If it does,
  the next step is caching the built formulae or a prebuilt PostgreSQL, the operator's choice.

## Delivery

Implementation: M1. Validation: CI. Push and PR: this increment. Main: not yet.
**DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
