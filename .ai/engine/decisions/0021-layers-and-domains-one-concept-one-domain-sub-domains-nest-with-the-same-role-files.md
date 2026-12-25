---
status: accepted
categories: [every]
decides: Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word); the code grouped by service, ADR 0034's categories, by the amendment of 2026-12-25.
amended-by: "0034"
date: 2026-12-22
---

# ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). The first of five backend decisions: this one
says where code lives; [0022](0022-configuration-belongs-to-its-domain-and-config-only-loads.md)
configuration, [0023](0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md)
data, [0024](0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md) the contracts to the UI
and the AI, [0025](../../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md)
what agents read. Answers [the organization audit](../research/2026-12-22-organization-audit.md)
findings 4, 5, 7, 9 and 14. Builds on [layout](../patterns/layout.md) rules 0 to 8,
[the program](../../product/archive/program.md) §2 and §5 (N1 to N5, agreed 2026-11-25),
[the domain template](../contracts/domain-template/README.md), G1 and G10 of
[the shared rules](../patterns/shared-rules.md), and [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md).

## Context and problem statement

The operator, 2026-12-22: "properly organized by major boundary ... our domains act as major
categories for folders to be nested under ... hypermodular folder structure that allows svelte to be
the dumb UI that properly displays the rust engine". On 2026-12-20 ([layout](../patterns/layout.md)):
"boring, predictable folders that say what they hold".

The written rules are good and the code half follows them (main at acf9519b, 2026-12-22):

- **Nothing checks which layer may use which.** Three crate edges point the wrong way:
  `devagotchi-hub` (engine) depends on `devagotchi-mcp` (interfaces) and on
  `devagotchi-root-helper` (runtime), and `devagotchi-agenticff` on `devagotchi-connectors` (engine).
- **Two rules disagree about interfaces.** Layout rule 0 says the hub's interfaces "move into
  `interfaces/` domain by domain"; the program §2 and the domain template put `http.rs`, `mcp.rs`,
  `cli.rs` and `web/` in every domain. Layout's crate table names four engine crates; there are six.
- **One concept, several owners** (finding 4): sessions in five places, host names in six, mail and
  signals in five each, roles in four, analytics in five, settings in more; machine tools split
  between `machines/` and `mcp/`, with two listing tools (`machines`, `machines_list`).
- **Role names as folders** (finding 5): `agenticff/http/`, `agenticff/mcp/`, `tenancy/service/`,
  `identity/cli/`, `tenancy/orgs/api/`; roles under other names (`stored.rs`, `schema.rs`,
  `routes.rs`, `mutations.rs`); bebop looks inside neither `web/` nor `tests/`, and any folder with
  a `mod.rs` passes as a sub-domain. 63 of 103 sub-domain front doors lack the four sections; 71 of
  164 `mod.rs` are over 200 lines.
- **`identity/` is organized two ways** (finding 7): storage under `accounts/<x>/`, APIs under
  `identity/<x>/`, pages under `web/<x>.rs`.
- **The top level is not wiring only** (finding 9): `extensions.rs`, `test_keys.rs`, whole crates
  glob re-exported, 17 `pub use` outside a `mod.rs`.
- **17 of 26 hub domains have no area card** (finding 14), so an agent in them finds no plan or
  decision.

## Decision drivers

- A person or an agent knows where a thing is before opening a folder, in every crate alike.
- The established shape: domain-oriented modules, each layered inside (Fowler); the module tree as
  the place implementation is hidden (the Rust Book); the core driven equally by every interface
  (ports and adapters, Cockburn).
- Every rule is data that bebop checks, with a shrink-only baseline (G12).
- Pre-release: a move leaves no alias or re-export; every caller changes with it.

## Decision

1. **The layers, and what each may use.**

   | Layer | Holds | May depend on |
   |---|---|---|
   | `platform/` | wire contracts, the Postgres store, local IPC, diagnostics | `platform/` only |
   | `engine/` | what the product does: the machine broker, the hub, the lexicon, the client and provider catalogs, documents | `platform/`; another engine crate's public surface, never in a cycle |
   | `interfaces/` | an interface that is a crate of its own: the local MCP server over the broker | `engine/`, `platform/` |
   | `runtime/` | the wrapper binary and the sub-processes it starts | `platform/`, `engine/`, `interfaces/`, `agenticff/` |
   | `agenticff/` | AgenticFF, its own repository | `platform/` only; what it needs from a host is a trait it defines |
   | `apps/` | the desktop inspector, the website | `platform/` (the inspector uses contracts and IPC) |
   | `ui/` | the Svelte app and ColdLight | the generated client only ([ADR 0024](0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md)) |
   | `devtool/` | the tools that build and check the workspace | anything, to read it; nothing depends on it, and it is never in the official build |

   The three edges above go on the rule's first baseline and leave it: what the hub takes from the
   local MCP crate moves to `platform/contracts`, what it takes from the root helper moves to the
   engine or the runtime, and AgenticFF reaches the client catalog through a host trait.

2. **A domain keeps its own interfaces.** A hub domain is a vertical slice, layered inside:
   `model.rs` (its types and rules, no IO), `store.rs` (its rows), `service.rs` (its operations, the
   one owner every interface calls, G1), and its driving adapters `http.rs`, `mcp.rs`, `cli.rs` and
   `web/`. Nothing points the other way: `service` never imports its own `http` or `mcp`, `model`
   imports no store. `interfaces/` holds only an interface that is a process or crate of its own and
   serves more than one engine. This replaces layout rule 0's sentence that the hub's interfaces move
   into `interfaces/`.

3. **A domain is the major category; a sub-domain nests under it with the same role files.**
   `engine/hub/src/<domain>/` is one subject (N3). A part with a concept of its own (its own table,
   endpoint or tool) is a sub-domain, `src/<domain>/<sub-domain>/`, with its own front door and the
   role files it needs: `identity/passkeys/{mod,model,store,service,http}.rs`,
   `machines/access/admission/`. Nesting stops two levels below the domain. The same holds in every
   crate that has domains (the machine broker, AgenticFF), so every path reads crate, domain,
   sub-domain, role.

4. **A role name is never a folder name.** `model`, `store`, `service`, `mcp`, `http`, `cli` are
   files; `web/` and `tests/` are the only role folders. A folder is named for its concept
   (`identity/passkeys/`, never `identity/http/`); a file that plays a role under another name
   (`stored.rs`, `schema.rs`, `routes.rs`, `mutations.rs`) takes the role's name or moves into a
   sub-domain. A role file past 500 lines splits by sub-domain, never into a folder named for the
   role.

5. **One concept, one domain; every other domain calls its `service`.** Each concept has one owning
   domain, written once in [`.ai/lexicon.yaml`](../../lexicon.yaml) (a new `owner` field). Another
   domain uses it through the owner's `service` and `model` types, never its `store`, `http`, `mcp`
   or `web`, and never keeps a table of its own for it. The owners proposed for the audit's list,
   each confirmed in its domain's pull request (program step 7):

   | Concept | Owners today (finding 4) | Owner |
   |---|---|---|
   | sessions | `identity/accounts/sessions`, `identity/web/sessions.rs` (its own table), `identity/security`, `events`, `mcp/hub.rs` | `identity` (sub-domain `sessions`); `events` reads it for ADR 0008's list |
   | host names | `hosts`, `tenancy/hosts`, `config/hosts`, `dns`, `tenancy/address`, `identity/names` | `hosts` (ADR 0011); `dns` acts on a provider's records for it |
   | mail and signals | `notify/mail.rs`, `notify/signals`, `notify/signal_sinks.rs`, `settings/web/mail*`, `settings/web/sinks.rs`, `identity/web/email.rs`, `config/signals.rs` | `notifications` (program §5), sub-domains `mail` and `signals`; the email provider's entry stays `providers`' |
   | settings | `settings`, `config/live`, 13 `config/<domain>.rs` | `settings`, the one registry ([ADR 0022](0022-configuration-belongs-to-its-domain-and-config-only-loads.md)) |
   | roles | `authz`, `identity/accounts/roles`, `tenancy/orgs/*roles`, `tenancy/web/roles.rs` | `authz` (platform-foundations D4) |
   | analytics and audit | `ops/{analytics,telemetry,warehouse,diagnostics}`, `config/telemetry`, `settings/web/analytics.rs`, `tenancy/web/analytics`, `site/analytics_copy.rs` | `analytics` and `audit`, split from `ops` (program §5) |
   | machine tools | `machines/`, `mcp/` | `machines`; `mcp` keeps only the server's wiring (`mcp_server`) |
   | sign-in | `login/`, `identity/` | `identity`, `login` merged (program §5) |
   | input | `input`, `asks` | `input`, `asks` its sub-domain |
   | profile, catalogs, plans, approvals, words | two, five, four, three and two places | named in each domain's pull request, from the audit's list |

6. **What a front door says.** A domain's and a sub-domain's `mod.rs` holds its module docs under
   *Owns* (its tables, by prefix), *Serves* (its endpoints, tools, pages and CLI verbs, by name),
   *Settings* (its config section and its registered live settings, ADR 0022) and *Depends on* (the
   domains it calls, and for what), then one line naming its area card; then its `mod` lines and the
   `pub use` names others may use. No logic, at most 200 lines. `pub use` lives only here (layout
   rule 5) and never globs another domain or crate.

7. **The crate's top level is wiring only** (layout rule 4): `lib.rs`, its `mod` lines and the
   wiring folders that compose domains (`api`, `cli`, `serve`, `store`, `tests`, `web`, named as
   program §5 renames them). `extensions.rs`, ADR 0007's seam, becomes a domain of its own or moves
   into the one it serves; `test_keys.rs` moves to the tests that use it.

8. **Every domain has an area card.** `.ai/areas/hub-<domain>/README.md` for each hub domain, and an
   area for each crate outside the hub, made by `bebop new domain` with the folder, so the card exists
   the day the code does. What it holds is ADR 0025's.

## Considered options

- **A crate per hub domain** (hypermodular in Cargo's sense). A workspace shares one lockfile and
  one target directory, but each crate needs a public API to the others, and `crate::tenancy` alone
  is imported by 131 files outside it, in 26 of the hub's top-level folders, so every cycle would
  have to go first. Rejected for now:
  a domain that comes to stand alone becomes a crate under `engine/`, as the client and provider
  catalogs did, with the operator's yes.
- **Layers first inside the hub** (`src/http/`, `src/store/` holding every domain). Fowler: once a
  layer grows, "split your top level into domain oriented modules which are internally layered".
  Rejected; the role-named folders the audit found are this mistake in small.
- **Each domain's `http.rs` and `mcp.rs` moved into `interfaces/<domain>/`.** One subject in two
  crates, every service item made `pub` to another crate, and G10 already puts a domain's tools,
  pages and SQL in that domain. Rejected (point 2).
- **One concept, one domain left to review.** Review let fifteen concepts gather several owners.
  Rejected; the owner is data and the imports are checked.

## Consequences

- A path says layer, crate, domain, sub-domain and role, in that order, in every crate.
- `identity/` becomes `identity/<sub-domain>/{model,store,service,http}.rs` with `login/` merged in,
  and `machines/access/`'s 58 files become its sub-domains (findings 6 and 7), domain by domain in
  program step 7's order.
- Layout rule 0's interfaces sentence and its crate table, the domain template and
  `apps/hub/AGENTS.md` change in the commit that accepts this, so no pattern contradicts it.
- The three wrong-way crate edges are removed one by one; until then the baseline names them.
- Pre-release: every move updates every caller; nothing is re-exported to keep an old path.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `naming.layer-folders`, `naming.folder-case`, `naming.crate-name-matches-folder`, `naming.forbidden-folder-names` | enforced | the layers and crate names (point 1) |
| `naming.domain-role-files`, `layout.module-home`, `layout.file-size-cap`, `layout.tests-with-their-domain` | enforced | role files, one home, the 500-line cap (points 3, 4) |
| `shape.front-door`, `shape.tests-per-subject` | proposed; to enforce, the front door's scope widened to every sub-domain's `mod.rs` | point 6 |
| `docs.area-cards-current` | enforced | point 8, for the areas that exist |
| `boundary.layer-dependencies` | new, for POA&M 111: each crate's `path` dependencies (as `build.members-in-image-context` reads `Cargo.toml`) follow point 1's table; baseline the three edges | point 1 |
| `naming.role-names-are-not-folders` | new, for POA&M 111: a folder under a domain named `model`, `store`, `service`, `mcp`, `http`, `cli`, `api` or `routes` fails; `naming.domain-role-files` looks inside `web/` and `tests/` | point 4 |
| `layout.front-door-size` | new, for POA&M 111: a `mod.rs` holds at most 200 lines (the `max_lines` engine) | point 6 |
| `boundary.other-domains-through-their-service` | new, for POA&M 111: no `crate::<domain>::{store,http,mcp,web}` outside `<domain>/` (a new engine that compares the importing file's domain); baseline today's | point 5 |
| `docs.area-card-per-domain` | new, for POA&M 111: every hub domain folder that is not a wiring folder has its card | point 8 |
| lexicon `owner` | `apps/devagotchi/tests/ai_lexicon.rs` extended: each `owner` names a domain that exists, and no concept has two | point 5 |

## The work it creates

Closes with POA&M **111** (the rules above), **112** (the renames) and **113** (one concept, one
domain; `identity/` and `machines/access/` as sub-domains; no glob re-exports; an area card per hub
domain). Proposed new items, numbered in [the POA&M](../../poam.md) on 2026-12-22 and open until this
decision is accepted (first labelled 0021-a to 0021-c):

- **133** The layer table held by `boundary.layer-dependencies`, and its three edges removed.
- **134** The concept owners in the lexicon (point 5), with the `owner` field and its check.
- **135** Area cards for the 17 hub domains without one and for each crate outside the hub.

## For the operator to decide

- Point 2: each domain keeps its `http.rs`, `mcp.rs`, `cli.rs` and `web/` (recommended), and layout
  rule 0's sentence moving them into `interfaces/` goes; or they move out, crate by crate.
- Point 5's owners, above all mail and signals under `notifications`, `ops` split into `audit` and
  `analytics`, and where `extensions.rs` (ADR 0007's seam) lives.
- Point 3's limit of two levels below a domain.

## Accepted with

- Point 2: each domain keeps its `http.rs`, `mcp.rs`, `cli.rs` and `web/` (recommended); layout rule 0's sentence moving them into `interfaces/` goes.
- Point 5: the owners as point 5's table gives them, mail and signals under `notifications` and `ops` split into `audit` and `analytics` included.
- Point 3: at most two levels below a domain.

## Sources

Read 2026-12-22, from the maintainers' own pages:

- Cargo, Workspaces (shared `Cargo.lock` and target directory, members, `workspace.dependencies`):
  https://doc.rust-lang.org/cargo/reference/workspaces.html
- The Rust Book, ch. 7 ("By grouping related functionality and separating code with distinct
  features, you'll clarify where to find code"): https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
  and §7.3 (privacy hides implementation by default; "just enough code in the binary crate"):
  https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
- The Rust Reference, visibility (`pub(crate)`, `pub(super)`, private by default):
  https://doc.rust-lang.org/reference/visibility-and-privacy.html
- Rust API Guidelines, checklist (C-WORD-ORDER, C-STRUCT-PRIVATE, C-CRATE-DOC):
  https://rust-lang.github.io/api-guidelines/checklist.html
- Fowler, Presentation Domain Data Layering:
  https://martinfowler.com/bliki/PresentationDomainDataLayering.html
- Cockburn, Hexagonal architecture (ports and adapters):
  https://alistair.cockburn.us/hexagonal-architecture/

## Amendment, 2026-12-25: the code is grouped by service

### The problem

Point 1 put the code in layers, so one service was spread over many folders: on main at ea16d8cd
(2026-12-25) the machines category's code was in nine (`services/machines/machine-engine`, `services/machines/documents`,
`services/machines/ipc`, `services/machines/link`, `services/machines/root-helper`, `config`, and the hub's `machines`,
`catalog` and `workflows`), and the hub held its 35 domains side by side in one `src/`. ADR 0034
already names each category and the folders it governs. The operator, 2026-12-25: "I want it
moved; I am in pre-release".

### What changes

1. **The top level is four groups.** `apps/` (what is built and run: `apps/hub`,
   `apps/devagotchi`, `apps/web`, the UI that was `ui/`, `apps/desktop`, `apps/website`,
   `apps/turnkey-video`), `services/` (a folder per category of ADR 0034, holding its crates and
   data), `platform/` (`contracts` with its `schemas`, `store`, `diagnostics`, `kernel`) and
   `devtool/`; beside them only `deploy/` (with `deploy/scripts`), `docs/` (with
   `docs/reference`), `tests/` (with `tests/audit` and `tests/verification`) and the dot folders.
   `engine/`, `interfaces/` and `runtime/` are gone. Point 1's layer table gives way to these
   groups; what each may use, in point 1's sense, is proposed here for the operator's word with
   POA&M 133: `platform/` only `platform/`; a service `platform/` and another service's public
   surface, never in a cycle (AgenticFF still `platform/` only, and what it needs from a host a
   trait it defines); `apps/` the services and `platform/`; `devtool/` anything, to read it.
2. **The services are the categories.** `services/machines/` (`engine`, the broker that was
   `services/machines/machine-engine`; `documents`; `ipc`; `link`; `root-helper`; `config`),
   `services/clients/` (`mcp`, `connectors`, `plugins`), `services/agenticff/` (the submodule),
   `services/deployment/deploy` (was `services/deployment/deploy`), `services/ops/providers`,
   `services/security/vault`. A crate keeps its package name (`devagotchi-machine-engine`,
   `devagotchi-deploy`).
3. **The hub's domains are grouped by the same categories.** `apps/hub/src/<group>/`, whose
   `mod.rs` is the group's front door (its card and its `mod` lines): `machines` (and its
   `catalog`, `workflows`), `identity` (`authz`, `login`), `site` (`content`, `offers`), `ops`
   (`flags`, `settings`, `feedback`, `providers`), `agenticff` (`input`), `clients` (`mcp`,
   `catalog`, which was `client_catalog`, `notify`), `deployment` (`dns`, `hosts`, `serve`,
   `updates`), `commercial` (`tenancy`, `extensions`), `ui` (`web`, `knowledge`), `engine` (`api`,
   `cli`, `config`, `database`, `events`, `kernel`, `store`), and `connections`. Where a group is
   also a domain, its front door is that domain's and the others are its sub-domains; point 3's
   two levels are counted from each domain, a group that is only a group (`clients`,
   `deployment`, `commercial`, `ui`, `engine`) being none. Point 7's wiring folders sit in their
   groups (`engine/api`, `engine/cli`, `deployment/serve`, `engine/store`, `ui/web`); `tests`
   stays at the crate's top, which is `lib.rs` and the groups' `mod` lines.
4. **No alias.** Every path moved with its code (`crate::identity::authz`,
   `devagotchi_hub::engine::api`, `devagotchi_hub::identity::login`); each module keeps the
   visibility it had. One rename: the site's own `site/offers.rs` (the `offers` section of
   `site.json`) became `site/offers_copy.rs`, as the site's other words are named, because the
   `offers` domain is now `site/offers/`.

The other points stand: a domain keeps its interfaces (point 2), role names are never folders
(point 4), one concept has one domain (point 5), a front door says what it is (point 6), and every
domain has its card (point 8, as ADR 0034 amended it).

### Confirmation

`naming.layer-folders` allows the four groups and the agreed folders; the layout rules
(`layout.file-size-cap`, `layout.module-home`, `layout.tests-with-their-domain`,
`naming.folder-case`, `naming.crate-name-matches-folder`) look at `apps/`, `services/`,
`platform/` and `devtool/`; `.ai/taxonomy.toml` names each group and service as its category's
code; [layout](../patterns/layout.md) rule 0 is this layout.
