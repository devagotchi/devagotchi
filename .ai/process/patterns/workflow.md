# DG-DELIVERY-1: plan, implement, verify, deliver

## Plan in the category, then change the code

Work comes from the [work order](../../poam.md): its active sprint, one item at a time. Its plan
lives in the category of the code it changes (`.ai/<category>/plans/`; the categories and their
code are [taxonomy.toml](../../taxonomy.toml)'s, [ADR 0025](../decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md)
as amended 2026-12-23): read the category card first, extend the plan that is there, and start
a new one only when none covers the item, from [the template](plan-template.md). A plan has measurable objectives,
milestones with their evidence, non-goals and its decisions; it links the architecture
documents rather than restating them. A lasting decision becomes a numbered record in
its category's `decisions/`, numbered from the file on main when it is committed.

**Parallel agents.** Each agent takes one item and works in its own worktree, writing only in
that item's code and its category: the plan's progress and decision log, and a new decision record
when one is made. Two agents never edit one plan. The integrating agent folds each worktree's
commits onto `main` after the gates below pass on the combination, then the plan's status, the
cards (`bebop map`) and the work-order line change in the same commit as the code. A finished plan
moves to its category's `archive/`.

## Operator policy

Trunk-based (the operator, 2026-12-16; root `AGENTS.md`): validated work is committed and
pushed to `main` the same day; no branch or pull request unless the operator asks for one. `devagotchi ai policy show` reads effective per-checkout
operator configuration. `policy set` records local changes and their acknowledgment.
An advanced operator explicitly acknowledges consequences; do not infer knowledge,
identity, age or competence from conversation, model choice or paid subscription.
Expose fundamental choices plainly; advanced capabilities are opt-in, not a judgement
that less technical people may not use the product.

`policy check --action push|merge` evaluates the local permission with explicit
`--validated` and `--approved` attestations. It does not execute Git, verify test
receipts or authenticate the person holding the terminal. The agent must establish
the evidence and actual approval; flags cannot manufacture either.
Agents must run this gate before any push or merge, supplying attestations only after
the corresponding checks/approval actually exist.
Use protected branches/required review/checks on GitHub for server-side enforcement.
Local policy is a cooperative workflow gate, not a security sandbox.
Even advanced mode never overrides platform permissions or silently promotes production.

## Validation

Iterate with the smallest meaningful existing tests, then run applicable pre-push gates:

```text
cargo build --locked --bins
cargo nextest run --locked
cargo deny --all-features check
python tests/e2e.py --bin-dir target/debug
python tests/security_boundary.py --devagotchi target/debug/devagotchi
python tests/mcp_protocol.py --devagotchi target/debug/devagotchi --socket UNUSED_ENDPOINT
python tests/mcp_smoke.py --devagotchi target/debug/devagotchi
node scripts/generate-contracts.cjs --check
devagotchi ai check
```

Use the platform's binary/endpoint spelling. Process hub tests require isolated Postgres;
analytics tests require the configured isolated ClickHouse. Read harness help/setup;
never aim tests at a user's real data. Contract generation needs the desktop's locked
dev dependencies. Mark unavailable environments unverified, not passed.
`security_boundary.py` is the Linux desktop IPC proof; `mcp_smoke.py` currently uses
Unix pipe polling. Do not claim either passes on Windows: use the Windows process/E2E
and native boundary tests there, and retain Linux execution as a separate review/CI gate.
If `nextest` is unavailable, the same default workspace tests can be run with
`cargo test --locked`; record the actual runner rather than claim a nextest run.
Documentation-only edits need link/schema validation, not a needless full binary build.
Changing hooks/capture requires the actual-binary and provider-fixture tests.

## Delivery state is not optional

Run `devagotchi ai delivery status` for local Git facts; it does not fetch from GitHub.
Report three states separately: implementation, validation (each gate, run or not run), and
`main` (pushed, with CI's result once it reports). A commit is not a push, and a push is not a
deployment.

**DELIVERY INCOMPLETE** must be prominent until the change is verified and pushed to `main`.
Do not claim "done" merely because code exists. Never publish broken or unrelated work; push
only the scoped, validated change.

When recommending a correction: name the mismatch, explain the reliability/security/UX
reason, suggest the simplest alternative, and obtain agreement for consequential changes.
