---
status: superseded
category: agenticff
type: work-order
updated: 2026-12-25
superseded-by: .ai/poam.md
---

# Complete preserved-source absorption before the self-hosted prerelease

> **Order and layout replaced** by [the program](../../product/plans/program.md) (2026-11-25). This page keeps its detail and history.
>
> **The Go sources are not ported** (operator, 2026-12-04, holding [operator rules](../../operator-rules.md)
> 5 and 6): S1 to S4 are the Go agent-hub, which stays Go in its own repository; nothing on
> this page means re-authoring its packages or tests in Rust. AgenticFF is authored in Rust as
> its own design ([program](../../product/plans/program.md) §1). S5, Devagotchi's own Rust, is absorbed as before.

## Current delivery, 2026-11-23

PR280 merged into main `18d3ee2`; PR/main CI and security passed. Release 45053944830
passed all four platform builds, seven installer checks and both architecture image/join
journeys, then published the official GHCR image. The existing development hub runs its
pinned digest with the same volumes. Owner login, local users, AgenticFF navigation,
download checksums, phone layout and restart persistence passed. The superseded local
image and the merged integration branch were removed.

PR281 restored source workflow columns/task cards, completed work, state counts and
held-by-me filtering. It merged as main `5571260` with green PR/main CI/security and
matching trees. Its official image is deployed and restart-verified: four saved boards,
users, audit chains, mobile layout and download checksums passed; volumes were preserved
and the superseded image removed. The integration branch is deleted locally/remotely.

PR282 merged the audit request correlation parent as `d0c44ee`, pinning AgenticFF PR18
at `3acf12a`. All 18 PR checks and all main CI/security checks passed; reviewed/merged
trees match and both integration branches are deleted. Its official image was deployed
and restart-verified with existing event hashes intact, then replaced by PR283's image.

PR283 restored committed board updates and lease countdowns through the scoped wait,
preserving drafts/focus/filters and the static fallback, and clearing ended access.
Reviewed `955c06b` merged as `2a0b670` with identical trees; all PR/main CI and security
checks passed. Release 45115054529 passed all 18 active jobs. Its official image was
deployed and verified before/after restart: seven routes, all four persisted boards and
audit chains, live updates, local users, desktop/phone layouts and six download hashes.
The previous image and integration branch were removed. The canonical repositories were
clean with only main after delivery. Preserved sources remain intact and unclosed.

Current implementation: `increment-293/absorb-file-access`, from main `2a0b670`.
The [A04 file unit](../research/2026-11-21-absorption-a04-access.md#file-operations-increment-293) owns the
complete ordinary/batch/image/delete admission, native enforcement and retry flow.
Planning is grounded; implementation and validation are pending. No CI-triggering push
until the complete unit is authored and locally validated. Principal display names,
the board refresh-link copy, and all other S1-S5 gaps remain open.

## Earlier image follow-through record

PR279 merged reviewed `40ecd0c` into main `38d9ec6` with identical source trees and
AgenticFF `8bdac83`. All 17 PR/main CI jobs and both security runs passed. Both active
repositories had only main after that cleanup; the absorbed integration refs are deleted. S1-S5
remain open and their preserved refs remain intact.

Release run 45048691767 built all four platform archives and passed all seven installer
checks, but its ARM image join test attempted `run` with an unregistered OAuth client.
The expected current `not_granted` refusal stopped image publication. This is an
unconverted acceptance journey, not permission to restore unapproved execution.

Follow-through branch: `increment-289/compose-granted-join`. Objective: prove both Linux
and Docker one-line joins followed by explicit agent registration, credential binding,
human policy acknowledgment and independent grant approval, then actual commands and
Docker re-entry. Reuse the public HTTP/forms/MCP owners; no database seeding, new runtime
authority, skipped assertion or fabricated green release. Keep this within the existing
source absorption plan.

Execution and acceptance:

1. Test the requested self-hosted single-environment edition, replacing the old hosted
   signup assumption. Claim its owner through the real host CLI and local-password form.
   Allow the shared Person fixture to connect using that authenticated cookie and expose
   its existing OAuth client identifier. Register
   and bind it through the current agent form, acknowledge current risk versions through
   the human API, and request/approve a separate grant for each joined machine.
2. Assert unbound and unapproved execution refusal, agent self-approval refusal, current
   registered identity and successful execution after human approval. Wait only for machine
   presence; authorization failures must fail immediately rather than retry for a minute.
3. Preserve archive checksums, actual Linux install, Docker compose creation/re-entry,
   installed version, and container-update refusal. Always tear down disposable Docker
   test services on failure as well as success.
4. Exercise the new setup against isolated PostgreSQL, the actual merged release binary
   and enrolled native brokers. Run Python syntax, repository contracts and diff checks;
   runtime is unchanged, so do not rebuild its whole local suite for fixture edits.
5. Push after policy validation, green PR CI, merge under the operator's existing approval,
   verify main, delete the integration branch, and require actual image/join pipeline green.

The existing development hub has meanwhile been replaced in place with local packaging
of main `38d9ec6`'s GitHub-built release binary and all six checksum-verified downloads,
using the same pinned nonroot runtime base. It is not a published GHCR image. Owner login,
AgenticFF boards/agents, access, local-user management, hidden organization routes, phone
layout and restart persistence passed against that container. Existing volumes remain;
the old container/image, two disposable validation containers and eleven older unused
images were removed. Development credentials and runtime receipts remain private.

Fixture correction is authored. Isolated PostgreSQL and two actual enrolled native brokers
passed owner setup, OAuth binding, unregistered/unapproved refusal, agent self-approval
refusal, human approval and four successful commands. The initial probe caught incorrect
fixture assumptions about hosted ownership, refusal codes and the versioned request
projection; these were corrected using the existing public interfaces. Temporary databases
and processes are removed on every exit. Full installer/image validation remains required
in the release pipeline; the local probe does not claim to have run systemd installation.
The existing operator browser journey also passed against isolated PostgreSQL, covering
the shared Person fixture without an owner cookie. Workflow actionlint, Python syntax,
repository AI contracts and patch checks passed. Publication remains pending. Completion of
this delivery does not close preserved S1 or certify the full self-hosted prerelease.

Operator instruction, reconciled 2026-11-21: **plan every remaining source first; then
fully author, validate, merge and delete S1 before implementing S2, and repeat oldest
first.** No CI-triggering pushes while the current source is knowingly incomplete.
Do not disable checks, weaken assertions, or replace implementation with plans. This
supersedes both the tiny-milestone PR schedule and the earlier all-five-before-CI schedule.

Publication correction, 2026-11-22: the operator explicitly directs publishing the code
and maintaining a clear roadmap toward green main. Root `30ede40` is already on GitHub,
and AgenticFF `0eb461e` has now been published and verified by fresh recursive clone.
Standalone dependency pin `ac9c7ff` is published in [AgenticFF PR17](https://github.com/devagotchi/agenthub/pull/17),
with 163 PostgreSQL tests passing outside parent path patches. PR17 merged at `8bdac83`
after green PR CI; main CI passed and its local/remote integration branches were deleted.
The parent full workspace now passes 1,199 tests with PostgreSQL required and ClickHouse,
plus Windows process/protocol, build, dependency and generated-contract checks. Root PR279 publishes
the parent integration and corrections at `1bbb084` with the exact merged gitlink; platform CI corrections
are tracked below and green PR CI remains required. The earlier instruction above to hold
all publication until S1 closure must not leave an unreproducible remote branch or hide
implemented code locally. This changes publication scheduling; it does not authorize a
false S1 closure, deleting unabsorbed source or weakening checks. Source completion remains
oldest-first. The [public roadmap](../../product/plans/implementation-and-release-plan.md#current-integration-status-2026-11-22)
tracks implementation/publication/merge independently.

This is the active absorption plan. [The packet instructions](../research/2026-11-20-absorption-implementation.md)
and [the exact source inventory](../research/2026-12-04-preserved-source-inventory.md) are part of it. The existing
[release plan](../../product/plans/implementation-and-release-plan.md) still owns product
architecture; this document owns completion of the preserved source queue.

The [branch execution detail](../research/2026-11-21-absorption-branch-execution.md) reconciles current code,
later-source deltas, source-specific acceptance and the two-repository publication order.

## Outcome and boundaries

One public self-hosted/indie prerelease, with AgenticFF visibly usable from the browser,
MCP and CLI, running in Docker with PostgreSQL and one environment containing its owner
and users. Commercial hosting and its free tier come afterward; no customer-tenant signup
or organization management is added to the self-hosted UI. Keep existing development
accounts and data. Development credentials stay in private deployment state, never in
commits, example defaults, images, tests that publish artifacts, or release notes.

Retain the approved Rust binary and existing domain owners. Absorption means carrying the
source's behavior into the product and proving it. A copied archive, an ancestry-only merge,
a retired document, a future milestone, or an empty branch list is not that proof. Do not
write a second scheduler, board store, credential system or parallel Go production service.

Hosted account, coordination, board and configuration data stay in PostgreSQL. ClickHouse
is analytics. Keep a narrowly justified machine-local journal/offline queue where required
by ADR0002; audit each SQLite use and document its concrete purpose. No hosted fallback.

## Verified starting point

- Root `main`: `4b01ac949999dc1c962c855aa38d911122caaa08`, PR278. Shared workflow
  browser behavior passed native and official-image Docker/restart acceptance.
- AgenticFF `main`: `8a6db52f774a65e984ddf7aa26d6a7a4aa303c56`, PR16. PR and main
  PostgreSQL CI passed; reviewed and merged trees matched; its feature branch was deleted.
  This includes PR15's cross-board principal limit. The parent gitlink is not adopted yet.
- Prior root deliveries include board/task creation and dependencies, search, board history,
  owner activity, local users, versioned board settings and shared workflows. Reuse their
  code and receipts; do not rebuild them merely because old planning rows say pending.
- Latest prerequisite validation: 921 workspace tests with PostgreSQL required, final build,
  Windows process E2E, protocol/contracts/AI/layout/fmt passed. This proves that prerequisite,
  **not** the unimplemented source gaps or the final prerelease.
- Historical branches below remain intact and incomplete. Current local root work began
  as `increment-288/registered-api-key-agents`, now renamed locally to
  `increment-288/absorb-october-baseline`; reuse it for S1, with no separate profile-only
  PR. Local A01-A03 authoring now includes profiles/policy, receipts, CLI retries and task
  HTTP adapters (root `ed92ea9`, AgenticFF `7588df2`); their review ledgers record focused
  evidence. None of these checkpoints is a delivered source closure.

## Fixed source queue

Counts are Git-object inventory, not implementation progress. Renames are recorded as
delete/add so no removed path disappears from review. S1 is the complete tree; later rows
are only the delta from the preceding source. S5 is the preserved commit's own delta.

| Order | Source/ref | Exact commit | Commits | Files to account for |
|---|---|---|---:|---:|
| S1 | Go `origin/box-snapshot/2026-10-18` | `46419c697964016eb547c60416a8f2f5e854a95f` | 91 | 737 |
| S2 | Go `master` | `ca626db10456b8597704032e80944b359b892312` | 2 | 17 |
| S3 | Go `feat/devspace-bridge-contract` | `97172d9a3388afb6c8800b4b28d1ecb3487b4eab` | 5 | 79 |
| S4 | Go `preserve/packaging-2026-10-25` | `adca8b75ffb715a137d94166bf2677f13e5da5ab` | 1 | 32 |
| S5 | Rust `preserve/nov6-uncommitted` | `c936f7f5f4d46032a222cfc0431defb373d5ddb5` | 1 | 42 |

The manifests cover **100 commits and 907 file-change records**. Each record has its blob
hash, packet assignment, target/evidence slots and an explicit unverified state. The surface
inventories list literal routes/tools, exported Go functions and Go test names. Dynamic
registrations must also be expanded from their source lists; the extracted list is not a
claim that every route or generated tool was found automatically.

## Authoring order and dependencies

These are accounting packets, **not separate PR/CI cycles**. The [reconciled code plan](../research/2026-11-20-absorption-implementation.md#code-plan-reconciled-on-2026-11-21)
groups them into complete authoring batches with concrete owners, contracts and acceptance.
Finish each batch before its check; A05 catalogs precede the A04 grant consumers within
one batch, and A08 integration follows all event producers. Existing equivalents need
source-specific verification and a receipt, not a rewrite.

| Order | Packet | Complete work unit | Depends on |
|---:|---|---|---|
| 1 | A00 | Complete source/commit accounting, requirements and approved replacement decisions | none |
| 2 | A01 | Close task, workflow, settings, presets and original board edge-case parity | A00 |
| 3 | A02 | Credential-bound agents, human linkage, roster, kinds, roles and board policy | A01 |
| 4 | A03 | Mutation replay, REST/protocol/stream and CLI/MCP parity | A02 |
| 5 | A05 | Versioned catalogs, schemas and seeded configuration | A03 |
| 6 | A04 | Enforced machine grants, sandbox scope, change review and policy decisions | A02, A03, A05 |
| 7 | A06 | Provider rows/models, subscriptions, role routing and write-only secrets | A02, A05 |
| 8 | A07 | Editable/versioned/signed guides, updates and real run steps | A04, A05, A06 |
| 9 | A09 | Remaining original file/document/process tool behavior | A04 |
| 10 | A10 | Original GUI sessions/capture/input and their authorization | A04, A09 |
| 11 | A08 | Action feed, category retention, archives and verification | A03-A10 |
| 12 | A11 | Finish all corresponding user journeys and failure states | A01-A10 |
| 13 | A12 | Baseline packaging, configuration, docs and release integration | A01-A11 |
| 14 | B01 | S2's 17-path documentation/ignore/packaging delta | S1 merged and closed |
| 15 | C01 | S3's 79-path enrollment/auth/connectivity/security delta | S2 merged and closed |
| 16 | D01 | S4's 32-path packaging/readiness/shutdown delta | S3 merged and closed |
| 17 | E01 | S5's 42-path capabilities/provenance/retry/file/Windows delta | S4 merged and closed |
| each source | R01 | Applicable validation, green merge, main verification and deletion | current source authored |
| final | R01 | Combined fresh/existing-data Docker and prerelease acceptance | S1-S5 merged and closed |

No new commercial features, branding redesign, generic architecture cleanup, framework
migration, or speculative roadmap work is added to these packets. Source-backed missing
behavior is in scope. If a file's implemented behavior contradicts a historical roadmap
deferral, keep that behavior in this absorption queue; do not silently erase it as deferred.
A genuinely unresolved authority/privacy conflict remains open in A00, with code/source
evidence; it cannot be marked absorbed by an executor's guess.

## Git and CI procedure

1. Preserve original dirty checkouts. Record source SHA/tree and all live refs before work;
   inspect any additional newly discovered refs and append them chronologically. Do not
   overwrite the preserved working tree or force-update source refs.
2. Reuse the current local branch for S1. AgenticFF library changes belong on one matching
   local submodule branch; parent changes use its local gitlink. Small local commits are
   allowed. Each commit says source SHA/paths and packet ID. No pushes, PR creation or CI
   dispatch during authoring; no independent PR for a query, index or form component.
3. At a source boundary, record the completed commit and tree for BOTH repositories in
   the ledger. Complete steps4-7 for this source before authoring the next source's delta.
   Do not create parallel checkpoint/child branches. Source ordering is S1 through S5.
4. `authored` requires domain implementation, migration, every applicable surface, error
   handling, tests/probes and documentation actually present. TODOs, a route without an
   implementation, unsupported placeholders for supported source behavior, or a future
   milestone fail this state. It is distinct from `validated` and `merged`.
5. **Once the current source is fully authored**, run its applicable integration validation.
   Resolve failures locally. Do not push a known failing tree to outsource debugging to CI.
6. Publish the oldest ready source. Follow the exact dependency-pinning sequence in the
   branch execution detail: standalone AgenticFF cannot rely on root workspace patches.
   Merge the green library PR, verify its tree on main, and update the parent gitlink
   to the merged commit. Publish the parent source checkpoint, wait for all required checks,
   fix genuine failures, merge with the exact reviewed head, verify remote main and main CI.
7. Delete only that completed integration branch, verifying its current remote head first.
   Original historical refs are eligible only after their entire file/behavior/commit ledger
   is closed and their source history has a durable archive/tag or Git bundle. This preserves
   provenance through cross-repository ports without pretending ancestry alone proves parity.
8. Start the next planned source delta from verified main, using one sequential integration
   branch. Implement its complete plan, inspect conflicts against both source contracts,
   validate, merge and delete by the same procedure. Preserve recorded source history.
   Do not use blind `ours`/`theirs`, blanket squash-away conflict resolution, or force pushes
   to main. Keep any original ref carrying unique unverified work.
9. Finish with a fresh local and remote ref inventory for both canonical repos and every
   preserved source checkout. Account for every feature ref; distinguish archival tags from
   active development branches. Main is the sole active delivery branch when done.

This batches authoring without removing verification. Existing CI workflows/protections
remain enabled. Normal status reads are allowed; manual workflow dispatches and pushes that
start them are held until step5. No new CI was started while authoring this plan.

## Local checks while writing; full checks after authoring

During implementation, run the smallest relevant compile/test or direct probe after a
coherent behavior change. PostgreSQL tests use isolated disposable data with the required
flag, never the development database. Do not repeatedly rebuild/test the entire workspace
after an index, helper or copy change. Do not modify source files during a running suite.

After current-source authoring (runtime sources): build its final binaries; run the default workspace suite with real
PostgreSQL required, the dependency audit, contract generation, layout/fmt/AI checks and
Windows process/MCP probes. Run the native browser journeys in the packet instructions.
Use outside-checkout scratch on D:. Do not run the target executable while Cargo replaces
it. Keep failed logs; never turn a missing service into a passing skip.

Platform-specific Linux IPC, sandbox, GUI, macOS/ARM and ClickHouse checks run in their
actual supported environments when CI resumes. A Windows pass is not their proof. After a
failure, rerun the failing/affected checks; repeat broad validation only when the change
invalidates its evidence. One successful full run on the final authored tree is the baseline.

Exact existing entry points (run from repo root, adapted to the native OS):

```text
cargo build --locked --bins
cargo test --locked --workspace -- --test-threads=4
cargo deny --all-features check
cargo fmt --all --check
node scripts/generate-contracts.cjs --check
target/debug/devagotchi.exe ai check
py -3.11 tests/e2e.py --bin-dir target/debug
py -3.11 tests/mcp_protocol.py --devagotchi ABSOLUTE_EXE --socket ABSOLUTE_UNUSED_PATH
```

Set `DEVAGOTCHI_TEST_POSTGRES_URL`, `DEVAGOTCHI_TEST_REQUIRE_POSTGRES=1`, and a separate
empty `DEVAGOTCHI_HUB_STORAGE_URL` for the E2E harness. Add the new source-specific probes
as each packet is implemented; do not claim these existing commands cover missing tests.
Linux additionally runs `tests/security_boundary.py`, `tests/mcp_smoke.py`, the source
grant/sandbox/GUI probes and deployment tests. Existing CI is the platform matrix authority.

## Docker and prerelease acceptance

After the integrated source commits are green on main, build/use the official image for
that exact SHA, verify its OCI revision, and pin the digest. Update only the development
hub service and its intended configuration; preserve PostgreSQL volumes and existing users.
Also test a separate fresh install so preserved development data cannot hide bootstrap gaps.

The owner and an ordinary user must complete these real browser journeys at 390 and1280
pixels: sign in; create/manage a board and tasks/dependencies; register/connect an agent;
observe/limit its real work; edit workflow and policy; approve/revoke machine access; inspect
actions/history/archives; manage provider/subscription and run a guide. Source-supported GUI
and document operations must run, not just render controls. Restart the hub and verify
accounts, settings, bindings, grants, tasks and audit continuity. Revoke a credential and
confirm an existing session cannot continue. No organization UI in this edition.

Prepare release notes against actual code, installation/update/recovery instructions,
supported-platform matrix, license notices, artifact checksums and unresolved limitations.
Never label a missing absorbed capability as a harmless limitation to pass closure. Keep
stage `alpha`/prerelease. Do not move an existing public tag or claim production readiness
as a side effect of this consolidation; release publication follows the repository's
existing release procedure after these results are concrete.

## Completion ledger and stop conditions

Every manifest row must end in one of: `implemented` (targets + acceptance evidence + merged
commit), `equivalent` (existing targets + source-specific evidence), `superseded_in_source`
(the exact later source change and its verified replacement), or `archival` (non-runtime
evidence/build output/license material preserved with a reason and immutable source ref).
`unverified`, `planned`, `deferred`, `partial`, missing targets and missing evidence all keep
the branch open. A runtime capability cannot be categorized archival to evade implementation.

Each source receipt records original SHA/tree, file and commit coverage, implementation
heads, tested heads, check URLs/results, merged SHAs, deployed image where relevant and
deleted refs. A source is closed only after its receipt has no open runtime or requirement
row. Raw credentials/logs/screenshots stay private; public receipts contain only safe facts.

Plan: all five source inventories and target execution batches are maintained above.
Implementation: A01-A05 and access runtime work are partially authored; complete source
absorption remains unfinished. Validation: full local 1,199-test integration receipt is
published; PR279 platform/browser corrections and the real self-hosted flow are in progress.
Push/PR: root corrections `1bbb084` are published in PR279; AgenticFF PR17 is merged at `8bdac83` with
its main CI green and integration branches deleted. Root main is still `4b01ac9`.
Continue complete corrections in PR279, merge on green, then complete S1 before S2.
Historical source refs remain preserved until their complete-source acceptance passes.

**DELIVERY INCOMPLETE: FULL SOURCE ABSORPTION IS NOT YET IMPLEMENTED OR MERGED.**

## PR279 integration corrections (2026-11-22)

Candidate `4cbd92c` is published as https://github.com/devagotchi/devagotchi/pull/279.
Its first platform run exposed integration gaps; no failed gate is waived:

1. Remote IPC fixture: create a fresh state leaf through `StateGuard` so native 0700/ACL
   creation is exercised. A temporary parent is not proof of private Unix permissions.
2. Windows backpressure fixture: retain the actual 2MiB native pipe write and expired
   queue checks, but have the child report padding/forbidden-marker observations instead
   of echoing 2MiB through durable output storage. Keep the 30-second deadline and terminal
   success assertion, with useful terminal-state diagnostics. Both original and proposed
   flush implementations passed locally under nextest; the speculative runtime change was
   removed. Platform CI must verify the bounded-output fixture.
3. Browser onboarding: unbound OAuth is no machine permission. Keep grant enforcement.
   Update the self-hosted phone/app journey to claim its owner, register/bind the OAuth
   agent, acknowledge actual unsandboxed risks, request access and approve through the
   owner page before real execution. Preserve machine/job/output, board and phone UI
   assertions. Older hosted signup/workflow probes explicitly prove their unregistered
   client cannot run; denied commands must not advance analytics operation counts.
   This is an intentional authorization change, not a simulated successful command.

4. Granted link observations/control must update the same recent-job projection as starts.
   The real phone journey found completed commands stuck at accepted; retain its succeeded
   assertion and add exact command/state/exit checks to the existing granted MCP run test.

Validate native IPC/control/pipe tests on Windows, actual self-hosted browser execution
with PostgreSQL, the affected hosted browser refusal/analytics journeys, and Linux/platform
CI. Batch the complete corrections into the current PR after all remaining initial jobs
have reported, then review and merge the exact green candidate. AgenticFF PR17 is already
merged and green; the root remains unmerged until this acceptance passes.

### Correction validation receipt

The correction batch keeps native authorization and deadlines unchanged. The Windows
backpressure fixture reports what its child actually consumed without persisting 2MiB of
irrelevant output. Native IPC fixtures let `StateGuard` create a private leaf beneath a
canonical parent (including macOS's `/private` path).

- Default workspace `cargo nextest run --locked --no-fail-fast --test-threads 4`:
  **1,199 passed, zero skipped**, PostgreSQL required and ClickHouse configured.
- Focused native remote/IPC/control: 19 passed on Windows and 19 on Linux. The granted
  MCP run regression also verifies recent-job command, succeeded state and exit code.
- Linux security boundary: all 16 passed under a privileged fixture runner, including
  foreign-owner and distinct-UID checks. Relative PATH resolution still checks the grant;
  relative cwd still checks workspace confinement; the public maximum deadline is one day.
- Linux MCP protocol and all eight process smoke checks passed. Smoke catalog validation
  shares the protocol probe's explicit 27-tool schemas; restart readiness uses byte offsets
  consistently when earlier logs contain Unicode.
- Actual PostgreSQL browser journeys passed: analytics, workflow and first-connect
  refusal; self-hosted owner/password, OAuth profile binding, risk acknowledgment,
  owner approval, real command/output, succeeded job, ticket edits, canonical agent inbox,
  mobile approvals, preferences, Pixel login and offline reload. The longer registered
  principal exposed approval metadata overflow; the page now wraps it at phone width.
  Local workflow/first-connect used their native link mode; CI retains installer join mode.
- Linux and Windows process E2E passed, with no SQLite in hosted state. Linux also
  passed the promotion dry-run; that Linux deployment script is not run on Windows.
- Dependency advisories/bans/licenses/sources, generated contracts, formatting, Python
  syntax and repository AI contracts passed. Source Git objects still verify: all 100
  commits and 907 file-change records remain open; this receipt does not close any source.

Root PR279 still requires green platform CI on the pushed correction commit, authorized
merge, actual-main verification and Docker acceptance. No preserved source ref is deleted.

### Remaining correction batch after 1bbb084

CI passed the corrected self-hosted browser journey and exposed two later failures.
The organization comment receipt incorrectly looks for an account inside the board's
organization tenant. Preserve RLS: the board directory will carry its owner/project,
recheck the existing effective project role inside the board transaction, and ask a
restricted database function only whether the cross-tenant account is still live.
Registered agents remain bound to their own environment. Prove successful keyed comments,
replay, viewer/removal refusal and disabled-account refusal without changing tenant scope.

Windows ARM still exposes an EOF hang after a timed-out blocking pipe write. Inspect the
Tokio Windows blocking writer and reproduce close while its write is outstanding; retain
the real buffer saturation, expiry refusal, forbidden-marker and terminal-success checks.
Do not lengthen authority or skip the platform test. Publish both complete fixes together
once focused acceptance and the applicable local suite pass, then merge PR279 on green.

Focused acceptance for this remaining correction batch: restricted-role PostgreSQL
checks pass for current member access, private-project refusal, viewer refusal and
account disablement, while proving the board transaction never changes tenant scope.
The actual organization browser journey passes with one comment after a keyed retry
and refusal of that same retry after demotion. Real MCP SDK and Codex CLI OAuth flows
pass for the owner and hosted account, including refresh and revocation. The native
Windows backpressure/expiry/EOF regression passes 20 consecutive stress iterations.
Tokio's Windows writer owns an outstanding blocking write after cancellation; pipe
close now flushes that work before dropping stdin, within the close request's existing
permit deadline. No timeout or authority lifetime is increased.

The full workspace and process acceptance run is recorded with the final PR update;
these focused receipts alone are not green platform CI or source closure.

Final local receipt for this correction batch: the full 1,200-test workspace run
finished with 1,199 passed, zero skipped, and one failure: the new migration was
written with CRLF. Normalize this unpublished migration to LF before publication.
After normalization and rebuild, its embedded-byte guard and all three affected
PostgreSQL directory/organization tests pass (4/4). This is a corrected failure,
not an ignored test or a claimed second full-suite run. Linux and Windows builds
and process E2E passed; Linux security (16/16), protocol, smoke, real-client OAuth,
organization browser, 20 Windows pipe stress iterations, dependency and generated
contract checks passed. Required CI must still pass the full candidate before merge.

### Windows native fixture follow-through after 10fce73

The organization/browser, real clients, Linux and PostgreSQL gates pass in CI.
Windows still blocks while acknowledging close: flushing exposes the still-pending
pipe write as input_blocked instead of falsely acknowledging EOF and waiting until
operation expiry. Local stress alone did not reproduce the hosted runner behavior.
Keep the runtime close contract and existing authority deadlines. Make the Windows
fixture consume the actual byte stream via OpenStandardInput, use canonical paths
and direct filesystem existence checks for its read gate, and include child phase/
stderr evidence in any close/settlement failure. Retain the real 2MiB saturation,
500ms permit, 650ms closed gate, forbidden queued marker and successful EOF/exit.
Validate native tests locally and the actual platform job before claiming closure.

Follow-through local receipt: all 134 Windows machine-engine tests pass with zero
skips; all five remote-control tests pass in each of 20 stress iterations (100 cases);
all 15 selected Linux native remote tests pass. Only the native fixture and delivery
status documents change in this follow-through; production code remains 10fce73.
The actual Windows CI result remains required and is not inferred from local stress.
