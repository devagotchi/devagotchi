---
status: active
area: hub-tenancy
kind: plan
updated: 2026-12-21
---

# Tenancy to the cloud repository: ADR 0007 M2, slice by slice

- Issue / request: [ADR 0007](../../decisions/0007-core-and-enterprise-boundary.md) M2 (operator,
  2026-12-07 and 2026-12-10): all multi-tenancy code lives in the private
  `devagotchi/devagotchi-cloud` and nowhere public. Replaces [hosting-split](../../archive/hub-tenancy/hosting-split.md) R4c.
- Stage: **alpha**. Slices M2b to M2h wait for the working alpha, with M3 (the provisioning
  adapter) and M6 (the CI boundary checks): from M2c on each slice is CI work in both
  repositories, and there is no CI work before a working alpha (operator, 2026-11-16 and
  2026-12-10; decided 2026-12-12). Until then, new hosted work goes into
  `devagotchi/devagotchi-cloud` behind `devagotchi_hub::extensions`, not into core's
  `tenancy/`; the code already in `tenancy/` stays where it is.
- Objective: `engine/hub/src/tenancy/` and the tenant parts of `offers/` leave core. Core keeps
  the home tenant, its row-level security scope, local users and their grants
  (`crate::accounts::tenants`, `crate::identity`). The cloud binary adds tenancy back through
  `devagotchi_hub::extensions`.
- Non-goals: behaviour changes for a hosted hub; billing (cloud C4); the M6 checks.

## Where it stands (main, `a2dd7bb`)

`tenancy/` is 12,575 lines in 9 parts and `offers/` 2,004. R4a and R4b already put every hosted
question behind one seam (`HubConfig::hosting()`, `tenancy::model::Hosting`) and grouped the
hosted pages and the one door for a stranger's tenant under `tenancy/`.

| Part | Lines | Used outside `tenancy/` by (non-test files) | What it is |
|---|---:|---:|---|
| `web` (hosted, operator, grant, usage, analytics, address, orgs) | 3,941 | 26 | every hosted page |
| `orgs` | 2,933 | 12 | organisations, members, teams, project roles, invites |
| `tests` | 1,933 | 86 test files use `tests::tenants` | tenant fixtures |
| `access` | 1,264 | 14 | admission and plan per tenant |
| `hosts` | 1,174 | 15 | tenant addresses (C12, C13) |
| `operator` | 824 | 5 | what `/operator` and usage read |
| `machines` | 234 | 3 | a tenant's tag on machine names |
| `gate`, `model`, `store`, `mod` | 272 | 1 | the MCP gate, the seam, the one door |

`tenancy/` reaches into `crate::store`, `identity`, `web`, `site`, `machines`, `ops`, `config`
and `extensions`; `extensions::HubHandle` already serves the cloud's `/cloud/costs` page.

## Slices

Each slice is one core PR (the part leaves, a hook in `extensions` takes its place, core's
suite passes) and one cloud PR (the part arrives behind that hook, `core/` pinned to the core
PR's merge, cloud CI passes). Core merges first; the cloud pin follows.

| Slice | What moves | Hook core keeps | Acceptance | State |
|---|---|---|---|---|
| M2a | This plan | none | reviewed | done |
| M2b | Tenant test fixtures: `tenancy::tests::tenants` split into core's home-tenant fixture (`accounts::tenants` tests) and the hosted ones, which go with their slices | none | core suite unchanged | after the working alpha |
| M2c | The seam as an extension: `Hosting`'s answers come from `Extensions` (`with_hosting`); core's default is the solo answer to every question; `tenancy.mode multi` without the cloud's answers is refused at start | `extensions::Hosting` | core suite; cloud starts hosted | after the working alpha |
| M2d | The operator's pages: `/operator`, its plan form, `/operator/usage`, `/operator/analytics` (`tenancy::operator`, `web::{operator,grant,usage,analytics}`) | `HubHandle` reads for tenants, usage and analytics | cloud tests for each page; core has no `/operator` | after the working alpha |
| M2e | Tenant addresses: `hosts`, `address` (the address page's API, a tenant's own domains, their DNS check, the edge's `/tls/ask`, the sign-in hand-off; C15, 2026-12-21), their tables (`tenancy_hosts`, `tenancy_domains`, `tenancy_handoffs`, migrations 0053, 0054, 0058, 0060, 0067) | a host resolver on `Extensions`; `auth_sessions.host` and the session rule stay in core's identity | cloud's host and address tests; core serves its own address only | after the working alpha |
| M2f | The way in: `web::hosted`, `access`, `gate`, the one door (`store::make_tenant_in`) | an admission hook; core admits its owner and local users only | cloud's sign-up and early-access tests | after the working alpha |
| M2g | Organisations: `orgs`, `web::orgs` | none beyond M2c | cloud's organisation tests | after the working alpha |
| M2h | Machine tags, the tenant parts of `offers`, and migrations `0007`, `0008`, `0012`, `0017` and tenancy's later ones | extension migrations run after core's | cloud starts on an empty database and on an existing one | after the working alpha |

R4c's work in progress, before this plan replaced it: a compile-time `hosted` cargo feature,
with `tenancy.mode multi` refused in a build without it. It is kept at the tag
`archive/increment-375-hosted-cut` (commit c88b10a4); the branch was retired on 2026-12-13.

It cannot ship as it stands, because the cloud image runs core's own binary, so the hosted
server would refuse to start. M2c's runtime seam (`Extensions`) replaces it.

## Risks

- Core's CI starts hosted hubs from the core binary: eight browser scripts
  (`.github/workflows/ci.yml:335-342`: operator, analytics, workflow, first connect, app and the
  rest) and `install.sh --tenancy multi` (`tests/deploy_scripts.sh:179-216`). A slice that takes
  a hosted page or the way in out of core takes its scripts with it to the cloud's CI, so from
  M2c on every slice is CI work in both repositories.
- Other work on core touches the same files (the authoring framework, F1 to F3). Each slice
  starts from current `main`.
- A core slice that merges before its cloud slice leaves the cloud pinned to the older core
  until the cloud PR merges; the cloud never tracks core's `main` unpinned.
- Existing hosted databases keep their tables; M2h moves only who runs the migrations.

## Delivery

Implementation: M2a done; M2b to M2h after the working alpha. Validation: per PR, CI the gate. **DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
