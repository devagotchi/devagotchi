---
status: done
area: deployment
kind: plan
updated: 2026-12-11
---

# Core's image tells the hosted edition to follow

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-11: "start having the server pull the code as it merges
  and update". The hosted edition's follow-core (the commercial repository) ran on a schedule; GitHub
  never fired it in the five hours after it merged, so core's merges (staff roles' successor,
  the operator console) did not reach app.devagotchi.com until it was started by hand.
- PR: increment 384
- Branch / baseline: `increment-384/tell-the-cloud` from `main` at `9bfcd4fd`
- Objective: when main's image is published (`image.yml`'s `publish`), a last job starts the
  cloud's `follow-core.yml` with `CLOUD_FOLLOW_TOKEN`, so a merge reaches the hosted hub as soon
  as its image exists. Without the token it says so and the cloud's 10-minute schedule follows.
- Non-goals: the token itself (the operator makes it: a fine-grained token, Actions: write on
  the commercial repository alone, saved as the repository secret `CLOUD_FOLLOW_TOKEN`); deploying from
  core directly.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| T1 | `image.yml` job `hosted`: on main, after `publish`, `gh workflow run follow-core.yml -R the commercial repository`; no token, a summary line; a refused call, a warning; never a failure | none | the next main Release: the job's summary, and a follow-core run started by it | done, CI pending |
| T2 | The operator saves `CLOUD_FOLLOW_TOKEN` | T1 | a follow-core run whose event is `workflow_dispatch` minutes after a main image | operator |

## Validation

The YAML parses; the job only runs on main, so the first proof is the next main Release.

## Risks

- A token with more than Actions: write on the cloud repository would give core's workflows
  more than they need: the operator scopes it to that one repository and permission.

## Delivery

Implementation: T1. Validation: on main's next Release. Push and PR: this increment. Main: not
yet. **DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
