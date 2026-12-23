---
status: superseded
category: product
type: plan
updated: 2026-12-12
superseded-by: .ai/product/archive/one-user-edition.md
---

# The free edition: one developer's hub on their VM, hypermodular, Postgres, Desktop Commander parity first

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha, pre-release:
  no data kept, no compatibility, no legacy paths)
- Issue / request: operator, 2026-11-14, in his words:
  - "THE FREE VERSION IS DESIGNED FOR ONE DEV TO DEPLOY ON THEIR VM, HAVE POSTGRES ACTUALLY MAKE
    SENSE AND HAVE AT MINIMAL EVERY CAPABILITY AND PROCESS FROM DESKTOP COMMANDER FOR
    ADOPTABILITY. IT THEN EXPANDS: OFFERS PHONE, AGENTICFF, MORE."
  - "the multi-tenant can stay but it cannot be in core, it needs to be properly nested. core is
    not even supposed to exist ... hypermodular self describing folder and files for true scale
    adopting strict patterns based on their stack"
  - "AGENTICFF IS NOT ITS OWN REPO SUBMODULE PROPERLY PULLED IN TO CREATE ITS OWN CLEAR PREFIX
    TABLES"; "THE DESKTOP COMMANDER LOGIN IS STILL NOT IN THIS CODEBASE"
  - "passkeys should not be on a new account, it should be after they have established the
    connection"; "no compatibility, no legacy"
- Supersedes: `postgres-only-hub.md` and `passkeys-after-connect.md` (never merged), the
  2026-11-11 ruling in [cloud-edition](../../commercial/plans/cloud-edition.md) that kept `tenancy.mode multi` in the
  core, and `.ai/product/archive/product-and-platform-plan.md:424` ("SQLite for a standalone one").
- Keeps: ADR 0001 (Postgres of record, ClickHouse) and ADR 0002 (SQLite only as a client's
  offline cache and pending queue); [spec-first-connect](../../machines/archive/spec-first-connect.md);
  [desktop-commander-teardown](../../machines/research/2026-11-03-desktop-commander-teardown.md) as the parity
  reference.
- PR: one per milestone, in the order below
- Branch / baseline: from `5c28f8c`. `v0.1.0` is re-cut at the release commit; that earlier commit is not the baseline.

## What is true today (each checked on `5c28f8c` or the live hub, 2026-11-14)

| Fact | Evidence |
|---|---|
| `engine/hub` is the dumping ground: 188 files, 95,944 of about 121,000 Rust lines | `find engine/hub -name '*.rs'`, `wc -l` |
| Its `src/` has 52 loose top-level files and 17 folders, with overlaps: `account/` and `accounts/`, `analytics/` and `warehouse/`, `agenticff/` inside the hub beside `agenticff`, `identity.rs` (2,093 lines, the old account system) beside `accounts/` | `ls engine/hub/src` |
| `crates/core` is the machine-side engine (run programs, files, job journal), named "core" | `ls crates/core/src` |
| AgenticFF is a crate in this repo, not its own repository; its `board_*` tables are in the hub's store migrations (0014, 0016) | `agenticff`, `platform/store/migrations/postgres` |
| Boards and accounts run on Postgres in `hub serve` | `lib.rs:1047` `using_postgres`; live `/healthz` `"store":{"tenant_rls":true}` |
| Still SQLite in a running hub: machines, join codes, push subscriptions, audit, browser sessions, Nomen sign-ins; plus the old `auth.mode devagotchi` (all SQLite), the store's SQLite backend and twin migrations, and the hub's SQLite board fallback | `lib.rs:524`, `:891`; `web/sessions.rs:26`; `auth.rs:203`; `identity.rs`, `oauth.rs`; `store/src/lib.rs:180-200`; `agenticff/mcp.rs:375`, `:506` |
| Multi-tenancy is spread through the hub (accounts, oauth, web, store RLS, `/operator`, limits) | `tenancy.mode multi` in `config/tenancy.rs`, `tenant_*.rs`, `web/operator.rs` |
| Desktop Commander sign-in parity: email + password works live; Google is built but not configured (no button live); Forgot password says "not available yet" (no mail configured live) | `curl https://app.devagotchi.com/auth/login`; `/healthz` `"mail":{"configured":false}` |
| Desktop Commander machine connect: `curl … \| sh` **without sudo**, the machine shows a code, the person approves it in the browser they are signed in with (device grant), session saved. Ours (on 2026-11-14): `curl <hub>/join/<code> \| sudo sh` with a one-time code, no browser approval; D2 (increment 313) adds `curl <hub>/add/<name> \| sh` | teardown §8.1, §3.3; `src/join/join.sh` |
| Desktop Commander tools we do not have: search sessions (`start_search`, `get_more_search_results`, `stop_search`, `list_searches`), interactive processes (`interact_with_process`, `list_sessions`, `read_process_output` by offset), `list_processes`, `kill_process`, `edit_block` by range and fuzzy, `write_pdf`, `read_file` of PDF/Excel/DOCX/URL, `get_config`/`set_config_value`, `get_recent_tool_calls` | teardown §1.3; the Devagotchi tools this session sees from app.devagotchi.com |
| Passkeys come before a first connection: landing copy (21 mentions in `landing.json`) and the self-hosted claim ("make my passkey") | `engine/hub/site/default/content/`; `deploy/compose/README.md` |

## The shape: the approved layout pattern, applied

The shape is [.ai/engine/patterns/layout.md](../../engine/patterns/layout.md) (operator, 2026-11-13, merged
in #185) and its steps in [structure-cleanup](../../engine/archive/structure-cleanup.md): a crate per boundary;
inside a crate a folder per domain, `src/<domain>/mod.rs` its front door; tests at
`<domain>/tests.rs`; the crate's top level wiring only; 500 lines a new file, held by the size
ratchet. No crate or folder called `core`, `common`, `utils` or `shared`. This plan adds two
things to that pattern (R0) and names where each piece of the free edition lives in it:

- **The front door describes the domain.** Every domain's `mod.rs` module docs carry the same
  sections: *Owns* (its tables, by prefix), *Serves* (routes, MCP tools, pages), *Settings*
  (each with its page), *Depends on*. A person or an agent reads one file and knows the domain.
- **Each domain's tables carry its prefix**, in schema `devagotchi`, Postgres only; a test
  fails on a table without one.

| Where | Owns | Table prefix | From today |
|---|---|---|---|
| crate `machine-engine` | running programs and sessions, files, search, the job journal (on the machine; SQLite there is the machine's own, ADR 0002) | none (machine-local) | `crates/core`, `crates/broker` |
| crates `link`, `ipc` | the machine's outbound link and local IPC (already crates) | none | as today |
| crate `agenticff` (git submodule of `devagotchi/agenthub`) | boards, tickets, notes, approvals, workflows, wake; usable alone on any Postgres (and ClickHouse) | `board_` | `agenticff`, `engine/hub/src/agenticff/`, migrations 0014/0016 |
| crate `tenancy` | many accounts and tenants on one hub, `/operator`, limits; **not in the default build** | `tenancy_` | `tenant_*.rs`, `orgs*`, `web/operator.rs`, `web/hosted.rs`, the RLS policies |
| hub `src/identity/` | accounts, email + password, Google/GitHub/OIDC/Shippin sign-in, browser sessions, passkeys (offered after the first machine), the OAuth server AI apps sign in with, the device page | `auth_`, `oauth_` | structure-cleanup S4 `identity/` plus `accounts/`, `web/sign_in.rs`, `web/passkeys.rs`, `web/sessions.rs` |
| hub `src/machines/` | the registry, joining (device grant), updates, provenance later | `machine_` | structure-cleanup S4 `machines/` |
| hub `src/notify/` | Web Push and mail (SMTP or a Resend connector) | `push_`, `mail_` | structure-cleanup S4 `notify/` |
| hub `src/ops/` | audit chain, the ClickHouse export | `audit_`, `analytics_` | structure-cleanup S4 `ops/` |
| hub `src/connectors/` | outside services through the hub (structure-cleanup ruling 1 names them **connectors**; #188 named them "connections", which the rename plan undoes) | `connector_` | `connections.rs`, `accounts/connections.rs` |
| hub `src/site/` | public pages, copy, assets, docs, `llms.txt` | none | `site/`, `web/landing*`, `web/public.rs`, `web/discovery.rs` |
| hub `src/mcp/` | the MCP tools, grouped by domain (Machines, Files, Processes, Search, AgenticFF, Connectors, Setup) | none | `hub.rs`, `output_schema.rs`, the tool routers |
| hub top level | `lib.rs` and the `mod` lines; `config/`, `store/`, `web/` are folders like every domain | none | structure-cleanup S4 end state |

## The UI: every domain is run from its own pages

Operator, 2026-11-14: "IT NEEDS TO HAVE UI TO SUPPORT IT". Standing rule: every setting is set
in the UI, guided, grouped and next to what it affects. So each domain's front door names its
pages:

| Domain | What the person does there |
|---|---|
| `identity` | `/admin` → Sign-in: Sign in with Shippin (on by default, one switch to turn off), Google with your own client, GitHub, any OpenID Connect, email + password; `/account` → Sign-in and security: change password, linked sign-ins, passkey (offered after the first machine) |
| `machines` | Machines: add (the one line per OS), approve a machine's code, rename, revoke, update, where it runs |
| `mail` | `/admin` → Mail: SMTP or a Resend connection, send a test |
| `push` | You → Notifications: this phone on or off, send a test, the phones that get them |
| `connectors` | You → Connections today (exists); named Connectors by the rename plan |
| `analytics` | `/admin` → Statistics: ClickHouse (exists) |
| `audit` | `/admin` → Activity: the record, filter by machine, agent, person |
| `agenticff` | Boards and tickets (exist), board settings |
| `tenancy` | `/operator`, only in a build with it |
| `hub-server` | `/admin` → Hub: address, updates (track, version running), backups |

Deploy-time values that cannot be set from a page because the hub needs them to start (its
address, its Postgres URL) are listed as such in the hub's `config/mod.rs` front door and nowhere else. A CI
check compares every config key with the domain pages and that list.

## Sign in with Shippin, on from the first start

Operator, 2026-11-14: "shippin.ai available from deployment that can be toggled off so Google
auth is always available". A self-hosted hub shows **Continue with Shippin** (Google and email
through Shippin) with nothing set up, and the owner can turn it off on `/admin` → Sign-in.

Checked 2026-11-14: Sign in with Shippin exists as an OpenID Connect provider
(`config/providers.rs`, `accounts/identities.rs`), but a hub must be registered with Nomen by
hand (`devagotchi hub connect-nomen`); `https://id.shippin.cloud/.well-known/openid-configuration`
has no `registration_endpoint`; it accepts public clients (`none`) and the device grant.

What makes it work with no registration: Nomen accepts **Client ID Metadata Documents** (the
direction MCP takes in its 2026-07-28 revision). A hub's client id is a URL on the hub,
`https://<hub>/oauth/client.json`, naming its redirect address; Nomen fetches it, checks the
redirect matches, and treats it as a public client with PKCE. Nothing is registered and no
secret exists. This is a change in Nomen (its own repository), made and tested there
first (S0).

AgenticFF runs its own migrations against the hub's one Postgres, with a version history of
its own (decided below, held by a test).

## R1 in detail: AgenticFF as its own repository (increment 148)

Facts (checked on `e2caeb3`, 2026-11-15):
- The crate uses three workspace crates: `devagotchi-contracts` (`BridgeError`, `BridgeResult`
  only), `devagotchi-connectors` (`aliases_for_client` only), `devagotchi-store` (`Store`,
  `transaction!`, `scope`, `read`, `random`, `store_error`, `valid_tenant_id`).
- Its tables are made by the hub's migrator: 0014, 0015, 0016 and 0018 are board-only, in
  the one `_sqlx_migrations` history. `board_projects.tenant_id` references `tenancy_tenants`,
  and `HostedBoard::initialize_limited` locks a `tenancy_tenants` row.
- Its domain tests are in the hub: the local board protocol (`agenticff/tests.rs`), the hosted
  board (`hosted_tests.rs`), `inbox_tests.rs` and `standing_tests.rs`. The crate has 2 tests.
- The `devagotchi board` CLI, its hooks and its remote face (4,000 lines) are in the hub,
  tied to the hub's account client; the account client in turn uses AgenticFF's seat header.
- `connections.rs` (the connector catalogue) and `ClickHouseConfig` are in the AgenticFF
  crate but used by the hub.

Decisions:
1. **Its own migrations, its own history.** AgenticFF carries `migrations/` with its own sqlx
   history table, `_agenthub_migrations` (`Migrator::dangerous_set_table_name`, sqlx 0.9), in
   the same schema `devagotchi`. Its first migration is the board schema as it is today, made
   `IF NOT EXISTS` so a database the hub already migrated is adopted, not rebuilt. The hub's
   0014, 0015, 0016 and 0018 leave the hub's set (its migrator runs with `ignore_missing`, so
   a database that applied them still opens). A test migrates a new database with both
   migrators, and one that the hub migrated before the split.
2. **No hub table under a board table.** The foreign key to `tenancy_tenants` is dropped; the
   tenant is the scope the host gives it (RLS on `devagotchi.tenant`, as now). The per-tenant
   board count lock becomes `pg_advisory_xact_lock` on the tenant.
3. **The Postgres engine is shared, the hub's tables are not.** `devagotchi-store` keeps the
   engine (open, the hub role, `scope`, `transaction!`, retries, `testing`) and loses the
   hub's migrations, which move to the hub crate (each domain owns its tables). AgenticFF
   depends on `devagotchi-store` and `devagotchi-contracts` by git; this workspace patches
   them to its own paths, so one copy of each is built here.
4. **What moves into AgenticFF:** the board domain tests; the `devagotchi board` CLI, its hooks
   and remote face, with the remote side a trait the hub's account client implements (the
   seat header lives in AgenticFF); `migration.rs` is deleted (pre-release: nothing is
   imported) along with `hub import-board`. The hub keeps `agenticff/`: the MCP tools, the
   board router (Postgres only: the account-board files and the `boards` shared from a
   directory are deleted), the registry and the pages.
5. **What leaves AgenticFF:** the connector catalogue goes to the hub's `connectors` domain;
   `ClickHouseConfig` stays (the export is AgenticFF's).

Acceptance: `devagotchi/agenthub`'s own CI runs its tests on Postgres; this repo builds with
the submodule (`git submodule update --init`, CI checks out with `submodules: true`);
`grep -rln rusqlite engine/hub` lists only `ai.rs` (moved to the machine engine in increment 150).

## Milestones

| # | Task | Acceptance evidence | State |
|---|---|---|---|
| R0 | Extend `.ai/engine/patterns/layout.md`: the front-door sections (*Owns*, *Serves*, *Settings*, *Depends on*) and table prefixes; a test that every migration's tables carry a domain prefix | the test fails on an unprefixed table; the pattern doc diff | done in increment 145 (receipt below) |
| R1 | AgenticFF as `devagotchi/agenthub` (new public repo), pulled in as a submodule at `agenticff`, owning its `board_*` migrations; the hub's `agenticff/` folder becomes its MCP and page wiring only | AgenticFF's own CI runs its tests on Postgres; this repo builds with the submodule | done in increment 148 (#196, receipt below): github.com/devagotchi/agenthub, submodule at `agenticff` |
| R2 | [structure-cleanup](../../engine/archive/structure-cleanup.md) S1 to S4, reconciled with #184 first (its open item); `crates/core` becomes `machine-engine` | each step's own evidence there | in progress, moves only: the `devagotchi ai` journal to the machine engine (150, #198); S4's domains `ops/` (152), `notify/` (153), `tenancy/` (155), `identity/` (156), with `accounts/` split first (154); S1 each domain's tests in it (157); `mcp/` from `hub.rs` (158); S2 `account` → `login` (159); `crates/core` → `engine/machine-engine` (`devagotchi-machine-engine`, 160). `crates/broker` folded into the engine as `service`, and the `hub_analytics_*` tables renamed `analytics_*` (migration 0030) in increment 162. Left: `connections` → `connectors` with the inbound side named clients (structure-cleanup ruling 1) |
| R3 | Postgres only: machines, push, audit, browser sessions, Nomen sign-ins move into their domains' tables; `auth.mode devagotchi`, the store's SQLite backend and twin migrations, and the hub's SQLite board fallback are deleted | a hub test runs `hub serve` with every feature exercised and finds no `*.sqlite3` in the state directory; `grep -rln rusqlite engine/hub platform/store` empty | in progress, increment 147 (#195): machines, push, audit, browser sessions and Nomen sign-ins on Postgres; `auth.mode devagotchi`, the SQLite backend and twin migrations deleted; every table prefixed (receipt below). the hub's SQLite board fallback, `hub import-board` and the board command line left the hub in R1 (#196). The `devagotchi ai` journal moved to the machine engine (`crates/core/src/ai/`) in increment 150, so `grep -rln rusqlite engine/hub platform/store` is empty, and `tests/e2e.py` fails if the hub's state directory holds a SQLite file after every probe. Done |
| R4 | Commercial multi-tenancy as its own crate, outside the default build. Operator clarification, 2026-11-20 ([editions](../../commercial/plans/editions.md#current-clarification-2026-11-20)): self-hosted has one environment with an owner and local users. Keep accounts, local permissions and revocation in core; separate customer provisioning, tenant organisations, operator controls and hosted plan limits. Preserve internal scope keys and database access controls. The existing hidden organisation pages are not a local-user management implementation | the default build cannot provision a second customer tenant through web, API, CLI or MCP; an owner can manage local users, and an ordinary user can use granted resources but cannot administer the hub; the hosted build still passes tenant-isolation tests | in progress: [hosting-split](../../commercial/archive/hosting-split.md) R4a and R4b done; R4c replaced by [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md) M2 (tenancy to `devagotchi/devagotchi-cloud`, 2026-12-10); supersedes the earlier one-account/no-local-user requirement |
| U0 | The UI contract: each domain's pages listed in its front door; `/admin` grouped by domain; the CI check that every config key has a page or is a listed deploy-time value | the check fails on a config key with neither | partial: the check (`config/live/tests.rs`) and the live settings on `/admin` (increment 198); each domain's pages in its front door is not done |
| S0 | Nomen accepts Client ID Metadata Documents (public client, PKCE, redirect checked against the hub's document); in `nomen-react-go`, with its tests | Nomen's tests; a hub on a fresh domain signs in through the issuer the operator configured, with nothing registered | not started (other repository; blocks a Shippin button with no client id) |
| D1 | Sign-in as Desktop Commander's: **Continue with Shippin** offered from `/admin` → Sign-in (the switch defaults to on; off removes the button), Continue with Google when the owner adds their own client, email + password (Sign in / Sign up), Forgot password by email; nothing else before the AI app gets its connection | a fresh hub shows the Shippin card with an empty issuer and no button; saving an issuer shows the button; the switch removes it | partial: the card, the switch and the notice are in this tree (`web/shippin_tests.rs`). A button with no issuer configured is not invented. Forgot-password mail was already a separate setting. Live check on a hosted domain is the operator's |
| D1a | **Shippin sign-in rulings** (operator, 2026-11-15): nothing about Shippin is hardcoded (issuer, project and client are settings, shipped as the installer's defaults); the owner turns it off on `/admin` → Sign-in; the button carries a clear notice: *this gives you an account on Shippin.ai, to use on your site and to activate across the Shippin network suite of services*. Until Nomen takes Client ID Metadata Documents (S0), a hub joins Nomen with `hub connect-nomen` (the owner approves a code) or `install.sh --nomen` | D1 | the notice shown beside the button; off removes it; a hub with no Shippin settings shows no Shippin button | partial: notice, switch and `install.sh --nomen` landed. `connect-nomen` is unchanged. S0 has not |
| D1b | **OpenID sign-in held to the Go hub's checks** (agent-hub `085b588`, `server/internal/browserauth/login.go`, `service.go`; absorbed 2026-11-18). The hub reads the ID token's payload and leaves its signature to TLS on the direct token-endpoint response (`web/providers.rs:12-16`, `id_token_claims` at `:573`), where the Go hub verified RS256 against the issuer's JWKS. So pinning where the token comes from is the security precondition, not a nicety: for a `ProviderKind::Oidc` provider (Nomen), discovery's `authorization_endpoint` and `token_endpoint` must be on the issuer's own origin over https, or over loopback http exactly where `config/providers.rs:119-125` already allows it (the stand-in issuers in `identity/tests/providers.rs` run on `http://127.0.0.1`); Google's token host differs and stays allowed. The ID token's `azp` must equal the hub's client when `aud` names more than one audience, and must match whenever present; `iat` must lie between the sign-in's start less 30 s and now plus 30 s. The bearer `OidcVerifier` (`identity/auth.rs:358-388`) builds its client with no redirect policy, so its discovery and JWKS fetches follow redirects, and it checks `jwks_uri` only for an `https://` prefix (`:386`): it gets `redirect(Policy::none())` and a `jwks_uri` on the issuer's origin. The checks and `OidcVerifier` move into new files under `identity/`, since `web/providers.rs` (937) and `identity/auth.rs` (686) are at their ratchet. Depends on D1 | new `identity/tests/id_token.rs`: two audiences without `azp` refused; another client's `azp` refused; `iat` before the sign-in refused; a Nomen discovery naming a token endpoint on another origin refused, Google's accepted, a loopback stand-in still accepted; `OidcVerifier` discovery answering 302 refused; a `jwks_uri` on another origin refused | not started |
| D2 | Machine connect as Desktop Commander's: one line per OS, no sudo, installs for the user and starts with the computer; the machine shows a code, the person approves it in the browser they are signed in with (device grant), and the AI says the machine is online | e2e on Linux and Windows CI: line → code → approve → `machines` online → `run echo ok` | in progress, increment 313 (notes below): built and unit-tested; the Linux e2e (`first_connect_browser.py --machine join`) and the Windows leg are CI's to prove |
| D2b | **The link's own files and fetches** (agent-hub `3ca781f`, `bridge/config/enrollment.go`, `bridge/hubclient/transport.go`; absorbed 2026-11-18). Already met in Rust: the hub URL rule (`runtime/link/src/state.rs:56-82`: https, plain http only on loopback, no userinfo, query or fragment), the link's WebSocket follows no redirect, the private state directory and `device.key` on both OSes (`state.rs:85-138`, `:210-259`), and a device key that is a signature bound to the hub's URL, not a bearer token (`platform/contracts/src/lib.rs:482-484`), so Go's G-31 is closed on the machine side. Left: `link.json` is written with `std::fs::write` (`state.rs:150-153`); it becomes a temporary file in the state directory, fsynced, renamed over, then the directory fsynced. The updater's reqwest client keeps the default redirect policy (`runtime/link/src/update/mod.rs`) although the hub serves `/dist` itself (`machines/downloads.rs:1-6`): it follows none. A refusal never echoes an upstream body. Two deliberate departures from Go's `ValidateURL` stay: `localhost` is allowed for plain http (the browser tests use it as a secure context, `tests/app_browser.py:115`) and a hub URL may carry a path (`state.rs:284-287`). Depends on D2 | link tests: a write interrupted before the rename leaves the old `link.json`; a `/dist/SHA256SUMS` that answers 302 fails the update with nothing written under `updates/`; a refusal's text carries no upstream body | not started |
| D3 | Tool parity: search sessions, interactive processes and sessions, process list and kill, `edit_block` by range and fuzzy, `write_pdf`, reading PDF/Excel/DOCX, settings get/set, recent tool calls; each with the machine's grants deciding what runs | one test per tool against a real broker; the tool list compared to teardown §1.3 in a test | in progress: `list_directory` paging by cursor, lossy-name marking and the read's file `identity` (from `agent/g3-file-read-queries`, increment 165); interactive processes in the broker on Linux (pseudo-terminal and pipe, ownership by account, take-over, the keyboard lease; from `wip/pty-unix-uncommitted`, increment 166); their MCP tools on the local adapter and the hub (`operation_input`, `operation_resize`, and the hub's `operation_list` now that lists are filtered by caller), with each transport naming the caller and the link refusing a hub that claims any but its own accounts (increment 167); on Windows, a pseudo-console (ConPTY) of the operation's own or a pipe, the root created on the console by hand (no stable `std` attribute list), owned by the Job Object as every root is (increment 168); search sessions (`search_start`, `search_read`, `search_stop`, `search_list`), prompt detection (`interactive.awaiting_input`, `operation_wait` answers on it), `set_config_value` answering every Desktop Commander key with `next`, and recent tool calls with `since` and redacted arguments and output, each tested against a real broker (increment 312); still open: `edit_block` by range and fuzzy, `write_pdf`, PDF/Excel/DOCX reading, and the tool list compared to teardown section 1.3 in a test |
| D4 | Local mode as Desktop Commander's: one line adds Devagotchi to Claude Code, Codex, Claude Desktop, Cursor on the same computer | a test per client config writer | not started |
| D5 | Listing in Claude's and ChatGPT's connector directories: everything their submission asks for is in place (docs, privacy, support URLs exist since #183) | the submission checklist, filled | not started |
| D6 | **The hub's private files are private on Windows too** (agent-hub `docs/windows-private-storage-next-packet.md`, gate 1, at `adca8b7`; absorbed 2026-11-18). The hub has two `write_private` copies and neither sets a Windows DACL: `notify/push/mod.rs:275-293` (off Unix a plain `std::fs::write`; used for `settings.key` through `identity/sealed.rs:32-44` and for `vapid.pk8`) and a second one in `identity/connect/mod.rs:244-265` (mode only under `cfg(unix)`, no directory fsync), which writes the Nomen API key, the config and its backup (`:188`, `:222-223`). One shared private-file module replaces both: files created with the owner-only DACL helpers the link already uses (`platform/ipc/src/windows/security.rs:332`, `:344`, `:368`, `:396`) before a byte is written; connect's atomic replace keeps its temporary file, fsync and rename and adds the directory fsync. Every existing key is opened once and checked on that handle before use, on both OSes, as `runtime/link/src/state.rs:210-259` does: `settings.key` (`sealed.rs:34`), `vapid.pk8` (`notify/push/mod.rs:118`), the session key (`web/sessions.rs:67`) and every `read_private` caller (`identity/auth.rs:302-318`, which checks nothing off Unix). New code goes in a new file: `identity/auth.rs` is at its ratchet and `notify/push/mod.rs` is 477 lines | Windows CI (`ci.yml:46` matrix): a key created private; an Everyone-readable key refused at start; a reparse point refused. Unix: an existing 0644 `settings.key`, `vapid.pk8` or session key refused at start | not started |
| D7 | **Access that ends, enforced** (agent-hub `access` and `3ca781f` `bridge/runner/grant.go`: deny once a refresh fails after expiry, the grant version must match exactly; absorbed 2026-11-18). AgenticFF already has standing approvals that a person grants, that expire (at most `MAX_STANDING_DAYS`, 90, `agenticff/src/approval.rs:33`), that are revocable and kept on the board's chain (`approval.rs:41-75`), but they are advisory: "the hub does not check commands against approvals" (`approval.rs:21-22`). Machine grants are static config (`machines/link/presence.rs:29-31`). Extend the standing type into an enforced grant rather than a second grant model: one agent seat, one capability, one machine, a bounded time the person may narrow before approving. The hub checks it on every routed call; the link caches nothing (`runtime/link/src/session/mod.rs`), so Go's cache-outage rule becomes: a check that cannot be made refuses, never reuses an earlier answer. Expiry, revoke or narrowing refuses the next call and cancels that seat's running operations on that machine. Config grants stay for the owner's own setup. The store change lands first as a PR in `devagotchi/agenthub` (its own migrations). Depends on D3 | hub tests on Postgres: a granted call runs; after expiry it is refused; revoke during `operation_wait` cancels the operation within 2 s; a narrowed grant refuses the wider call; a revoked AI connection's in-flight `board_wait` ends; a check whose store is down refuses | not started |
| D8 | **One install line for everyone** (operator, 2026-12-01: production grade for non-technical users): our installers (`deploy/linux/install-devagotchi.sh`, `deploy/windows/install-devagotchi.ps1`) published as release assets with `SHA256SUMS`; the README, the hub's docs pages and `apps/website` give one line per OS pointing at them, which installs, starts with the computer and runs setup; cargo-dist's own shell and PowerShell installers retired so there is one way in; fonts embedded (documents DOC1c) | D2, documents DOC1c | `install-check.yml` installs from the release's one-liners on Linux and Windows and a PDF renders; the README's lines are the ones tested | built on `increment-333/fonts-embedded-one-install` (local commit, not pushed; with documents DOC1c): the lines are `curl -fsSL https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.sh | sh` and `irm https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.ps1 | iex` (README, `llms.txt`, the hub's `docs.md` and `llms.md`, `apps/website`'s connect page). `dist-workspace.toml` `installers = []`; release.yml's hand-added `custom-release-installers` job runs `scripts/stage-downloads.sh --release`, which stamps each installer with the build's version (`RELEASE=''`, `$Release = ''`) and writes `SHA256SUMS` over every archive and both installers, uploaded as `artifacts-build-installers`: install-check tests them and `host` publishes them (it now needs that job). With no arguments a release's copy installs its own release for the user, fetches this machine's archive from that release and checks it against `SHA256SUMS`, starts the broker now and with the computer (Linux: systemd user units; Windows: `-Autostart`), and runs `devagotchi setup` (not finding a client is said, not fatal). Linux: run as `curl … | sh`, the script's first part is POSIX sh: under dash, or read from a pipe, it fetches its release's own copy, checks it against `SHA256SUMS` and runs it with bash (checked on this machine with dash and bash from a pipe, a tampered copy refused, an unstamped copy refused). `--version` without `--artifact-dir`, on either OS, now checks `SHA256SUMS` instead of the per-archive `.sha256` (releases before this one have no `SHA256SUMS`). `tests/install_check.py` runs the README's exact lines from bash and sh, and from Windows PowerShell and PowerShell 7 (`irm | iex` is PowerShell only: no Command Prompt or Git Bash line any more), with `DEVAGOTCHI_DOWNLOAD_URL` at the run's own files on 127.0.0.1, and a release with its archives gone fails the line before setup. Only a tag proves the published lines themselves (the github.com addresses, `releases/latest`, the stamped version's download path) and that dist with `installers = []` still builds its global job; install-check itself runs on main and tags, in CI only |
| E1 | Passkeys after the first connection: no passkey anywhere before a machine is online (landing copy, claim, sign-in); the account page offers one after | `live_check.py` and `first_connect_browser.py` assert no "passkey" before the machine is online | not started |
| E2 | Then the expansions in their own plans: phone (push exists), AgenticFF features, provenance (`self-hosted-and-provenance.md` P1-P4), connections | per plan | not started |
| K1 | The optional cache ([ADR 0004](../../engine/decisions/0004-optional-cache-dragonfly.md)): `cache.url` / `DEVAGOTCHI_HUB_CACHE_URL` (Redis protocol, Dragonfly recommended), off by default; the `/admin` card with Check; `/healthz` shows it; rate limits shared through it when set, in-process when not; an opt-in Dragonfly service in the compose stack | R3 | hub tests with and without a cache, the cache stopped mid-run (degraded, nothing wrong), compose with the profile | not started |
| H1 | **Ready, live, and stopping cleanly** (agent-hub `adca8b7`, the 2026-10-25 packaging work: `server/internal/health/ready.go`, `server/internal/lifecycle/http.go`; absorbed 2026-11-18). `/readyz` answers only `{"ok":bool}`, pings Postgres within 1 s, and turns false once shutdown starts. It must not reuse the `/healthz` report: `/healthz` is public and reports links, the identity provider, mail, the export and the sinks (`ops/health.rs:1-3`), while Go's `/readyz` deliberately exposed nothing but `ok`. `hub serve` drains on SIGTERM as well as Ctrl-C (today only `tokio::signal::ctrl_c`, `serve/mod.rs:346-348`, so `docker stop` and `systemctl stop` end the hub without a drain) for at most 5 s; a drain that times out exits non-zero; then the store closes; links get a close frame so machines reconnect at once. Compose's hub gets a healthcheck through a new `devagotchi hub ready` (the distroless image has no curl; compose has healthchecks only for Postgres and ClickHouse) and `stop_grace_period: 10s`; the Linux unit written by `deploy/linux/install-devagotchi.sh` gets `TimeoutStopSec=10`. Code in a new `serve/lifecycle.rs` (`serve/mod.rs` is 459 lines); the subcommand and its usage text keep `cli/mod.rs` (428) under 500 or go in a new file | hub tests: `/readyz` 503 with Postgres stopped and 200 after, its body only `ok`; a request in flight at SIGTERM completes; one past the grace is cut and the exit is non-zero; compose `docker stop` exits 0 within 10 s | not started |
| V1 | A release a solo developer installs from GitHub: tag the free edition once D2 passes (the operator tags), then a scheduled CI job installs the **latest release** (not `main`) with each installer and runs the install check against it | D2, the operator's tag | the scheduled job green on the release | not started. `v0.1.0` is re-cut at the release commit; the earlier tag is not the baseline. The operator tags. Ready for it (solo-release B6, local commit): `tests/first_connect.py` runs the whole solo journey from the README's one line on this build staged as a release (install, a client signing in and choosing its session, its end enforced, a machine added with `/add`, the Desktop Commander tools and documents, the token numbers) in CI's e2e job on Linux, Windows and macOS. The scheduled job this row asks for is that journey with the latest release's own files in place of the staged build: not built yet |

## D2 in detail: connecting a machine with no sudo (increment 313)

**The lines.** On a hub with its own accounts `machine_add` returns `linux`
`curl -fsSL <hub>/add/<name> | sh` and `windows` `irm <hub>/add/<name>.ps1 | iex`, plus
`approve` (`<hub>/device`) and `server` (the code's `curl -fsSL <hub>/join/<code> | sudo sh`).
`/add` and `/add.ps1` with no name use the machine's host name. The script carries the hub, the
name, the version and every checksum, as `/join/<code>`'s does (`machines/join/http.rs`), and
no secret. A hub without accounts (dev tokens) keeps the code in its lines.

**Linux, no sudo.** `install-devagotchi.sh --scope user` (the default without root) installs
into `~/.local/share/devagotchi` with `~/.local/bin/devagotchi`, and runs the broker and the
link as the user's `systemd --user` units; it turns lingering on with
`loginctl enable-linger --no-ask-password` where polkit lets a user do that without root,
and otherwise says the services start at the user's login and how an administrator turns it
on once. With no user manager (containers, WSL without systemd) both run in the background
and the installer says they do not start with the computer. Updates the hub asks for are
applied by the user's own `devagotchi-update.path`. `--scope system` (the default as root) is
the server install as before. `/join/<code>` picks the scope by who runs it.

**Windows, no administrator.** Already per-user under `%LOCALAPPDATA%\Devagotchi`; it starts
at logon from the HKCU Run key, chosen over a per-user scheduled task because a task can need
elevation under some policies and the Run key never does. `-Connect` runs the approval.

**The approval: the device grant, the binding: the join code.** `devagotchi link connect`
asks `POST /join/device` with the name; the hub keeps a device grant in `oauth_devices` (client
`devagotchi-machine`, the new `machine` column, migration 0047), the machine prints the code
and `/device`, and polls `POST /join/device/token`. The person approves it on `/device` (the
page names the machine and the account), signed in. The poll then calls
`Hub::add_own_machine` for the approving account, and answers with the stored name and a
one-time join code, which the link spends in its hello like every machine. Why not a second
mechanism: the join code alone cannot show a code on the machine for a person to approve (it
is issued before the machine exists, to whoever holds the session), while the device grant
already has the store, the lifetimes, `slow_down`, the sign-in redirect and the page's origin
check; turning its approval into a join code keeps one way a key is bound. The grant never
becomes tokens (`/oauth/token` and `/oauth/device` refuse the machine client), so the machine
never holds a person's token.

**Tests.** Store: `identity/accounts/oauth/tests/device.rs` (a machine grant becomes its
approver, never tokens). HTTP: `identity/web/tests/machine_device.rs` (approve on `/device`,
the poll's code is live for the machine; a cancelled code joins nothing). Scripts:
`machines/join/tests.rs` (the `/add` scripts' contents, no code, no root; `sh -n` and a run
that stops before installing, on Unix). Link: `run/connect.rs` (waits, cancelled, refused
name, no redirect followed). e2e: `first_connect_browser.py` runs `machine_add`'s Linux line
as is with no sudo (CI `--machine join`), reads the code it prints, approves it in the
browser the person signed up in, and sees `machines` online; `workflow_browser.py` and
`compose_join.py` follow the new lines. Not run locally (Windows host, no Postgres or
Playwright here): the store and HTTP tests skip without Postgres, the Unix script tests and
every e2e run in CI only. Still open: a Windows CI leg of the `/add.ps1` line with a browser
approval, and `run echo ok` after approval (today's e2e checks that an unregistered OAuth
client is refused `run`, as before).

## Order, as of 2026-11-15

The operator, 2026-11-15: before the panel, the app has every feature properly built, on Postgres,
with Dragonfly optional. The order:

1. R2 (structure), then R4 (tenancy crate: what pooled cells run, [ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md)).
2. D1 to D5 and E1: Desktop Commander parity, with S0 when Nomen is ready. D1b, D2b, D6 and
   D7 (2026-11-18, from the Go hub's last branches) go with them: they close security gaps
   in sign-in, the link's files, the hub's keys on Windows, and access that never ends.
3. K1 (the optional cache) beside them; it touches no D item. H1 (ready, drain on SIGTERM)
   beside it, before the release a stranger installs (V1).
4. AgenticFF on its own ([agenticff-crate](../../agenticff/archive/agenticff-crate.md) A6 to A9), in the agenticff repository.
5. V1: the release solo developers install. Then the cloud lane ([cloud-edition](../../commercial/plans/cloud-edition.md)
   C2b, C2c, C8, C9).

## Release baseline (operator, 2026-11-17)

`v0.1.0` is re-cut at the release commit: the readiness work merged to `main`. That tag is
the first real release, and the baseline everything after extends. The operator re-cuts it.
This repository does not delete, move, or create the tag. `Cargo.toml` stays `0.1.0`. The
cloud repository's `core` pin moves to that commit. The earlier tag is not a baseline.

## Information needed from Jesse

1. **S0:** Nomen (`nomen-react-go`) gains Client ID Metadata Documents, and id.shippin.cloud
   runs that build. Say whether I make that change in the Nomen repository, and who deploys
   id.shippin.cloud.
2. **Mail for Forgot password (D1):** a Resend key entered on `/admin` → Mail, or SMTP.
3. **R1:** the new public repository `devagotchi/agenthub` is created by me with `gh repo create`
   once you say so here.
4. Google with the owner's own client stays optional: with Shippin on, Google works without it.

## Risks and approved decisions

- Approved by the operator's words above. Pre-release: the live test hub's machines, push
  subscriptions, audit rows and sessions are dropped at R3; machines join again.
- R2 moves most of the code; it lands as moves only, so a reviewer can check it with
  `git diff -M --stat` and the tests prove nothing changed.
- Historical: the test deployment used multi-tenancy. The operator's 2026-11-20 requirement
  is to test the self-hosted edition in Docker with one environment and its local users;
  [release readiness](../../deployment/archive/v0.1-release-readiness.md#self-hosted-baseline-2026-11-20) owns that acceptance.

## Verification receipts

R0 (increment 145, Windows 11, rustc 1.99.1, Postgres 18 in Docker, 2026-11-14):
`cargo test -p devagotchi-store --features testing` with `DEVAGOTCHI_TEST_POSTGRES_URL` set: 2
passed, including `every_table_in_the_hub_schema_carries_its_domain_prefix`. With
`connections` taken off `UNPREFIXED` it fails naming `connections`; restored, it passes.
`cargo test -p devagotchi --test layout`: 7 passed (`platform/store/src/lib.rs` 900 to 874,
its tests moved to `src/tests.rs`).

R3, increment 147 so far (Windows 11, Postgres 18 in Docker, 2026-11-15; PR #195 at
`69d1c7d`): `cargo test --no-fail-fast --features devagotchi-store/testing` with
`DEVAGOTCHI_TEST_POSTGRES_URL` set: 641 passed, 0 failed (hub 504, store 3, layout 7,
one_binary 7). `python tests/e2e.py` on a new database: E2E PASSED, 291 checks. Docker: the
compose stack first ran `ghcr.io/devagotchi/devagotchi:main` (`ca35ac0`); its hub container
was replaced by this branch's image on the same database and volume: migrations to 0029
applied; one row seeded in each of the five old-named tables came through under its new name,
no old name and no unprefixed table left, `api_key_tenant` and `machine_pushes_of` answer
(also as `devagotchi_hub`), row-level security forced; `/healthz` ok, `tenant_rls` true, audit
chain verifying on Postgres; the old hub's `*.sqlite3` files untouched since it stopped.

R1, increment 148 (Windows 11, Postgres 18 in Docker, 2026-11-15; PR #196): AgenticFF's
migrations have their own history (`_agenthub_migrations`); its tests on a database of its own
show only `board_*` tables, and its migration run again changes nothing. The crate copied alone
to an empty directory, with Devagotchi's crates by git, passes its 59 tests on Postgres. The
workspace with the submodule: `cargo test --no-fail-fast --features devagotchi-store/testing`
635 passed, 0 failed; e2e PASSED (291 checks). Docker: the compose stack's database, migrated
by the hub before the split (0014-0018 in the hub's history, a board with a ticket seeded),
opened by this build: AgenticFF history 1, the foreign key to `tenancy_tenants` gone, the
ticket there, 13 board tables with their policies and 5 append-only triggers, the hub's role
seeing the ticket only scoped to its tenant; `/healthz` ok.

## Delivery

Implementation: not started. Validation: not started. Push: not_verified.
PR: not_created. Main: not_verified.
**DELIVERY INCOMPLETE: NOT STARTED**
