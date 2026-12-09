# Hosting split: many customers out of the solo build, grouped first, then cut

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: [free-edition](free-edition.md) R4 (operator, 2026-11-14, 2026-11-18 and
  2026-11-20: the solo release is one environment with an owner and local users; hosting many
  customers is the commercial build). The way to do it agreed with the operator on 2026-12-08:
  group by taxonomy first, then cut, never a compile switch at every place ([roadmap](roadmap.md),
  "What is next").
- PR: not_created
- Branch / baseline: `increment-365/hosting-seam` from `main` at `d3bb7c62`
- Objective: the solo build cannot provision a second customer tenant through web, API, command
  line or MCP; an owner still manages local users; the hosted build passes every tenant-isolation
  test. Hosting lives in one domain, `tenancy/`, so it is compiled in or out in one place.
- Non-goals: moving `tenancy/` into a crate of its own (only if it later earns it); changing
  any behaviour in R4a or R4b; the internal build (program step 8, next).

## Where it stands (main, `d3bb7c62`)

Core asks "is this hub hosted?" (`HubConfig::multi_tenant()`, and `counts_visits()` with it) in
41 places: 14 in `identity`, 6 in `web`, 6 in `tenancy`, 4 in `serve`, and the rest in `ops`,
`config`, `agenticff`, `workflows`, `feedback`, `machines`, `settings` and `site`. They ask seven
questions:

| Question | `Hosting::` | Asked in |
|---|---|---|
| Is this hub hosted, for reports and the log? | `is_hosted` | `feedback`, `ops::telemetry`, `site::web::public`, `serve`, `identity` (claim, addresses at start) |
| Can a stranger get an account? | `takes_strangers` | `identity`: sign-up, device codes, Connect with no session, the consent API, `test-accounts`; `web::routes` start and sign-in pages |
| Do the pages for many customers exist? | `serves_customer_pages` | `serve` (organisations API, hosted pages), `web::routes` account page, `identity::web::me`, `web::app::home`, `settings::web::admin` |
| Does the hub count for an operator? | `counts_for_operator`, `is_operator` | `serve`, `identity` (setup), `web` (the operator's visits) |
| Do machine names carry a tenant's tag? | `tags_machines` | `machines::link::presence`, `workflows::mcp` |
| Must queries run under row-level security to start? | `requires_row_security` | `identity` (setup) |
| May a board's wake reach a private network? | `wakes_private_networks` | `agenticff::mcp` (notices, messages) |

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| R4a | **One seam.** `tenancy::model::Hosting` answers the seven questions by name (`HubConfig::hosting()`); every place outside `tenancy/` and `config/` asks it instead of `multi_tenant()`. A bebop rule, `boundary.hosting-through-the-seam` (a new engine, `forbidden_text`), keeps `multi_tenant()` and `counts_visits()` inside `tenancy/` and `config/`. No behaviour changes | none | the hub's suite unchanged; the rule's examples; bebop with no violation | in progress |
| R4b | **Grouped.** Every hosted-only piece under `tenancy/` by concern: `access` (admission, plans, grants), `operator` (its pages, with the usage page from `ops/web`), `orgs`, `hosts`; the hosted branches of identity's pages (sign-up, device codes and Connect for strangers) behind `tenancy::web::hosted`. Local users (`tenancy/web/people.rs`) move to `identity`, since they are core | R4a | the suite unchanged; no hosted page or route outside `tenancy/` | pending |
| R4c | **Cut.** A `hosted` feature on the hub: `tenancy`'s hosted parts and their routes compile only with it; without it `Hosting` answers no to every question and `tenancy.mode multi` is refused at start ("multi-tenant hosting is the commercial build"). `devagotchi-cloud` turns it on. CI runs the hub's tests in both builds | R4b | in the solo build, a test that nothing provisions a second tenant through web, API, command line or MCP; in the hosted build, the tenant-isolation tests | pending |
| R4d | **Deploys.** A hosted hub runs the commercial image (app.devagotchi.com too); `install.sh --tenancy multi` and the compose README's hosted section name it; the eight hosted e2e scripts run against the hosted build | R4c | CI e2e green in both builds | pending |

## Risks and approved decisions

- Approved by the operator on 2026-12-08 with the R4 plan ("hell yes ... do your shit"),
  including the bebop rule and D5 of the [roadmap](roadmap.md): hosted hubs run only the
  commercial image.
- R4a and R4b change no behaviour; R4c changes what the solo build can do, by design.

## Verification receipts

Recorded in each PR.

## Delivery

Implementation: R4a in progress. Validation: pending. Push: not_verified.
PR: not_created. Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
