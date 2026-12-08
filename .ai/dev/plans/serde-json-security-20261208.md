# Patch serde_json security advisories

- Contract: DG-DELIVERY-1; alpha per [project.json](../../project.json).
- Request: fix the security check at 97200a1 ([failing job](https://github.com/devagotchi/devagotchi/actions/runs/47903580156)).
- PR: not_created
- Branch / baseline: increment-360/serde-json-security off 97200a1.
- Objective: resolve serde_json 1.0.157 and clear RustSec 2026-0649 and 2026-0650 without weakening policy.
- Non-goals: releases, policy exceptions, API changes, unrelated upgrades.
- Related authority: [security baseline](../../../docs/security-baseline.md).

| Milestone | Task | Dependency | Acceptance evidence | State |
| --- | --- | --- | --- | --- |
| M1 | Update only serde_json through Cargo's resolver | published patched release | updated checksum and reviewable lock diff | complete |
| M2 | Qualify the candidate | M1 | full cargo-deny checks, focused MCP and hub suite | complete |
| M3 | Open review | M2 | exact branch push and PR | pending |
| M4 | Merge after review | M3 and operator approval | exact GitHub CI and merge | pending |

## Risks and verification

Cargo also selected the already-locked Syn 2.0.119 for cssparser-macros instead of the already-locked Syn 3.0.10. No Syn version was added or updated. No runtime behavior or permissions are intentionally changed. Windows
local: cargo-deny all features passed all four categories and MCP library suite
passed 52 tests, and the hub library suite passed 878 tests. The hosted matrix and deployed version are unverified.

## Delivery

Implementation: complete. Validation: targeted checks passed; hosted checks pending. Push: not_verified.
PR: not_created. Main: not_verified.
