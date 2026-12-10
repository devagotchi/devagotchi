# Roadmap: the platform by domain, across its three builds

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: the operator, 2026-12-08: one roadmap that makes the platform clear, grouped
  by the same taxonomy as the code ("properly grouped by taxonomy", "the roadmap should clearly
  make this clear"), across the three releases: the solo/founder release, the commercial
  release, and the internal build.
- PR: not_created
- Branch / baseline: `increment-364/roadmap`, from `main` at `d3bb7c62`
- Objective: one page that answers, for every capability of the platform: which builds carry
  it, how far it is (with the evidence), what is next, and which plan holds the detail.
- Non-goals: re-deciding anything already ruled. Detail stays in each domain's plan.

## How to read this page

- **The one page.** This is where to look first. [program.md](program.md) is the record of the
  operator's instructions; [path.md](path.md) says what "done" means; each domain's plan holds
  its detail. A plan's own status line can lag `main`: the evidence here is what is on `main`
  (the [CHANGELOG](../../../CHANGELOG.md) increment, or the test that proves it).
- **Status words** are [path.md](path.md)'s: **built** (code and a test exist), **partial**
  (the gap is named), **absent** (no code). Nothing below is **done** in the path's sense yet:
  no row has a receipt from the operator's own server and phone.
- **Builds.** S = the solo/founder release, C = the commercial release, I = the internal
  build. Most capabilities are in all three; the exceptions are marked.
- **Domains** are the code's folders (`engine/hub/src/<domain>/` and the crates beside it,
  [layout](../../patterns/layout.md)), so a row here, its folder and its plan line up.

## The three builds

| Build | For | Made of | Built by | What still separates it |
|---|---|---|---|---|
| **Solo / founder (S)**, the official release | One person or a team on their own hub: everything Desktop Commander does, done better, plus AgenticFF and the AI gateway; an owner and local users | `devagotchi` from the release pipeline alone ([program.md](program.md) §6) | GitHub: `release.yml`, `image.yml` (`ghcr.io/devagotchi/devagotchi`) | **R4**: hosting many customers is still compiled in, off by config. No release tag until a true baseline (operator, 2026-12-07) |
| **Commercial (C)**, powered by Shippin | People who want it hosted: free and paid tiers, friends and family comped, dedicated placement as a paid option ([ADR 0003](../../../docs/adr/0003-hosting-pooled-free-per-instance-paid.md)) | Core with hosting on, started by `devagotchi-cloud` (`serve_with`) with the cloud's own pieces | `devagotchi/devagotchi-cloud` CI | Its image and deploy (the dry run of 2026-12-07); tenancy from core ([ADR 0007](../../../docs/adr/0007-core-and-enterprise-boundary.md) M2) |
| **Internal (I)** | Developing and measuring the product | The workspace plus `devtool/` (bebop, api-codegen), with dev stats and diagnostics | Local, GitHub CI, the lab forge (Linux) | **Step 8** of [program.md](program.md): the `internal` feature and the check that the official build holds no internal part |

## The domains

### Machines: running anything on your machines

`engine/machine-engine`, `runtime/link`, `interfaces/mcp`, `engine/hub/src/machines/`.
Plans: [desktop-commander-parity](desktop-commander-parity.md), [macos](macos.md),
[root-steps](root-steps.md), [dormancy-and-reauth](dormancy-and-reauth.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| Commands, files and processes, local and through a hub | S C I | built: Linux and Windows (`tests/e2e.py` in CI); macOS broker, join and update (increment 333, MAC1 to MAC8) | macOS through a hub in CI |
| Search sessions, interactive prompts, settings, recent calls | S C I | built (increment 312) | |
| Every machine's own shells | S C I | built (increment 338) | |
| Copy a whole file between machines | S C I | built (increment 356) | |
| A root step, approved on the phone with a passkey | S C I | built (increment 357, #357) | |
| Joining: one line per system, no sudo, Docker | S C I | built (increment 333, free-edition D2, increment 209) | |
| Machines follow the hub's build | S C I | built on Linux (`tests/machine_update_probe.py`) | |
| Dormant machines, signing back in by a link | S C I | absent ([dormancy-and-reauth](dormancy-and-reauth.md)) | the plan's first milestone |
| Every Desktop Commander tool, its complaints resolved | S C I | the gate in [desktop-commander-parity](../../docs/desktop-commander-parity.md) | the rows still open there |

### Documents: PDF, Excel and Word

`engine/documents` (the bounded child, the font pack). Plans: [documents](documents.md),
[write-pdf](write-pdf.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| PDF: `read_pdf`, `write_pdf`, `edit_pdf` | S C I | built, on the machine and through a hub (increments 323, 327) | |
| Excel: `read_xlsx`, `write_xlsx`, `edit_xlsx` | S C I | built (increment 330) | |
| Word: `read_docx`, `write_docx`, `edit_docx` | S C I | built (increment 331) | |
| `read_file` reads PDF, Excel and Word | S C I | built (increment 332) | |
| Documents on a hub with its own accounts | S C I | built: every path checked against the caller's grant (increment 328) | |

### AgenticFF: the board and the software factory

`agenticff/` (its own repository, a submodule), `engine/hub/src/agenticff/`,
`engine/hub/src/workflows/`. Plans: [agenticff-factory](agenticff-factory.md),
[agenticff-factory-flow](agenticff-factory-flow.md), [agenticff-crate](agenticff-crate.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| The board: claim, notes, handoff, approvals | S C I | built (`agenticff/src/tests/hosted.rs`, `approvals.rs`) | |
| Board settings and workflow forms | S C I | built (PR 277) | |
| Every board operation one transaction, audited once | S C I | built (B3) | |
| The software factory: gates, plans before code, proof of work, review agents | S C I | mostly absent: F12 done, F2 and F3 merged (#346, #347); the rest in [agenticff-factory](agenticff-factory.md) | F4 |
| AgenticFF as its own crate on your Postgres and ClickHouse | S C I | partial: A1 and A4 done | A2 |

### Connections: the AI gateway

`engine/hub/src/connections/`, `engine/connectors`, `catalog`, `client_catalog`.
Plan: [connections-gateway](connections-gateway.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| Outside services through the hub, keys sealed in it | S C I | built, tested against stand-ins only: 27 services, `connection_call`, `email_send` (increment 337) | a live service |
| Apps call with an API key; Vaultix | S C I | built (increment 337) | |
| AI providers and subscriptions through the hub, every call audited per agent | S C I | absent ([program.md](program.md) step 7b) | its plan row |
| Connecting an AI client: the catalog of clients | S C I | built (`client_catalog`, `ui/src/routes/connect/`) | |

### Identity: accounts, sign-in, and AI clients

`engine/hub/src/identity/`, `login`, `input`. Plans: [ADR 0006 and its identity plan](https://github.com/devagotchi/devagotchi/pull/361)
(proposed, PR #361), [connect-scopes-and-guest-merge](connect-scopes-and-guest-merge.md), [api-keys](api-keys.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| Accounts, passkeys, passwords, Google and GitHub | S C I | built | |
| Local users: the owner adds, edits, disables, resets | S C I | built (`web::people`); release acceptance open ([v0.1-release-readiness](v0.1-release-readiness.md)) | R4b moves it out of `tenancy/` |
| AI clients sign in with the hub (OAuth, consent, scopes); a guest account moved into yours | S C I | built (`identity::tests::scopes`, `move_guest`) | |
| API keys | S C I | built | |
| One Shippin ID for every app, each app its own sign-in | S C I | proposed: [ADR 0006](https://github.com/devagotchi/devagotchi/pull/361) awaits the operator's acceptance | identity I2, I3 |
| Sign in with Shippin | S C I | partial: the card exists, untested end to end | after ADR 0006 |

### Hosting: tenants, plans and the operator (commercial)

`engine/hub/src/tenancy/` in core until [ADR 0007](../../../docs/adr/0007-core-and-enterprise-boundary.md) M2 moves it;
`devagotchi/devagotchi-cloud` for billing, the panel and placement. Plans:
[cloud-edition](cloud-edition.md), [comped-plans-and-usage](comped-plans-and-usage.md),
[free-edition](free-edition.md) R4, [ADR 0003](../../../docs/adr/0003-hosting-pooled-free-per-instance-paid.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| An account and tenant for everyone who connects; early access | C | built | R4 |
| Plans and limits per tenant | C | built | |
| Comped plans for a cohort (friends and family), and usage per tenant, day and tool | C | built (#362) | |
| Cost to serve: each tenant's cost beside its plan's list value | C | built (cloud #4, C18) | |
| Tenant addresses and usernames | C | built (increments 358, 359) | custom domains, C15 |
| Organisations and invites | C | built | R4b |
| Billing (Stripe) | C | absent (C4, last of the money work) | after the first charge is planned |
| Provisioning at scale, dedicated placement, the panel for shared and dedicated | C | absent (C5, C16) | |
| The edge and cells on `tx-infra-dev` and `tx-infra-prod` | C | absent (C17); deploy dry run done 2026-12-07 | the host and its route, from the operator |

### Ops: what the hub records and measures

`engine/hub/src/ops/`, `feedback`, `platform/diagnostics`. Plans:
[token-economy](token-economy.md), [dev-build-and-diagnostics](dev-build-and-diagnostics.md),
[telemetry-and-feedback](telemetry-and-feedback.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| The audit chain of every routed call | S C I | built | |
| What every call costs an AI, in tokens | S C I | built (TOK1 to TOK6, increment 333) | |
| Every call followed hop by hop; dev stats; diagnostics export | I (today S C I) | built (D1 to D6, increment 334) | step 8 makes it internal only |
| One anonymous report a day; feedback sent by you | S C I | built (increments 350, 351) | |
| The operator's analytics: visits and milestones | C | built | |

### Interfaces: the screens, the phone and notifications

`ui/` (SvelteKit, ColdLight in `ui/src/coldlight`), `engine/hub/src/web`, `site`, `settings`,
`notify`. Plans: [mobile-experience](mobile-experience.md), [browser-experience](browser-experience.md),
[hub-settings](hub-settings.md), [landing](landing.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| The UI on ColdLight, its routes generated from the typed API | S C I | partial: the foundation and the screens for machines, connections, ops, input, feedback | the rest of program step 7 |
| The phone app, installable | S C I | built, never on a real phone | a real-device run |
| Web push | S C I | built, tested against a fake push service | a real one |
| Approval email, desktop notifications, an update notice | S C I | absent (increments 259, 262 to 264, 240 and 241) | |
| The full browser layout | S C I | absent ([browser-experience](browser-experience.md)) | B1 |

### Knowledge and the kernel

`engine/kernel`, `engine/hub/src/kernel`, `knowledge`. Plans: [kernel](kernel.md), [knowledge](knowledge.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| The lexicon, the dictionary, AI capture | S C I | built (K1 to K5) | |
| Terms, KnowledgeDrops, DidYouKnow beside the screens | S C I | partial: K1 built | K2 |

### Plugins and AI clients

`plugins/`. Plan: [plugins](plugins.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| Claude Code plugin | S C I | partial: installs and asks for the hub; no signed-in session recorded | G2 |
| Codex plugin | S C I | partial: cannot set the hub (increment 211) | |
| Claude Desktop | S C I | partial: `devagotchi setup` writes the entry; no `.mcpb` | increment 269 |
| VS Code, ChatGPT Desktop | S C I | absent (increments 268, 269) | |
| A long AI session picks up new tools | S C I | built (increment 352) | |

### Deploy and releases

`deploy/`, `.github/workflows/`, `runtime/devagotchi`. Plans: [self-hosted-and-provenance](self-hosted-and-provenance.md),
[server-baseline](server-baseline.md), [solo-release](solo-release.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| A self-hosted hub from one command: Postgres, ClickHouse, Caddy, updates and backups | S | built (`deploy/compose/`, CI `hub (compose)`, `hub (deploy scripts)`) | |
| Images on every main build (`:main`, `:sha-*`) | S | built (`image.yml`) | |
| A release | S | absent: no tag until a true baseline (operator, 2026-12-07) | the operator's call |
| The commercial image and deploy | C | absent: dry run done 2026-12-07 (core's deploy scripts follow any image) | the cloud image, then the host |

### Building the product (internal)

`devtool/`, `.ai/rules/`, `.github/`. Plans: [program.md](program.md) §6, [structure-cleanup](structure-cleanup.md).

| Capability | Builds | State and evidence | Next |
|---|---|---|---|
| bebop: layout and naming rules, with shrink-only baselines | I | built: 9 rules enforced | B1, B3 (program step 8) |
| The typed API and its generated UI client | I | built (`devtool/api-codegen`, `--check` in CI) | |
| CI on GitHub (Linux, Windows, macOS, ARM) and the lab forge (Linux) | I | built; the forge is unreachable since 2026-12-08 (its host shows a new name) | the operator's word on the forge's host |
| The internal and official builds kept apart, with a check | I | absent (program step 8) | after R4 |
| One canonical shape for a domain: a template, rules that say what each file is, a scaffold for new domains and endpoints, and a generated map | I | planned ([authoring-framework](authoring-framework.md)): layout rules 1, 4, 5, 7 and 8 have no bebop rule; 15 of the hub's 26 folders lack a front-door section; 260 files outside the role names | F1, after R4c |

## What is next, in order

1. **This page** (increment 364).
2. **R4: hosting out of the solo build, grouped first, then cut** ([free-edition](free-edition.md) R4,
   agreed 2026-12-08):
   - **R4a, one seam.** Core asks one `Hosting` interface what it now asks `multi_tenant()` in
     41 places (14 in `identity`, 6 in `web`, 6 in `tenancy`, 4 in `serve`, the rest spread over
     `ops`, `config`, `agenticff`, `workflows`, `feedback`, `machines`, `settings` and `site`): where a new person's account lives, whether they are let in, what limits apply,
     what sign-in offers, which pages exist. The solo answer: the home tenant, always in, no
     limits, no hosted pages. No behaviour changes. A bebop rule then keeps hosted checks inside
     `tenancy/`.
   - **R4b, grouped.** Every hosted-only piece under `tenancy/` by concern (`access`,
     `operator` with the usage page from `ops/web`, `orgs`, `hosts`); local users move out of
     `tenancy/` into `identity`, since they are core.
   - **R4c, cut.** Superseded by [ADR 0007](../../../docs/adr/0007-core-and-enterprise-boundary.md) M2 (2026-12-10): `tenancy/` moves to `devagotchi/devagotchi-cloud`. As first planned: the `hosted` feature compiles one domain and its routes in or out; the solo
     build refuses `tenancy.mode multi`; CI runs the hub's tests in both builds, the solo one
     proving nothing provisions a second tenant through web, API, command line or MCP.
   - **R4d, deploys.** A hosted hub runs the cloud image (app.devagotchi.com too); the eight
     hosted e2e scripts run against the hosted build.
3. **The authoring framework** ([authoring-framework](authoring-framework.md), operator,
   2026-12-09): the domain template, `shape.front-door` and the other shape rules, `bebop map`
   (a generated map of every domain) and `bebop new domain` / `new endpoint`, so new code starts
   in the canonical shape and every domain is described in one place.
4. **Step 8**: the `internal` feature for dev stats and diagnostics, the same way: group, then cut,
   with the check.
5. **Waiting on the operator**: accepting [ADR 0006](https://github.com/devagotchi/devagotchi/pull/361)
   (then identity I2, I3); the host for the commercial test deploy and how to reach it; the
   forge's host after its rename.
6. **Then [program.md](program.md) step 7 in the operator's order**: Desktop Commander for the
   solo founder (7a), AgenticFF and the AI gateway (7b), friends and family (7c, whose hosting
   half is the rows above).

## Decisions that are the operator's

| # | Decision | State |
|---|---|---|
| D1 | The organisation of the private cloud repository | decided 2026-11-14: `shippinAI`; changed by the operator 2026-12-07 to `devagotchi`, and the repository transferred there by him on 2026-12-10 |
| D2 | Billing provider | decided 2026-11-14: Stripe, last of the money work (2026-12-08) |
| D3 | When to tag a release | decided 2026-12-07: not before a true baseline |
| D4 | One Shippin ID for every app (ADR 0006) | proposed, awaiting acceptance |
| D5 | Hosted hubs run only the commercial image (R4d) | agreed with the R4 plan, 2026-12-08 |

## Delivery

Implementation: this page. Validation: links checked; bebop. Push: not_verified.
PR: not_created. Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
