---
status: active
category: process
type: research
updated: 2026-12-25
sources:
  - the reading of the 103 archived documents of 2026-12-24 (ADR 0035 point 3, POA&M 268), five readers, each document read whole and each promise checked in the code at main 0f653907
  - the operator's words of 2026-12-24 quoted in ADR 0035
---

# What the 103 archived documents promised, and where each promise stands

The operator, 2026-12-24: "anything considered superseeded or stale need to be actually read not
just blind tool grabbing and i need to hear what you superseded with". This note is that report
([ADR 0035](../decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md)
point 3, [POA&M](../../poam.md) 268).

## How it was read

- Five readers, one per group of categories, read every document in `.ai/*/archive/` whole, at
  main 0f653907. They read the document each one names as its replacement too.
- Each promise was checked by opening the code, a test or the live document that holds it. No test
  was run. Search found files; it decided nothing.
- This note was filed at main 05844fef. Two claims were re-checked against the code while filing
  (below, "Corrected while filing").
- Nothing was moved. The moves wait for POA&M 267 and 268.

Each promise has one of four states:

| State | Means |
|---|---|
| built | the code and its test exist on main (not proven in CI or on the preview server here) |
| carried | a live document or a POA&M row holds it; it is not built |
| not carried | no live document holds it and the code lacks it |
| withdrawn | the operator, or a later accepted decision, ruled it out (named in the readings) |

Counts are this note's count of each reader's list. Where a reader gave a total, this count differs
by a few, because a group of promises listed together is counted once here and severally there.

## In sum

| Category | Documents | Built | Carried | Not carried | Withdrawn |
|---|---:|---:|---:|---:|---:|
| AgenticFF | 32 | 132 | 35 | 68 | 6 |
| Machines | 13 | 102 | 21 | 28 | 2 |
| Engine | 4 | 27 | 16 | 2 | 0 |
| Deployment | 8 | 26 | 12 | 8 | 0 |
| Commercial | 4 | 15 | 9 | 0 | 0 |
| Clients | 3 | 17 | 1 | 0 | 0 |
| Identity | 7 | 44 | 2 | 13 | 2 |
| Ops | 6 | 28 | 12 | 5 | 1 |
| UI | 6 | 23 | 12 | 10 | 0 |
| Product | 14 | 93 | 103 | 40 | 14 |
| Process | 3 | 9 | 4 | 2 | 1 |
| Site | 2 | 6 | 3 | 2 | 0 |
| Security | 1 | 3 | 0 | 0 | 0 |
| **All** | **103** | **525** | **230** | **178** | **26** |

Two promises were not checked (identity: whether the REST routes other than the board's are held to
scopes; staff roles' compiler warnings).

The marks: 47 `done`, 44 `superseded`, 12 `stale`. Read against the code, 75 marks are right, 8 are
partly right, 19 are wrong, and 1 waits on the operator. Of the 44 superseded, 24 name a successor
that is itself archived and 4 name none.

## The documents, by category

"Mark" is the front matter's `status` and its `superseded-by`. "Right?" says whether the code bears
the mark out. "Replaced by" is what holds the subject now, by path; "nothing named" when the
document names no successor. B, C, N and W are built, carried, not carried and withdrawn.

### AgenticFF: `.ai/agenticff/archive/` (32)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `absorb-preserved-sources.md` | superseded by `program.md` | partly: its successor is superseded too and holds none of its acceptance | `.ai/product/archive/program.md`, then `.ai/poam.md`, which has no S1 to S5 row | 3 | 1 | 1 | 1 |
| `absorption/2026-12-04-preserved-source-inventory.md` | superseded, no successor | right; it names none | nothing named (the operator's ruling of 2026-12-04 not to port the Go hub) | 2 | 0 | 0 | 1 |
| `absorption/a01-review.md` | superseded by `program.md` | right, as history | `program.md`, then the POA&M | 7 | 0 | 0 | 1 |
| `absorption/a01-selection.md` | superseded by `program.md` | right; its deliberate contracts are in no live document | `program.md`, then the POA&M | 3 | 0 | 0 | 0 |
| `absorption/a02-review.md` | superseded by `program.md` | right, as history | `program.md`, then the POA&M | 7 | 2 | 1 | 0 |
| `absorption/a03-aggregate.md` | superseded by `program.md` | right | `docs/agenticff-http.md` | 1 | 0 | 0 | 0 |
| `absorption/a03-cli-retries.md` | superseded by `program.md` | right | `agenticff/README.md`, "Retrying CLI changes" | 1 | 0 | 0 | 0 |
| `absorption/a03-configuration.md` | superseded by `program.md` | right | `docs/agenticff-http.md` | 1 | 0 | 0 | 0 |
| `absorption/a03-http.md` | superseded by `program.md` | right, as history | `docs/agenticff-http.md` | 4 | 0 | 2 | 0 |
| `absorption/a03-principals.md` | superseded by `program.md` | right, as history | `program.md`, then the POA&M | 4 | 1 | 1 | 0 |
| `absorption/a03-projects.md` | superseded by `program.md` | right | `program.md`, then the POA&M | 1 | 0 | 0 | 0 |
| `absorption/a03-review.md` | superseded by `program.md` | right, as history | `program.md`, then the POA&M | 4 | 0 | 1 | 0 |
| `absorption/a04-access.md` | superseded by `program.md` | right, as history | `program.md`, then the POA&M | 8 | 0 | 4 | 0 |
| `absorption/a05-catalog.md` | superseded by `program.md` | right | `program.md`, then the POA&M | 1 | 1 | 0 | 0 |
| `absorption/branch-execution.md` | superseded by `program.md` | right, as history | `program.md`, then the POA&M | 4 | 2 | 1 | 1 |
| `absorption/implementation.md` | superseded by `program.md` | right, as history | `program.md`, then the POA&M | 6 | 2 | 5 | 1 |
| `agenticff-benchmark-plan.md` | stale | right that nothing moved, but live documents still allow no parity claim without it | nothing named; `.ai/engine/plans/performance-and-experience.md` measures other workloads | 0 | 0 | 4 | 0 |
| `agenticff-crate.md` | stale | wrong: ADR 0005 is built to it | nothing named; ADR 0005 holds A6 and A8 to A10 | 5 | 3 | 3 | 0 |
| `agenticff-factory.md` | stale | wrong: `docs/product.md` and POA&M 46 cite its F1 to F23 by number, and F19 to F23 exist only here | nothing named; `.ai/agenticff/plans/agenticff-factory-flow.md` has F1 to F18, with other meanings | 11 | 7 | 19 | 0 |
| `agenticff-factory-board-plan.md` | superseded by the factory-flow plan | partly: the successor holds the hierarchy, proof of work and the plan step only | `.ai/agenticff/plans/agenticff-factory-flow.md` | 3 | 4 | 8 | 0 |
| `agenticff-issue-lifecycle-and-wardenmesh-plan.md` | stale | wrong for the half that is built | nothing named; `docs/agent-board.md` holds the built contract | 4 | 3 | 3 | 0 |
| `agenticff-module.md` | superseded by `agenticff-crate.md` | right, but its successor is archived | `.ai/agenticff/README.md`, `agenticff/README.md` | 4 | 0 | 0 | 0 |
| `board-operations-b3.md` | done | right | `.ai/agenticff/patterns/board-operations.md` | 10 | 1 | 0 | 0 |
| `notes-that-reach-them.md` | done | right; its M5 (a real phone) never ran | nothing named; `docs/product.md`, "Notes that reach the right AI" | 5 | 1 | 0 | 0 |
| `october-audit-history.md` | done | right | nothing named | 4 | 1 | 0 | 0 |
| `october-board-configuration.md` | done | right | nothing named | 3 | 1 | 0 | 0 |
| `october-registered-agents.md` | superseded by `absorption/implementation.md` | right, but its successor is archived | `docs/agent-board.md` and the code | 5 | 0 | 0 | 0 |
| `october-shared-workflows.md` | done | right | nothing named | 3 | 1 | 2 | 0 |
| `october-task-search.md` | done | right | nothing named | 1 | 0 | 0 | 0 |
| `preserved-design-coverage.md` | superseded by `agenticff/README.md` | wrong: that README holds none of it | `agenticff/README.md`, in name only | 12 | 3 | 8 | 0 |
| `spec-ticket-anchors.md` | stale | wrong: it is built | nothing named; POA&M 224 | 4 | 1 | 0 | 1 |
| `task-graph-and-mesh-contract.md` | stale | waits on the operator: build or withdraw | nothing named | 1 | 0 | 5 | 0 |

### Machines: `.ai/machines/archive/` (13)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `2026-11-30-documents-research.md` | done | right; as research it is `active` | nothing; it is the documents plan's evidence | 9 | 0 | 0 | 0 |
| `ai-sessions.md` | stale | wrong: nothing replaced it, and the operator's request of 2026-11-12 stands | nothing; `.ai/ui/plans/mobile-experience.md` links back to it | 1 | 1 | 7 | 0 |
| `claude-on-your-machine.md` | done | right | nothing named; `docs/parity/desktop-commander.md` | 3 | 0 | 0 | 0 |
| `desktop-commander-b1.md` | done | right | `.ai/machines/patterns/machine-capability.md` | 4 | 1 | 0 | 0 |
| `desktop-commander-parity-plan.md` | superseded, no successor | wrong: the work was done, not replaced | nothing named; `.ai/machines/research/2026-12-05-desktop-commander-gaps.md`, `docs/parity/desktop-commander.md`, POA&M 61 and 80 | 33 | 13 | 2 | 0 |
| `documents-plan.md` | done | right; four leftovers open | `.ai/machines/patterns/documents.md` | 8 | 0 | 4 | 0 |
| `group-settlement.md` | done | right | nothing needed | 3 | 0 | 0 | 0 |
| `link-and-join-b2.md` | done | right | `.ai/machines/patterns/link.md` | 6 | 1 | 0 | 0 |
| `macos.md` | done | right | nothing named; POA&M 61 | 8 | 1 | 0 | 0 |
| `root-steps.md` | done | partly: R7, the run on a real machine, never started | nothing named | 5 | 2 | 1 | 0 |
| `spec-first-connect.md` | done | right; its acceptance 3 is open | nothing named | 7 | 2 | 1 | 0 |
| `spec-machine-update.md` | done | right for the code; its acceptance 2 never ran | nothing named | 5 | 0 | 1 | 0 |
| `write-pdf.md` | done | wrong: twelve approved jobs were cut with nothing said | `.ai/machines/archive/documents-plan.md`, by its own header | 10 | 0 | 12 | 2 |

### Engine: `.ai/engine/archive/` (4)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `2026-11-16-structure-cleanup-map.md` | superseded, no successor | right; it names none | `.ai/engine/research/2026-12-22-organization-audit.md` | 4 | 2 | 0 | 0 |
| `kernel.md` | done | right | nothing needed; `engine/hub/src/kernel/mod.rs` cites it | 5 | 1 | 0 | 0 |
| `rewrite.md` | superseded by `program.md` | right; its successor is archived | the POA&M and the organization audit's rows | 7 | 7 | 0 | 0 |
| `structure-cleanup.md` | superseded by `program.md` | right; its successor is archived | the organization audit and the POA&M | 11 | 6 | 2 | 0 |

### Deployment: `.ai/deployment/archive/` (8)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `ci-macos-intel-postgres.md` | done | right; its Delivery line says "not merged", out of date | nothing needed | 2 | 0 | 0 | 0 |
| `main-builds.md` | done | right | nothing named; `docs/platform.md` part B, ADR 0010 | 4 | 1 | 0 | 0 |
| `mirror-fallback.md` | done | right; its M3 and Delivery lines are out of date | nothing named | 2 | 0 | 0 | 0 |
| `self-hosted-and-provenance.md` | stale | wrong: S2, S3a and P1 to P4 are open, and ADR 0003 depends on P4 | nothing named; ADRs 0028, 0032 and 0033 hold parts | 3 | 3 | 5 | 0 |
| `server-baseline.md` | superseded by ai-operated-deployment | partly: the successor holds M3 and M4, not M5 to M7 | `.ai/deployment/plans/ai-operated-deployment.md` | 4 | 4 | 2 | 0 |
| `tell-the-hosted-edition.md` | done | half: T1 is done, T2 (the token) is POA&M 235 | nothing named; POA&M 235 | 1 | 1 | 0 | 0 |
| `v0.1-release-readiness.md` | superseded by `solo-release.md` | wrong successor: another subject, holding none of R4 to R13 | `docs/product.md`, "Self-hosted edition"; `.ai/commercial/plans/editions.md` | 9 | 3 | 1 | 0 |
| `windows-free-port.md` | done | right | nothing needed | 1 | 0 | 0 | 0 |

### Commercial: `.ai/commercial/archive/` (4)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `comped-plans-and-usage.md` | done | right | nothing named; `.ai/commercial/plans/cloud-edition.md` C4 and C18 | 5 | 2 | 0 | 0 |
| `hosting-split.md` | superseded by tenancy-to-cloud | right | `.ai/commercial/plans/tenancy-to-cloud.md` | 4 | 3 | 0 | 0 |
| `plans-in-postgres.md` | done | right | nothing named; Cloud Admin › Revenue › Plans | 2 | 2 | 0 | 0 |
| `sign-up-in-postgres.md` | done | right | nothing named; feature flags (ADR 0027), Cloud Admin › Sign-ups | 4 | 2 | 0 | 0 |

### Clients: `.ai/clients/archive/` (3)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `connectors-plan.md` | done | right | `.ai/clients/patterns/connectors.md` | 5 | 1 | 0 | 0 |
| `hub-mcp-surface-b4.md` | done | right | `.ai/clients/patterns/mcp-tools.md` | 6 | 0 | 0 | 0 |
| `token-economy.md` | done | right | `.ai/clients/patterns/mcp-tools.md` O1 and `.ai/machines/patterns/documents.md` | 6 | 0 | 0 | 0 |

### Identity: `.ai/identity/archive/` (7)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `api-keys.md` | done | right | nothing named; `docs/product.md`, "API keys" | 5 | 0 | 0 | 0 |
| `connect-scopes-and-guest-merge.md` | done | wrong: its M5 and three gaps are open | nothing named | 9 | 0 | 4 | 0 |
| `dormancy-and-reauth.md` | stale | wrong: the operator approved it on 2026-11-16 and nothing replaced it | nothing named | 0 | 0 | 6 | 0 |
| `hub-auth-and-identity.md` | superseded by `docs/auth.md` | right | `docs/auth.md`, `.ai/identity/patterns/identity-and-config.md` | 12 | 1 | 2 | 2 |
| `identity-model.md` | superseded by `docs/auth.md` | right | `docs/auth.md` | 11 | 1 | 1 | 0 |
| `october-local-users.md` | done | right | nothing named; ADR 0020 | 4 | 0 | 0 | 0 |
| `staff-roles.md` | done | right | nothing named; `.ai/ops/plans/platform-foundations.md` R1 | 3 | 0 | 0 | 0 |

### Ops: `.ai/ops/archive/` (6)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `control-plane-overview.md` | done | right | nothing named; `.ai/ops/plans/operator-console.md` | 2 | 2 | 0 | 0 |
| `dev-build-and-diagnostics.md` | done | partly: five promises not carried | nothing named; `.ai/ops/plans/platform-foundations.md`, `.ai/ops/patterns/measurement.md` | 8 | 2 | 5 | 0 |
| `hub-settings.md` | superseded, no successor | wrong: code is built to it, and the identity pattern cites its milestones | nothing named; `.ai/ops/plans/operator-console.md`, ADR 0022 | 7 | 2 | 0 | 0 |
| `october-hub-audit.md` | done | right | nothing named | 2 | 1 | 0 | 0 |
| `operator-overview.md` | done | right | nothing named; `.ai/ops/plans/operator-console.md` O5 | 2 | 2 | 0 | 0 |
| `telemetry-and-feedback.md` | done | right; its point (c) is replaced by ADR 0027 | nothing named; `docs/telemetry.md`, ADR 0027 | 7 | 3 | 0 | 1 |

### UI: `.ai/ui/archive/` (6)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `browser-experience.md` | superseded by components | partly: components holds B1, B3 and B7 only | `.ai/ui/plans/components.md` | 2 | 5 | 2 | 0 |
| `home-dashboard.md` | done | right | nothing named | 4 | 0 | 0 | 0 |
| `mobile-navigation.md` | done | right | nothing named; mobile-experience N1, ADR 0019 | 4 | 0 | 0 | 0 |
| `plan-phone-and-signals.md` | superseded by mobile-experience | wrong for P3 to P5: mobile-experience holds P1 only | `.ai/ui/plans/mobile-experience.md`, for P1 | 2 | 1 | 8 | 0 |
| `spec-phone-app.md` | done, superseded by mobile-experience | right | `.ai/ui/plans/mobile-experience.md` | 9 | 2 | 0 | 0 |
| `ui-boundary-card.md` | superseded by the UI card | right; nothing lost | `.ai/ui/README.md`, `.ai/ui/patterns/ui.md` | 2 | 4 | 0 | 0 |

### Product: `.ai/product/archive/` (14)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `desktop-bridge-audit-and-foundation.md` | superseded by `docs/product.md` | wrong successor | `.ai/machines/research/2026-12-05-desktop-commander-gaps.md` | 7 | 4 | 0 | 2 |
| `foundation-archive-readme.md` | stale | wrong: it is superseded | `docs/product.md` | 4 | 2 | 0 | 1 |
| `free-edition.md` | superseded by `one-user-edition.md` | right; its successor is archived | the identity plan, ADR 0007 and the POA&M | 10 | 7 | 3 | 1 |
| `implementation-and-release-plan.md` | superseded by the POA&M | right | `.ai/poam.md` | 4 | 8 | 1 | 0 |
| `implementation-guide.md` | superseded by the POA&M | right | `.ai/poam.md`; `.ai/engine/plans/performance-and-experience.md` | 1 | 3 | 0 | 1 |
| `license.md` | done | right | nothing named; `LICENSE` | 2 | 1 | 0 | 0 |
| `one-user-edition.md` | superseded by `standalone-build.md` | right; its successor is archived | `.ai/clients/plans/plugins.md`, ADR 0036 and the POA&M | 12 | 28 | 14 | 0 |
| `path.md` | superseded by `program.md` | right; its successor is archived | `docs/product.md` and the POA&M | 12 | 26 | 9 | 2 |
| `product-and-platform-plan.md` | superseded by `docs/product.md` | partly: `docs/product.md` holds none of D15, D24 or §15 | `docs/product.md` | 10 | 8 | 4 | 2 |
| `program.md` | superseded by the POA&M | right; code still cites it as a spec | `.ai/poam.md` | 8 | 7 | 3 | 2 |
| `roadmap.md` | superseded by the POA&M | right | `.ai/poam.md`, `docs/product.md` | 4 | 2 | 0 | 1 |
| `solo-release.md` | done | wrong for B12(3), the in-chat views | nothing named | 10 | 2 | 0 | 0 |
| `standalone-build.md` | superseded by `program.md` | right; its successor is archived | `.ai/engine/patterns/layout.md`, ADR 0021 | 9 | 3 | 2 | 2 |
| `vibe-coder.md` | stale | wrong: V1 to V5 were approved on 2026-11-15 and are unbuilt | nothing named | 0 | 2 | 4 | 0 |

### Process: `.ai/process/archive/` (3)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `ai-development-capture.md` | done | right | `AGENTS.md` and `.ai/process/patterns/` | 4 | 2 | 0 | 0 |
| `alpha-stage-obvious.md` | done | right; its M2 was later withdrawn by ADR 0010 | nothing named | 2 | 0 | 0 | 1 |
| `documentation-map.md` | superseded by ADR 0009 | right | ADR 0009; `.ai/inventory.md` | 3 | 2 | 2 | 0 |

### Site: `.ai/site/archive/` (2)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `landing.md` | stale | wrong: it is the only spec of the landing's scenes, and the operator's direction it records is open | nothing named; `.ai/product/plans/commercial-launch.md` 7.1, POA&M 200, 226 and 65 | 2 | 3 | 2 | 0 |
| `phone-fit.md` | done | right | nothing named; `.ai/ui/plans/mobile-experience.md` | 4 | 0 | 0 | 0 |

### Security: `.ai/security/archive/` (1)

| Document | Mark | Right? | Replaced by | B | C | N | W |
|---|---|---|---|---:|---:|---:|---:|
| `serde-json-security-20261208.md` | done | right; its M4 line is out of date | nothing named; `deny.toml`, `.github/workflows/security.yml` | 3 | 0 | 0 | 0 |

## The promises not carried, and their rows

Each row of the POA&M below holds one capability. Where documents repeat a promise, it is merged
and every source is named. The row's "What closes it" lists each promise.

| Row | What it holds | From |
|---|---|---|
| 271 | PDF: split and reorder; metadata and outline edits; stamp, watermark, page numbers; encrypt, decrypt, a password; compress; page setup; PDF/A and PDF/UA; `read_pdf`'s info, outline, fields and images; math; images by URL; CJK and emoji glyphs | `write-pdf.md` |
| 272 | The binary's +45.9 MB, left to the operator; a Word file opened in LibreOffice; token factors per script; the `devagotchi pdf` and `fonts` verbs, `keep_source`, the capability field | `documents-plan.md`; `write-pdf.md` (the verbs) |
| 273 | The AI sessions on a person's machines: the two products named, consent per machine, the sessions listed, a Sessions section on the phone, a session opened, resumed and reported | `ai-sessions.md` (S0 to S6) |
| 274 | `edit_file`'s near-miss and line ranges; `read_file` with `is_url` and an image pointer; `machine_disconnect` and `review_call`; call handles; `machine` optional with one online; Cursor and Gemini CLI registered by `setup`; a link to a machine's file for the person's own device; the conformance run | `one-user-edition.md` (213, 214, 218 to 220); `free-edition.md` (D3); `desktop-commander-parity-plan.md` (C1, C7); `path.md` (5.9) |
| 275 | Dormancy: the last use kept, the person's rule, the sweep, one approval on return, the email link, the CLI and link waiting | `dormancy-and-reauth.md` (M1 to M6); `path.md` (1.8); `roadmap.md` |
| 276 | Where a machine runs (P1 to P4, ADR 0003's read API) and labels on machines | `self-hosted-and-provenance.md`; `path.md` (2.2) |
| 277 | `/dist/`'s index and a manual join that starts the machine; an audited SSH bootstrap; the factory plan's host rules | `one-user-edition.md` (210); `agenticff-factory.md` (F20) |
| 278 | Run, watch and stop a command from the phone; a ticket assigned to a person pushes to their phone | `one-user-edition.md` (254); `self-hosted-and-provenance.md` (S2) |
| 279 | The desktop companion: tray, popup, OS notification | `one-user-edition.md` (263) |
| 280 | Proofs never taken: a root step on a real machine; a machine updating itself; the operator's scopes and guest-move run; the live check of the sign-in page | `root-steps.md` (R7); `spec-machine-update.md` (acceptance 2); `connect-scopes-and-guest-merge.md` (M5); `spec-first-connect.md` (acceptance 3) |
| 281 | Unlinking a sign-in method; the recovery PIN; the CLI's sign-in with no browser; the first connection saying it made an account | `hub-auth-and-identity.md` ((h), (n)); `identity-model.md` ((j)); `product-and-platform-plan.md` (decision 7); `path.md` (1.7) |
| 282 | Scope switches on the device page; declining the guest move; the move keeping to the plan | `connect-scopes-and-guest-merge.md` ((j), (k), (l)) |
| 283 | The link over Tailscale, Cloudflare Tunnel and Wardenclyffe; sign-in through a tailnet, Cloudflare Access or proxy headers; D24, the link on Iroh; IP and country rules at the door | `hub-settings.md` (M7); `server-baseline.md` (M6a, M6b); `absorption/a02-review.md`; `absorption/a03-principals.md`; `product-and-platform-plan.md` (D24); `program.md` (§1) |
| 284 | The worker's version on About; memory, push and worker state in the drawer; each machine's log in the export; AgenticFF's diagnostics source | `dev-build-and-diagnostics.md` (D3b, D4c, D5c, D5e) |
| 285 | AgenticFF's own server, archives, image and release; migrations in the host's `search_path`; boards in another database; a documented SQL surface; its own MCP address | `agenticff-crate.md` (A3, A5, A6, A8, A11); `server-baseline.md` (M7); ADR 0005 |
| 286 | The git-remote fallback, nested areas, the override; a verified repository; hooks for Gemini CLI and Cursor; "Make this a Devagotchi project?"; the project path proven | `agenticff-factory.md` (F1, F1b, F2, F22, F23); `agenticff-factory-board-plan.md` (F1, F2) |
| 287 | The write gate, in three modes | `agenticff-factory.md` (F3); `agenticff-factory-board-plan.md` (F3); `path.md` (4.6) |
| 288 | Importers (GitHub, Linear, Jira, CSV, Notion); the scan formats not covered; a scan with evidence and `board_scan`; the scanning rules | `agenticff-factory.md` (F5, F5b); `agenticff-factory-board-plan.md` (F5) |
| 289 | File reservations and fan-out; attempt provenance; a worktree per claimed ticket with a checkpoint first | `agenticff-factory.md` (F8, F8b, F15); `agenticff-factory-board-plan.md` (F8); `vibe-coder.md` (V3); `path.md` (7.2) |
| 290 | Owner and delegate; outcomes per agent and client; the AI chosen on a designated host | `agenticff-factory.md` (F9, F10, F19) |
| 291 | Tickets from signals: the contract, the rules, the sources (hooks, jobs, CI, schedules, logs), the words for AIs, the plan's three choices | `plan-phone-and-signals.md` (P3a, P3b, P4.1 to P4.4, P5); `agenticff-factory.md` (F16); `agenticff-issue-lifecycle-and-wardenmesh-plan.md` (`workflow_run`) |
| 292 | A GitHub issue's comments and pull requests, its closure summary, its finalization, the inbox worker, the historical import | `agenticff-issue-lifecycle-and-wardenmesh-plan.md`; `implementation-and-release-plan.md` |
| 293 | Risky actions wait for the phone; an outside policy service; change policy; a decision signed with a passkey; a notice outbox and expiring links; a human-only stop | `vibe-coder.md` (V4); `path.md` (3.5); `agenticff-factory.md` (F17, F18); `preserved-design-coverage.md`; `absorption/a04-access.md`; `absorption/implementation.md` |
| 294 | Native confinement for the read-only and workspace-write levels, and the network proxy; configured and shared machines | `absorption/a04-access.md`; `absorption/implementation.md` |
| 295 | Guides: written, signed, versioned, and runs that survive a restart | `absorption/implementation.md` (A07); `preserved-design-coverage.md`; `october-shared-workflows.md` |
| 296 | Audit retention, signed archives before pruning, a Retention page, receipt payloads retired | `absorption/a03-review.md`; `absorption/implementation.md` (A08); `preserved-design-coverage.md`; `october-shared-workflows.md` |
| 297 | GUI sessions, capture and input, after the ruling between the Go hub's D7 and the plan's D18 | `absorption/implementation.md` (A10); `preserved-design-coverage.md` |
| 298 | AgenticFF's benchmark: the harness, eight scenarios, thresholds, a report | `agenticff-benchmark-plan.md`; `agenticff-issue-lifecycle-and-wardenmesh-plan.md` |
| 299 | The Go hub's design documents and decisions given a live home | `preserved-design-coverage.md` |
| 300 | The New-project wizard, "Plan with AI", views by area; a ticket beside the board; drag and Move-to; the browser journeys of archives, providers, subscriptions and a guide run | `agenticff-factory-board-plan.md` (F7); `browser-experience.md` (B2b, B5); `absorb-preserved-sources.md` (d2) |
| 301 | The factory's four choices | `agenticff-factory-board-plan.md` |
| 302 | The landing's scenes drawn by the product from recorded examples; a folder, player and budget per scene | `landing.md` (M0 to M3) |
| 303 | bebop: rules proposed and approved, run on each edit and at the end of a turn | `program.md` (§6 B1, B3) |
| 304 | The shared rules' planned checks (B1, B5, B6) and snapshots that prove a move | `rewrite.md` (B5, B6); `desktop-commander-b1.md`; `standalone-build.md` |
| 305 | The wire types out of contracts' `lib.rs` | `one-user-edition.md` (212) |
| 306 | A release's gates named; the tag; a byte-for-byte rebuild; a job installing the published release; a plain-binary hub updating itself | `v0.1-release-readiness.md` (R4, R5); `self-hosted-and-provenance.md` (S3a); `free-edition.md` (V1); `one-user-edition.md` (244) |
| 307 | The plugins with no hub | `path.md` (5.4); `standalone-build.md` (D11); `one-user-edition.md` (269) |
| 308 | A key pasted into a prompt or a commit caught on the machine | `vibe-coder.md` (V2); `path.md` (7.1) |
| 309 | An alpha mark in the app; README held to the build targets | `path.md` (6.4, 8.2); `documentation-map.md`; `one-user-edition.md` (211) |
| 310 | Vibe-coder V6 to V12 | `vibe-coder.md` |
| 311 | Android as a machine | `path.md` (2.5) |
| 312 | D15, D11 and D17 (task graphs, the mesh), the task-graph contract and its site copy; §15 | `product-and-platform-plan.md`; `task-graph-and-mesh-contract.md`; `documentation-map.md` |
| 313 | The baseline migration | `server-baseline.md` (M5a); `structure-cleanup.md`; `path.md` (9.1) |
| 314 | The GitHub App ruling of 2026-11-13 | `structure-cleanup.md` |
| 315 | The cost to serve read from a file, not entered on a screen | `comped-plans-and-usage.md` (C18) |

## Carried, but in no POA&M row

The work order requires a row. Each now has one.

| What | Held by | Row |
|---|---|---|
| A root step run on a real machine | `docs/parity/desktop-commander.md`, "Not yet proven" | 280 |
| The CI `static` job: generated contracts current, `devagotchi ai check` | `.ai/engine/patterns/shared-rules.md`, "planned (B1)" | 304 |
| One origin helper and the forms test, the cookie and environment conventions, the copy ratchet | `.ai/engine/patterns/shared-rules.md`, "planned (B5)" | 304 |
| The test-shape and SQL scans, `tests/harness.py`, `tests/MANUAL.md`, clippy, `ci-ok` | `.ai/testing/patterns/tests-and-ci.md`, known violations | 304 |
| AgenticFF's standalone server, image and release | ADR 0005 point 3 | 285 |
| The link's routes over the person's own network | `.ai/identity/plans/ai-identity-at-connect.md` A7 ("later"), ADR 0007 decision 3 | 283 |
| The first release's tag | `docs/product.md`, "Self-hosted edition" | 306 |
| The AI sessions on the phone | `.ai/ui/plans/mobile-experience.md`, a row "not started" | 273 |

## Corrected while filing

- **The renames are carried.** The product reader marked `program.md` step 6 and §5 (the crate,
  layer and hub-domain renames) not carried. POA&M 112 holds them ("The names agreed on 2026-11-25
  (program.md §5 step 6) were never applied"). They need no new row; the counts above take it.
- **Passkeys and OpenSSL.** `identity-model.md` records that webauthn-rs pulls OpenSSL, which
  `deny.toml` bans. That held through webauthn-rs 0.5 (0.5.4 depends on `openssl` and
  `openssl-sys`). webauthn-rs 0.6.3 (2026-12-10, the newest stable) depends on neither: its core
  uses `crypto-glue`, on RustCrypto. The hub verifies passkeys itself, on aws-lc-rs
  (`engine/hub/src/identity/accounts/passkey/mod.rs`). Read on crates.io, 2026-12-24.

## For the operator to decide

| Ruling | From | Row |
|---|---|---|
| Sign-in through a tailnet, Cloudflare Access or proxy headers: keep the adapters or drop them | `absorption/a02-review.md`, `absorption/a03-principals.md`, `server-baseline.md` (M6b) | 283 |
| D24: the link on Iroh, with Tailscale and Cloudflare as routes | `product-and-platform-plan.md` | 283 |
| Task graphs and the mesh (D15, marked LOCKED; D11, D17): build them as a plan, or withdraw them; the site's copy of the contract follows | `product-and-platform-plan.md`, `task-graph-and-mesh-contract.md`, `documentation-map.md` | 312 |
| §15: OS isolation per project, budgets, structured Git and service tools (a worktree per claim is row 289) | `product-and-platform-plan.md` | 312 |
| GUI sessions: the Go hub's D7 (GUI control) against the plan's D18 (deferred) | `preserved-design-coverage.md`, `absorption/implementation.md` | 297 |
| The factory's four choices: the marker's name, the default gate mode, what counts as verified, the first importer | `agenticff-factory-board-plan.md` | 301 |
| The signals plan's three choices: who edits the rules, a GitHub App or a webhook per repository, which log sources first | `plan-phone-and-signals.md` | 291 |
| The two products the ai-sessions plan names "Claude duet" and "Codex dot" | `ai-sessions.md` (S0) | 273 |
| The binary's +45.9 MB (about 46 MB): accept it, size-tuned packages, or a feature | `documents-plan.md` | 272 |
| Vibe-coder V6 to V12: keep each as a row or drop it | `vibe-coder.md` | 310 |
| Android as a machine the AI works on (open since 2026-11-17) | `path.md` (2.5) | 311 |
| The GitHub App ruling of 2026-11-13 (one public app per account or organisation): confirm it, or replace it with OAuth | `structure-cleanup.md` | 314 |
| The baseline migration: a squash that works on an existing database, or the promise withdrawn | `server-baseline.md` (M5a), `structure-cleanup.md`, `.ai/engine/patterns/persistence.md` rule 3 | 313 |
| The CLI's sign-in: keep device login and say so, or restore the path with no browser | `hub-auth-and-identity.md` ((n)) | 281 |
| The recovery PIN | `product-and-platform-plan.md` (decision 7) | 281 |
| Whether an AI's first connection must say it made an account | `path.md` (1.7) | 281 |
| AgenticFF's own server: the product reader read `path.md` 9.4 as withdrawn by "one wrapper binary"; accepted ADR 0005 decides the server | `path.md`, ADR 0005 | 285 |

## Live documents corrected with this note

Each was read against the code first.

| Document | Was | Now |
|---|---|---|
| `docs/platform.md`, privileged access | code "none", "Missing" | partial: root steps are built (`engine/hub/src/machines/root_steps/`, `runtime/root-helper/`), never run on a real machine (280); the other privileged acts ask no passkey (32) |
| `docs/platform.md`, remote machine agent | `platform/link/`, which does not exist | `runtime/link/` |
| `docs/product.md`, Ops: service health, measurements, diagnostic levels, errors | "not built on main (on branch `ops-measure`)" | on main since 3a24945c (the engine) and 132c8486 (Cloud Admin › Service), with their tests; no browser errors yet |
| `docs/product.md`, "Boards on Postgres everywhere" | built, with "the binary" meaning the command line | partly: the library and the command line built; ADR 0005's own server not built (285) |
| `docs/product.md`, "One core, two releases" | no token is set "today" | unknown: `docs/platform.md` records the GitHub App's secrets as set on 2026-12-18, and no run of the job is read here (235) |
| `.ai/machines/patterns/documents.md`, status | the font pack delivered in the archives, installers and image | embedded in the binary (DOC1c, D8) |
| `.ai/ui/plans/mobile-experience.md`, its rules | "pages that work without JavaScript", unremarked | the rule kept, with a note that it contradicts ADR 0019 point 1 and ui.md U1, and that the ADR holds |
| `.ai/ui/plans/components.md`, D2 | webauthn-rs proposed, with no word on the verifier the hub has | a note: the hub verifies passkeys itself; webauthn-rs to 0.5 needs OpenSSL, which `deny.toml` bans; 0.6.3 does not |

## Other findings, for the moves of POA&M 268

- Live documents that lean on archived ones and move with them: `docs/agent-board.md` (line 5 says
  `product-and-platform-plan.md` owns product decisions), `.ai/engine/patterns/shared-rules.md`
  (its decisions), `.ai/engine/plans/performance-and-experience.md`,
  `.ai/engine/patterns/persistence.md` rule 3, `.ai/process/patterns/lifecycle.md` (release gates),
  `README.md`, ADR 0003 (P4), ADR 0028 (R6), `.ai/commercial/plans/editions.md` and
  `deploy/compose/README.md` (the v0.1 baseline's receipts).
- Code that cites archived documents as its spec: `root-steps.md`, `spec-machine-update.md`,
  `documents-plan.md`, `spec-first-connect.md`, `kernel.md`, `program.md` (bebop), `standalone-build.md`
  (a style test), `comped-plans-and-usage.md`, `hosting-split.md`, `spec-phone-app.md`,
  `dev-build-and-diagnostics.md`, `telemetry-and-feedback.md`, `token-economy.md`.
- `a01-selection.md`'s deliberate contracts (literal wildcards, the limits of 100 and 500) are built
  and in no live document: they fold into `.ai/agenticff/patterns/board-operations.md`.
- The deployment category has no `patterns/`: the release-build rule (`main-builds.md`) and "no host,
  issuer, domain or region is hardcoded" (`v0.1-release-readiness.md` R6) have no pattern to go to.
- The `claude-code` connector entry is still `docs`, though a nightly test runs the real client
  (POA&M 18; the connectors pattern's rule 5).
- The Desktop Commander gaps research names `broker/searches.rs` and `files/busy.rs`; both are
  folders now.
- The POA&M's "Being built now" still places 36, 37 and 39 on branch `ops-measure`; they are on main.

## Where each document went, 2026-12-25

Each went back to its category by the verdict above. The absorption's ten manifests are in
[`contracts/absorption/`](../../agenticff/contracts/absorption/README.md).

| Was | Is | Status |
|---|---|---|
| `agenticff/archive/absorb-preserved-sources.md` | [absorb-preserved-sources.md](../../agenticff/plans/absorb-preserved-sources.md) | superseded |
| `agenticff/archive/absorption/2026-12-04-preserved-source-inventory.md` | [2026-12-04-preserved-source-inventory.md](../../agenticff/research/2026-12-04-preserved-source-inventory.md) | superseded |
| `agenticff/archive/absorption/a01-review.md` | [2026-11-20-absorption-a01-review.md](../../agenticff/research/2026-11-20-absorption-a01-review.md) | superseded |
| `agenticff/archive/absorption/a01-selection.md` | [2026-11-21-absorption-a01-selection.md](../../agenticff/research/2026-11-21-absorption-a01-selection.md) | superseded |
| `agenticff/archive/absorption/a02-review.md` | [2026-11-20-absorption-a02-review.md](../../agenticff/research/2026-11-20-absorption-a02-review.md) | superseded |
| `agenticff/archive/absorption/a03-aggregate.md` | [2026-11-21-absorption-a03-aggregate.md](../../agenticff/research/2026-11-21-absorption-a03-aggregate.md) | superseded |
| `agenticff/archive/absorption/a03-cli-retries.md` | [2026-11-20-absorption-a03-cli-retries.md](../../agenticff/research/2026-11-20-absorption-a03-cli-retries.md) | superseded |
| `agenticff/archive/absorption/a03-configuration.md` | [2026-11-21-absorption-a03-configuration.md](../../agenticff/research/2026-11-21-absorption-a03-configuration.md) | superseded |
| `agenticff/archive/absorption/a03-http.md` | [2026-11-20-absorption-a03-http.md](../../agenticff/research/2026-11-20-absorption-a03-http.md) | superseded |
| `agenticff/archive/absorption/a03-principals.md` | [2026-11-21-absorption-a03-principals.md](../../agenticff/research/2026-11-21-absorption-a03-principals.md) | superseded |
| `agenticff/archive/absorption/a03-projects.md` | [2026-11-21-absorption-a03-projects.md](../../agenticff/research/2026-11-21-absorption-a03-projects.md) | superseded |
| `agenticff/archive/absorption/a03-review.md` | [2026-11-20-absorption-a03-review.md](../../agenticff/research/2026-11-20-absorption-a03-review.md) | superseded |
| `agenticff/archive/absorption/a04-access.md` | [2026-11-21-absorption-a04-access.md](../../agenticff/research/2026-11-21-absorption-a04-access.md) | superseded |
| `agenticff/archive/absorption/a05-catalog.md` | [2026-11-21-absorption-a05-catalog.md](../../agenticff/research/2026-11-21-absorption-a05-catalog.md) | superseded |
| `agenticff/archive/absorption/branch-execution.md` | [2026-11-21-absorption-branch-execution.md](../../agenticff/research/2026-11-21-absorption-branch-execution.md) | superseded |
| `agenticff/archive/absorption/implementation.md` | [2026-11-20-absorption-implementation.md](../../agenticff/research/2026-11-20-absorption-implementation.md) | superseded |
| `agenticff/archive/agenticff-benchmark-plan.md` | [agenticff-benchmark-plan.md](../../agenticff/plans/agenticff-benchmark-plan.md) | active |
| `agenticff/archive/agenticff-crate.md` | [agenticff-crate.md](../../agenticff/plans/agenticff-crate.md) | active |
| `agenticff/archive/agenticff-factory-board-plan.md` | [agenticff-factory-board-plan.md](../../agenticff/plans/agenticff-factory-board-plan.md) | superseded |
| `agenticff/archive/agenticff-factory.md` | [agenticff-factory.md](../../agenticff/plans/agenticff-factory.md) | active |
| `agenticff/archive/agenticff-issue-lifecycle-and-wardenmesh-plan.md` | [agenticff-issue-lifecycle-and-wardenmesh-plan.md](../../agenticff/plans/agenticff-issue-lifecycle-and-wardenmesh-plan.md) | active |
| `agenticff/archive/agenticff-module.md` | [agenticff-module.md](../../agenticff/plans/agenticff-module.md) | superseded |
| `agenticff/archive/board-operations-b3.md` | [board-operations-b3.md](../../agenticff/plans/board-operations-b3.md) | implemented |
| `agenticff/archive/notes-that-reach-them.md` | [notes-that-reach-them.md](../../agenticff/plans/notes-that-reach-them.md) | implemented |
| `agenticff/archive/october-audit-history.md` | [2026-11-20-october-audit-history.md](../../agenticff/research/2026-11-20-october-audit-history.md) | active |
| `agenticff/archive/october-board-configuration.md` | [2026-11-20-october-board-configuration.md](../../agenticff/research/2026-11-20-october-board-configuration.md) | active |
| `agenticff/archive/october-registered-agents.md` | [2026-11-20-october-registered-agents.md](../../agenticff/research/2026-11-20-october-registered-agents.md) | superseded |
| `agenticff/archive/october-shared-workflows.md` | [2026-11-20-october-shared-workflows.md](../../agenticff/research/2026-11-20-october-shared-workflows.md) | active |
| `agenticff/archive/october-task-search.md` | [2026-11-20-october-task-search.md](../../agenticff/research/2026-11-20-october-task-search.md) | active |
| `agenticff/archive/preserved-design-coverage.md` | [2026-10-24-preserved-design-coverage.md](../../agenticff/research/2026-10-24-preserved-design-coverage.md) | active |
| `agenticff/archive/spec-ticket-anchors.md` | [spec-ticket-anchors.md](../../agenticff/plans/spec-ticket-anchors.md) | implemented |
| `agenticff/archive/task-graph-and-mesh-contract.md` | [task-graph-and-mesh-contract.md](../../agenticff/plans/task-graph-and-mesh-contract.md) | proposed |
| `clients/archive/connectors-plan.md` | [connectors-plan.md](../../clients/plans/connectors-plan.md) | implemented |
| `clients/archive/hub-mcp-surface-b4.md` | [hub-mcp-surface-b4.md](../../clients/plans/hub-mcp-surface-b4.md) | implemented |
| `clients/archive/token-economy.md` | [token-economy.md](../../clients/plans/token-economy.md) | implemented |
| `commercial/archive/comped-plans-and-usage.md` | [comped-plans-and-usage.md](../../commercial/plans/comped-plans-and-usage.md) | implemented |
| `commercial/archive/hosting-split.md` | [hosting-split.md](../../commercial/plans/hosting-split.md) | superseded |
| `commercial/archive/plans-in-postgres.md` | [plans-in-postgres.md](../../commercial/plans/plans-in-postgres.md) | implemented |
| `commercial/archive/sign-up-in-postgres.md` | [sign-up-in-postgres.md](../../commercial/plans/sign-up-in-postgres.md) | implemented |
| `deployment/archive/ci-macos-intel-postgres.md` | [ci-macos-intel-postgres.md](../../deployment/plans/ci-macos-intel-postgres.md) | implemented |
| `deployment/archive/main-builds.md` | [main-builds.md](../../deployment/plans/main-builds.md) | implemented |
| `deployment/archive/mirror-fallback.md` | [mirror-fallback.md](../../deployment/plans/mirror-fallback.md) | implemented |
| `deployment/archive/self-hosted-and-provenance.md` | [self-hosted-and-provenance.md](../../deployment/plans/self-hosted-and-provenance.md) | active |
| `deployment/archive/server-baseline.md` | [server-baseline.md](../../deployment/plans/server-baseline.md) | superseded |
| `deployment/archive/tell-the-hosted-edition.md` | [tell-the-hosted-edition.md](../../deployment/plans/tell-the-hosted-edition.md) | active |
| `deployment/archive/v0.1-release-readiness.md` | [v0.1-release-readiness.md](../../deployment/plans/v0.1-release-readiness.md) | superseded |
| `deployment/archive/windows-free-port.md` | [windows-free-port.md](../../deployment/plans/windows-free-port.md) | implemented |
| `engine/archive/2026-11-16-structure-cleanup-map.md` | [2026-11-16-structure-cleanup-map.md](../../engine/research/2026-11-16-structure-cleanup-map.md) | superseded |
| `engine/archive/kernel.md` | [kernel.md](../../engine/plans/kernel.md) | implemented |
| `engine/archive/rewrite.md` | [rewrite.md](../../engine/plans/rewrite.md) | superseded |
| `engine/archive/structure-cleanup.md` | [structure-cleanup.md](../../engine/plans/structure-cleanup.md) | superseded |
| `identity/archive/api-keys.md` | [api-keys.md](../../identity/plans/api-keys.md) | implemented |
| `identity/archive/connect-scopes-and-guest-merge.md` | [connect-scopes-and-guest-merge.md](../../identity/plans/connect-scopes-and-guest-merge.md) | active |
| `identity/archive/dormancy-and-reauth.md` | [dormancy-and-reauth.md](../../identity/plans/dormancy-and-reauth.md) | active |
| `identity/archive/hub-auth-and-identity.md` | [hub-auth-and-identity.md](../../identity/plans/hub-auth-and-identity.md) | superseded |
| `identity/archive/identity-model.md` | [2026-11-01-identity-model.md](../../identity/research/2026-11-01-identity-model.md) | superseded |
| `identity/archive/october-local-users.md` | [2026-11-20-october-local-users.md](../../identity/research/2026-11-20-october-local-users.md) | active |
| `identity/archive/staff-roles.md` | [staff-roles.md](../../identity/plans/staff-roles.md) | implemented |
| `machines/archive/2026-11-30-documents-research.md` | [2026-11-30-documents-research.md](../../machines/research/2026-11-30-documents-research.md) | active |
| `machines/archive/ai-sessions.md` | [ai-sessions.md](../../machines/plans/ai-sessions.md) | active |
| `machines/archive/claude-on-your-machine.md` | [claude-on-your-machine.md](../../machines/plans/claude-on-your-machine.md) | implemented |
| `machines/archive/desktop-commander-b1.md` | [desktop-commander-b1.md](../../machines/plans/desktop-commander-b1.md) | implemented |
| `machines/archive/desktop-commander-parity-plan.md` | [desktop-commander-parity-plan.md](../../machines/plans/desktop-commander-parity-plan.md) | implemented |
| `machines/archive/documents-plan.md` | [documents-plan.md](../../machines/plans/documents-plan.md) | implemented |
| `machines/archive/group-settlement.md` | [group-settlement.md](../../machines/plans/group-settlement.md) | implemented |
| `machines/archive/link-and-join-b2.md` | [link-and-join-b2.md](../../machines/plans/link-and-join-b2.md) | implemented |
| `machines/archive/macos.md` | [macos.md](../../machines/plans/macos.md) | implemented |
| `machines/archive/root-steps.md` | [root-steps.md](../../machines/plans/root-steps.md) | implemented |
| `machines/archive/spec-first-connect.md` | [spec-first-connect.md](../../machines/plans/spec-first-connect.md) | implemented |
| `machines/archive/spec-machine-update.md` | [spec-machine-update.md](../../machines/plans/spec-machine-update.md) | implemented |
| `machines/archive/write-pdf.md` | [write-pdf.md](../../machines/plans/write-pdf.md) | active |
| `ops/archive/control-plane-overview.md` | [control-plane-overview.md](../../ops/plans/control-plane-overview.md) | implemented |
| `ops/archive/dev-build-and-diagnostics.md` | [dev-build-and-diagnostics.md](../../ops/plans/dev-build-and-diagnostics.md) | implemented |
| `ops/archive/hub-settings.md` | [hub-settings.md](../../ops/plans/hub-settings.md) | implemented |
| `ops/archive/october-hub-audit.md` | [2026-11-20-october-hub-audit.md](../../ops/research/2026-11-20-october-hub-audit.md) | active |
| `ops/archive/operator-overview.md` | [operator-overview.md](../../ops/plans/operator-overview.md) | implemented |
| `ops/archive/telemetry-and-feedback.md` | [telemetry-and-feedback.md](../../ops/plans/telemetry-and-feedback.md) | implemented |
| `process/archive/ai-development-capture.md` | [ai-development-capture.md](../../process/plans/ai-development-capture.md) | implemented |
| `process/archive/alpha-stage-obvious.md` | [alpha-stage-obvious.md](../../process/plans/alpha-stage-obvious.md) | implemented |
| `process/archive/documentation-map.md` | [2026-11-19-documentation-map.md](../../process/research/2026-11-19-documentation-map.md) | superseded |
| `product/archive/desktop-bridge-audit-and-foundation.md` | [2026-10-17-desktop-bridge-audit-and-foundation.md](../../product/research/2026-10-17-desktop-bridge-audit-and-foundation.md) | superseded |
| `product/archive/foundation-archive-readme.md` | [2026-10-17-foundation-archive-readme.md](../../product/research/2026-10-17-foundation-archive-readme.md) | superseded |
| `product/archive/free-edition.md` | [free-edition.md](../../product/plans/free-edition.md) | superseded |
| `product/archive/implementation-and-release-plan.md` | [implementation-and-release-plan.md](../../product/plans/implementation-and-release-plan.md) | superseded |
| `product/archive/implementation-guide.md` | [implementation-guide.md](../../product/plans/implementation-guide.md) | superseded |
| `product/archive/license.md` | [license.md](../../product/plans/license.md) | implemented |
| `product/archive/one-user-edition.md` | [one-user-edition.md](../../product/plans/one-user-edition.md) | superseded |
| `product/archive/path.md` | [path.md](../../product/plans/path.md) | superseded |
| `product/archive/product-and-platform-plan.md` | [product-and-platform-plan.md](../../product/plans/product-and-platform-plan.md) | superseded |
| `product/archive/program.md` | [program.md](../../product/plans/program.md) | superseded |
| `product/archive/roadmap.md` | [roadmap.md](../../product/plans/roadmap.md) | superseded |
| `product/archive/solo-release.md` | [solo-release.md](../../product/plans/solo-release.md) | implemented |
| `product/archive/standalone-build.md` | [standalone-build.md](../../product/plans/standalone-build.md) | superseded |
| `product/archive/vibe-coder.md` | [vibe-coder.md](../../product/plans/vibe-coder.md) | active |
| `security/archive/serde-json-security-20261208.md` | [serde-json-security-20261208.md](../../security/plans/serde-json-security-20261208.md) | implemented |
| `site/archive/landing.md` | [landing.md](../../site/plans/landing.md) | active |
| `site/archive/phone-fit.md` | [phone-fit.md](../../site/plans/phone-fit.md) | implemented |
| `ui/archive/browser-experience.md` | [browser-experience.md](../../ui/plans/browser-experience.md) | superseded |
| `ui/archive/home-dashboard.md` | [home-dashboard.md](../../ui/plans/home-dashboard.md) | implemented |
| `ui/archive/mobile-navigation.md` | [mobile-navigation.md](../../ui/plans/mobile-navigation.md) | implemented |
| `ui/archive/plan-phone-and-signals.md` | [plan-phone-and-signals.md](../../ui/plans/plan-phone-and-signals.md) | active |
| `ui/archive/spec-phone-app.md` | [spec-phone-app.md](../../ui/plans/spec-phone-app.md) | superseded |
| `ui/archive/ui-boundary-card.md` | [2026-11-29-ui-boundary-card.md](../../ui/research/2026-11-29-ui-boundary-card.md) | superseded |
