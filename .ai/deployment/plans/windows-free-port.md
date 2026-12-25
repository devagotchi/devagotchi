---
status: implemented
category: deployment
type: plan
updated: 2026-12-25
---

# The Windows install check binds ports Windows hands out

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: main's `ci` failed on `076563a4` (run 48685803082): `e2e (windows-2022)`,
  "Windows installer (Windows PowerShell 5.1)": the join hub's `listen: 127.0.0.1:50428` was
  refused with os error 10013 and the check stopped ("the join hub was not ready after 30 s").
  Operator, 2026-12-10: "our issues are our issues".
- PR: increment 378. Branch: `increment-378/windows-free-port` from `main`.
- Objective: `deploy/windows/ci-install-check.ps1` binds only ports Windows will let it bind.
- Non-goals: any change to the installers or the hub.

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| W1 | Both hubs' ports come from Windows (a listener on port 0), never a random pick that can land in a range Hyper-V or WinNAT reserved | none | the script parses; the function returns a port under Windows PowerShell 5.1 locally; CI's `e2e (windows-*)` steps pass | done locally |

## Delivery

Implementation: W1. Validation: local parse and run of the function; CI is the gate.
**DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
