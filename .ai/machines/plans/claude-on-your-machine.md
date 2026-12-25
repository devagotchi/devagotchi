---
status: implemented
category: machines
type: plan
updated: 2026-12-25
---

# Claude works on your own machine, as you

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-11, approving: "When you approve Claude on the connect
  screen (with "run commands" left on), Claude acts as you on machines you own: no agent setup,
  no separate access request. Exactly like Desktop Commander. Every call is still audited, and
  you can end Claude's connection from the Apps page. The registered-agent and grant system
  stays for shared machines and other people's machines." Found the same day: Claude, signed in
  to app.devagotchi.com, got `not_granted` for every machine tool on the operator's own machine.
- PR: increment 386
- Objective: a person's call (signed in, or an AI app they approved on the connect screen and
  bound to no registered agent) on a machine their own account added goes straight to it, as
  from its terminal; the plugin's seat header no longer refuses machine tools.
- Non-goals: the AI identity and templates ([ai-identity-at-connect](../../identity/plans/ai-identity-at-connect.md)).

## Milestones and tasks

| Milestone | Task | Acceptance evidence | State |
|---|---|---|---|
| R1 | `Hub::person_on_own_machine` (`mcp/callers/start.rs`), checked first in `send_for_request`; `machine_identity` refuses only API keys with no agent and organisations; the seat header is ignored by machine access | Claude in the operator's session runs `hostname` on the operator's laptop once deployed | done, deploying |
| R2 | The journey's `register` (`tests/compose_join_access.py`): the person's own client runs first, then the agent path needs a grant | the e2e journey | done |

## Delivery

Implementation: R1, R2. Validation: `cargo check` (all targets), bebop. Main: merging on the
operator's instruction. **DELIVERY INCOMPLETE until Claude runs on the operator's laptop through the home base server.**
