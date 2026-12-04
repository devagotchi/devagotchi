# Roadmap: AgenticFF, the phone, the browser, and the cloud edition

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-11-11: plan the software factory (AgenticFF), the mobile
  optimizations and the full browser experience, each moving towards starting the official
  cloud commercial version as its own repository with this one as a submodule.
- PR: not_created
- Branch / baseline: `increment-133/roadmap`, from `main` at `ed818cf`
- Objective: one page that says what is built, what comes next on each track, in what order,
  and what has to be true before the cloud repository starts.
- Non-goals: re-deciding anything already ruled (listed in each track's plan).

> **Order:** [the path](path.md) (2026-11-17) decides what comes next and what "done" means.
> The cloud lane below waits until every phase there is proven.

## The four tracks

| Track | Plan | Where it stands (main, `ed818cf`) | Next |
|---|---|---|---|
| AgenticFF, the software factory | [agenticff-factory.md](agenticff-factory.md) | Board, leases, handoffs, dependencies, ready queue, notes that reach agents, approvals and standing approvals, GitHub issues, 17 connectors, API keys; engine in `engine/hub/src/agenticff/`. F1 and F2 partly built; F3 to F8 not started | F1 finished, then F4: completion gated on checks |
| Phone | [mobile-experience.md](mobile-experience.md) | P1a to P1d done; tabs Overview, AgenticFF, Approvals, Machines, You; swipe between tabs; Go to sheet | P2a review queue, P2b live ticket activity |
| AI sessions on your machines | [ai-sessions.md](ai-sessions.md) | Not started; machines, operations, push and email exist to build on | S0 name the clients, S1 consent, S2 list sessions |
| AgenticFF as its own crate, on your Postgres and ClickHouse | [agenticff-crate.md](agenticff-crate.md) | `agenticff` and `platform/store` (A1); boards in the hub's Postgres schema, events to ClickHouse when configured | A2 its own migrations, A3 a separate Postgres, A4 both connections in `/admin` |
| Connections: outside services through the hub | [connections-gateway.md](connections-gateway.md) | X1 and X2 built: keys sealed, `connections` and `connection_call`. Increment 337 (local branch, not merged): X3 apps call with an API key that names their connections, X4 `email_send`, X5 Vaultix references, 27 services, the Svelte screen | X4 and X5 receipts against a real Resend and Vaultix, X6 Nomen, X7b OAuth connections, X8 Lovable both ways |
| Plugins for Claude, Codex and Grok | [plugins.md](plugins.md) | One marketplace in this repository: the `devagotchi` connector and skills, the `devagotchi-agenticff` hooks; validated and installed in throwaway Claude Code and Codex homes | G2 guided install on the hub, G3 views the API opens (MCP Apps), G4 live notices in Claude Code; then the 2026-11-18 list (VS Code, Codex, Claude Code, the terminal, Claude Desktop, ChatGPT Desktop) with a local UI, G11 to G15 |
| Full browser | [browser-experience.md](browser-experience.md) | The desktop shows the phone's single column with the tab bar at the bottom | B1 wide layout with a side rail, B2 board as columns |
| Vibe coder quality of life | [vibe-coder.md](vibe-coder.md) | Proposed 2026-11-15: twelve features (keys never in chat, checkpoints, phone approvals, stuck alerts, Lovable home first), each on an existing milestone | The operator picks |
| Cloud edition | [cloud-edition.md](cloud-edition.md) | Boundary written ([editions](../../docs/editions.md)); license FSL-1.1-ALv2; public image; `:latest` only for a stable tag; extension points in `engine/hub/src/extensions.rs`; no tag yet; no private repo | Operator tags `v0.1.0-alpha.1` after review, then C3: `shippinAI/devagotchi-cloud` with core as a submodule |

## Order

Two lanes run side by side; each item is one PR, merged on full green (standing rule).

1. **Core lane** (this repository): F1 → F4 → P2a with B1 → F2 → B2 → P2b → F3 → the rest.
   P2a and B1 share one review-queue data model, so they ship together.
2. **Cloud lane**: C1 (tag) and C2 (extension points, in this repository) can start now; C3
   (the private repository) right after C2 merges. C4 onwards waits for the gate below.

## Gate before cloud features (C4 onwards)

Kept from the [factory board plan](../../../docs/agenticff-factory-board-plan.md), "After this plan":
- F1 and F4 merged (the boundary and the completion gate); F2 and F3 may follow.
- Hosted-board tests green on real Postgres (CI `hub (postgres)` already does this).
- The compose stack passes `tests/deploy_scripts.sh` with ClickHouse in it (CI `hub (deploy scripts)`).
- A tagged pre-release (C1) the cloud repository pins.

## Decisions that are the operator's

| # | Decision | Recommendation | Blocks |
|---|---|---|---|
| D1 | Which GitHub organisation owns the private cloud repository | **Decided 2026-11-14: `shippinAI`.** The repository is not created yet | C3 |
| D2 | Billing provider | **Decided 2026-11-14: Stripe** (subscriptions, customer portal, webhooks). No billing code is in this repository | C4 |
| D3 | When to tag `v0.1.0-alpha.1` | Release notes are drafted. **The operator tags after review.** This change does not create or push the tag. A pre-release tag does not move `:latest` | C1 |
| D4 | Project marker: keep `.devagotchi/` or move to `.agenticff/` (factory plan decision 1) | Keep `.devagotchi/`, read `.agenticff/` too | F1 |
| D5 | What counts as verified (factory plan decision 3) | Every required check green, the reviewer is not the worker | F4 |

## Delivery

Implementation: plans only. Validation: `devagotchi ai check`. Push: not_verified.
PR: not_created. Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
