---
status: implemented
category: security
type: plan
updated: 2026-12-25
---

# Patch serde_json security advisories

- Contract: DG-DELIVERY-1; alpha per [project.json](../../project.json).
- Request: fix the security check at 97200a1 ([failing job](https://github.com/devagotchi/devagotchi/actions/runs/47903580156)).
- PR: #360
- Branch / baseline: increment-360/serde-json-security, main 8a50f72b merged in (2026-12-10).
- Objective: resolve serde_json 1.0.157 and serde 1.0.230 and clear RustSec 2026-0649, 2026-0650 and
  2026-0659 and the yanked serde 1.0.229 (`serde`, `serde_core`, `serde_derive`) without weakening
  policy. On 2026-12-10 main's `security` job failed on all of these
  ([run](https://github.com/devagotchi/devagotchi/actions/runs/48469661256)).
- Non-goals: releases, policy exceptions, API changes, unrelated upgrades.
- Related authority: [security baseline](../../../docs/security-baseline.md).

| Milestone | Task | Dependency | Acceptance evidence | State |
| --- | --- | --- | --- | --- |
| M1 | Update only serde_json through Cargo's resolver | published patched release | updated checksum and reviewable lock diff | complete |
| M1b | Merge main in and update serde, serde_core and serde_derive past the yanked 1.0.229 (`cargo update -p serde -p serde_core -p serde_derive -p serde_json`) | M1 | serde 1.0.230 in the lock; `cargo deny --all-features check`: advisories, bans, licenses and sources ok | complete |
| M2 | Qualify the candidate | M1 | full cargo-deny checks, focused MCP and hub suite | complete |
| M3 | Open review | M2 | exact branch push and PR | complete (#360) |
| M4 | Merge on green | M3; the operator's standing approval to merge on green | exact GitHub CI and merge | pending |

## Risks and verification

Cargo also selected the already-locked Syn 2.0.119 for cssparser-macros instead of the already-locked Syn 3.0.10. No Syn version was added or updated. No runtime behavior or permissions are intentionally changed. Windows
local: cargo-deny all features passed all four categories and MCP library suite
passed 52 tests, and the hub library suite passed 878 tests. The hosted matrix and deployed version are unverified.

## Delivery

Implementation: complete. Validation: on the branch with main merged in (2026-12-10), cargo deny
passed all four categories locally; the local build was stopped by the system for low memory before
any suite ran, so CI is the gate for the build and the suites (the focused suites above passed on
2026-12-08, before serde 1.0.230). Push: d5dadb47. PR: #360. Main: not_verified.
