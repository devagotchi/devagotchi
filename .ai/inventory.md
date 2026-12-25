# Inventory: every document that states a goal, plan, decision, feature or rule

- Date: 2026-12-23. The operator asked for it that day: "properly first list all scattered notes
  and docs in the codebase", before anything moves.
- What was read: every Markdown file of this repository's tree at f7f77d75 (the rule examples
  aside), each rule's `rule.toml`, `.ai/`'s data files, the `agenticff` submodule at its pinned
  commit, the commercial repository's seven Markdown documents at its 0f8a121, and 32 notes held
  outside the repository (read only, never changed).
- How each status was decided: a document's front matter (`status`, `updated`, `superseded-by`),
  its dates, whether a later document, an accepted decision or the code replaces it, and what the
  code on main holds. Never a plan's own claim that it is done.
  - **live**: the current home of what it says.
  - **stale**: not replaced, but no longer true or no longer worked.
  - **superseded**: replaced by the document named, or done and kept as history.
  - **duplicate**: says what another document says; the one that stands is named.
- Homes are those after the taxonomy change of the same day: `.ai/<category>/` with
  `decisions/`, `plans/`, `research/`, `patterns/`, `contracts/` and `archive/` (ADR 0034),
  as corrected after the review of the same day (testing and security
  became categories; the category column follows the home). "stays" means the file keeps its path. "Folded" means its written part goes into its
  category's card.
- Paths are written as code, not as links, so this page has nothing to break when files move.
  The Path column and the evidence give each document's path at f7f77d75; the Home column, and
  the homes of the notes' topics, give its path after the move.
  This page is the record of 2026-12-23; `bebop map` keeps the cards current from then on.

## Duplicates and contradictions

Each: what disagrees, where, and which one stands and why.

1. **Feature status is kept in five places that disagree.** `docs/product.md` "What works today" (checked at 2b3feec), `docs/platform.md`'s Stands column (2fc1b757, 2026-12-18), `.ai/areas/product/vision-playback.md`'s Today column (2026-12-22), the statuses in `.ai/areas/product/commercial-launch.md`, and the POA&M's Status column.
   - Stands: The features table of `docs/product.md`, rewritten 2026-12-23 from evidence (a test or a CI job), stands; the others point at it. Example of the drift: `docs/platform.md` says feature flags are missing while the flags domain is on main (27e800d9).
2. **How work is delivered.** `AGENTS.md` (2026-12-16): "No branch, PR or worktree unless the operator asks"; ADR 0009 and the playback's ways of working: parallel agents, each in a worktree; a note held outside the repository: a short branch per change, merged on green.
   - Stands: `AGENTS.md` is the operator's latest written rule. The playback's D16 (open) recommends amending it to one worktree per parallel agent, pushed the same day; today's parallel work already runs that way.
3. **AgentHub's code.** `.ai/operator-rules.md` rules 5 and 6 (AgentHub is its own thing; old code is merged one by one, not re-authored); POA&M 84 (carry the Go AgentHub's last eleven commits' features into core); a note held outside the repository (2026-12-04: the Go clone is not absorbed now).
   - Stands: POA&M 84 holds, on the operator's later words (2026-12-19: "agenthub and agenticFF where the same thing"), read as carrying features and screens, not code (playback D10, open). The operator rules stand as his words; only he edits them.
4. **Where the chat lives.** ADR 0007 and `.ai/areas/product/editions.md`'s Cloud row: "enterprise chat" in the commercial repository; `.ai/areas/product/chat-space.md` D1: the chat of one environment is core's.
   - Stands: ADR 0007 holds until ADR 0026 (reserved for this, not written) is written and accepted (playback D7).
5. **How long the claim link lives.** `.ai/areas/deploy/ai-operated-deployment.md` (its S-rows and A3: 24 hours); ADR 0020, `deploy/SETUP.md` rule 4 and POA&M 87: one hour, single use.
   - Stands: One hour holds (the operator, 2026-12-22; ADR 0020 accepted). The playback's collision table still says SETUP.md says 24 hours; SETUP.md already says one hour.
6. **Who a self-hosted hub serves.** `.ai/archive/product/free-edition.md` R4 and a note held outside the repository (2026-11-18: it must not offer managing other users); `docs/product.md` "Editions" (2026-11-20: one environment is not one account).
   - Stands: 2026-11-20 holds, the later words.
7. **The task-graph contract, twice.** `docs/task-graph-and-mesh-contract.md` and `apps/website/public/reference/task-graph-and-mesh-contract.md`, the same text (2026-10-17, a proposal).
   - Stands: Neither is live. The docs copy goes to the archive; the website copy goes with `apps/website` (POA&M 114).
8. **The October absorption plans, in two repositories.** `agenticff/.ai/dev/plans/october-audit-history.md`, `-board-configuration.md`, `-shared-workflows.md`, `-task-search.md` (AgenticFF's own repository) and `.ai/archive/hub-agenticff/october-*.md` (this one): the same four restorations, told from each side.
   - Stands: AgenticFF's copies stay in its own repository; the hub's copies are the history here. Neither is live.
9. **Two cards for `ui/`.** `ui/.ai/README.md` (the program's §8 card) and `.ai/areas/ui/README.md`.
   - Stands: The area card holds: ADR 0025 point 2 superseded the program's §8.
10. **Identity, told five times.** `docs/identity.md` (2026-11-15, the removed `auth.mode devagotchi`), `docs/auth.md` (`auth.mode hub`), `docs/plan/hub-auth-and-identity.md` (a plan of 2026-11-15), `.ai/patterns/identity-and-config.md`, `.ai/areas/hub-identity/*`.
   - Stands: ADRs 0006 (proposed) and 0020 (accepted) decide; the identity plan holds the work; the pattern holds how; `docs/auth.md` is the reference. `docs/identity.md` and the old plan go to the archive.
11. **Desktop Commander, told six times.** `docs/desktop-commander-teardown.md`, `docs/desktop-commander-user-evidence.md`, `docs/parity/desktop-commander.md`, `.ai/areas/machine-engine/desktop-commander-gaps.md`, `.ai/archive/machine-engine/desktop-commander-parity-plan.md`, `.ai/areas/ui/launch-ui-research.md`.
   - Stands: The teardown and the user evidence are research; the gaps are the live research; the parity page is evidence; the parity plan is history. Each moves to the machines category, the launch research stays with the UI.
12. **The suffix for chosen names.** cloud-edition decision 3 named a second suffix an agent had proposed, which the operator called out; the operator, 2026-12-22: `.devagotchi.com` now, `shippin.to` later; a note held outside the repository still credits him with the agent's suffix.
   - Stands: His words hold (cloud-edition corrected 2026-12-22). The two code comments the plans-recovered note named are gone at f7f77d75.
13. **Which service is the commercial one.** `deploy/shippin/README.md` and `docs/security-baseline.md` name an earlier hosted deployment inside Shippin's workspaces; ADR 0007 and the operator (2026-12-10): the hosted service is Devagotchi's own, powered by Shippin.
   - Stands: ADR 0007 holds.
14. **Feature flags.** `docs/platform.md`: "Feature flags: Missing"; main: `engine/hub/src/flags/` (27e800d9, ADR 0027's 0027-a and 0027-b).
   - Stands: The code holds.
15. **"On a branch, not pushed" for work on main.** `docs/platform.md`'s addresses, Bootstrap and Identity rows; POA&M 87 and 109; ADR 0027's header on ADR 0020; the playback's 0020 row; all say the work sits on a branch.
   - Stands: Main holds: ADR 0011's hosts and ADR 0020's built-in account and onboarding are on main at f7f77d75.
16. **Sprints or milestones.** the POA&M's sprint table (Sprints 0 to 9, 2026-12-19); the playback's milestones M1 to M6 (2026-12-22), its D1 unanswered.
   - Stands: The POA&M is the work order (ADR 0009). From 2026-12-23 its rows are grouped by milestone, the base camp first, as the operator asked; the sprint column keeps the dates set on 2026-12-19.
17. **Where multi-tenancy lives, and who owns the commercial repository.** the commercial repository's `docs/vision.md` (multi-tenancy outside core's default build); the code (the `tenancy` domain in core's default build, organization audit finding 3); notes held outside the repository name the commercial repository's earlier owner.
   - Stands: ADR 0007 is the target and the code is today's fact (its M2 not done). The repository moved to the devagotchi organisation on 2026-12-10 (the commercial repository's README, ADR 0007).
18. **The install id.** a note held outside the repository (2026-12-05: no persistent install id); `docs/telemetry.md` and `docs/product.md` intent 5 (2026-12-22: a stable random install id, resettable).
   - Stands: 2026-12-22 holds; the note records the change itself.
19. **Lists of what is next beside the POA&M.** `.ai/areas/product/roadmap.md` (work order, 2026-12-12), `.ai/areas/product/program.md` (work order, 2026-12-04), `.ai/areas/product/commercial-launch.md` (work order, 2026-12-22), the POA&M.
   - Stands: The POA&M holds (ADR 0025 point 6). Commercial-launch stays the detail its rows cite; the roadmap's and the program's orders are history.
20. **The root router sends agents to superseded plans.** `AGENTS.md`: "Read the task, relevant code and implementation plan" (`docs/implementation-and-release-plan.md`) and "Product/platform decisions" (`docs/product-and-platform-plan.md`); ADR 0025 point 5: the root `AGENTS.md` links no plan in `docs/`.
   - Stands: ADR 0025 holds; both plans are superseded by the POA&M and `docs/product.md`.
21. **What the product leads with.** `README.md` (2026-11-22: the central point for a solo developer, a self-hosted Desktop Commander); `docs/product.md` intent 1 (2026-12-19: the hosted service is the priority).
   - Stands: `docs/product.md` holds.
22. **Which phone first.** `docs/product.md` "Where it runs" and `.ai/areas/ui/mobile-experience.md` (the operator, 2026-12-22: "android for now"); POA&M 14 and 82 (an iPhone and an Android phone together).
   - Stands: Android first holds; the playback's rec-b waits to change rows 14 and 82.
23. **Whether the server is a test or production.** a note held outside the repository (2026-11-10: the hosted hub is a test deployment); `docs/product.md` intent 2 (2026-12-19: the server being worked on becomes production in place).
   - Stands: Intent 2 holds, inside the alpha stage of `.ai/project.json`: one server, promoted in place, nothing in production yet.
24. **Asking before acting.** `.ai/operator-rules.md` rule 1 (no action that has not been discussed) and `AGENTS.md` (new ADRs through the approved component); the operator, 2026-12-22, as a note held outside the repository and ADR 0027's header record it: build on the recommended answer and record it.
   - Stands: The later words hold for choices inside an agreed item; rule 1's open question (fix a collision on sight, or report first) is still his.
25. **Orders of work outside the POA&M.** two notes held outside the repository (2026-12-06 and 2026-12-07 orders); the POA&M (2026-12-19).
   - Stands: The POA&M holds; the notes are history.
26. **The operator rules' collision table.** `.ai/operator-rules.md` "Known collisions" (2026-11-23): the hub's pages in Rust strings with hand-written CSS, AgentHub's pages inside the hub.
   - Stands: Partly overtaken: ColdLight and its token build exist (ADRs 0012 to 0019) while 64 Rust pages remain (POA&M 26). Only the operator edits the page.
27. **Decision number 0026** (resolved). The chat-space plan and the playback reserve 0026 for where the chat lives; no 0026 file exists. The provisioning decisions arrived on main on 2026-12-23 as ADRs 0028 to 0033 (49572f68).
   - Stands: 0026 stays reserved for the chat (D7); numbers are taken from the files on main at the moment of the commit.
28. **A how-to that leans on an archived plan.** `deploy/linux/README.md` cites "plan §11b" of `docs/product-and-platform-plan.md`.
   - Stands: The plan is superseded; the README is stale until its steps are read against `install-devagotchi.sh`.
29. **The hub's README.** `engine/hub/README.md` (1,272 lines, last dated 2026-11-02, "plan §11a"); ADR 0025's routers (40 lines in a boundary) and the generated `docs/map.md`.
   - Stands: ADR 0025 and the map hold; the README is stale.

## The documents

### `.ai/`, its top level

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `.ai/README.md` | router | process | live: the router of `.ai/`; its areas list is generated | stays (its generated list becomes the categories) |
| `.ai/lexicon.yaml` | rule | process | live: the words used here | stays |
| `.ai/operator-rules.md` | rule | process | live: the operator's own rules (2026-11-23), above every other file; its "Known collisions" table is partly overtaken (ColdLight and its tokens exist; AgenticFF is a submodule) | stays (only the operator edits it) |
| `.ai/poam.md` | plan | process | live: the one work order (ADR 0009, ADR 0025 point 6); several rows say "branch `onboarding`, not pushed" for work on main at f7f77d75 (87, 109) | stays |
| `.ai/project.json` | reference | process | live: the stage, `alpha` | stays |

### `.ai/areas/`: live plans and research, by area

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `.ai/areas/deploy/README.md` | router | deployment | live: the area card; its lists generated by `bebop map` | folded into `.ai/deployment/README.md` |
| `.ai/areas/deploy/ai-operated-deployment.md` | plan | deployment | live (front matter active, updated 2026-12-19); its S-rows still say the claim link lives 24 hours (contradiction 5) | `.ai/deployment/plans/ai-operated-deployment.md` |
| `.ai/areas/deploy/operator-controlled-updates.md` | plan | deployment | live (front matter active, updated 2026-12-21) | `.ai/deployment/plans/operator-controlled-updates.md` |
| `.ai/areas/devtool/README.md` | router | engine | live: the area card; its lists generated by `bebop map` | folded into `.ai/engine/README.md` |
| `.ai/areas/devtool/authoring-framework.md` | plan | engine | live (front matter active, updated 2026-12-21) | `.ai/engine/plans/authoring-framework.md` |
| `.ai/areas/hub-agenticff/README.md` | router | agenticff | live: the area card; its lists generated by `bebop map` | folded into `.ai/agenticff/README.md` |
| `.ai/areas/hub-agenticff/agenticff-factory-flow.md` | plan | agenticff | live (front matter active, updated 2026-12-19) | `.ai/agenticff/plans/agenticff-factory-flow.md` |
| `.ai/areas/hub-client-catalog/README.md` | router | clients | live: the area card; its lists generated by `bebop map` | folded into `.ai/clients/README.md` |
| `.ai/areas/hub-client-catalog/plugins.md` | plan | clients | live (front matter active, updated 2026-12-22) | `.ai/clients/plans/plugins.md` |
| `.ai/areas/hub-connections/README.md` | router | connections | live: the area card; its lists generated by `bebop map` | folded into `.ai/connections/README.md` |
| `.ai/areas/hub-connections/connections-gateway.md` | plan | connections | live (front matter active, updated 2026-12-22) | `.ai/connections/plans/connections-gateway.md` |
| `.ai/areas/hub-events/README.md` | router | engine | live: the area card; its lists generated by `bebop map` | folded into `.ai/engine/README.md` |
| `.ai/areas/hub-events/sessions-and-events.md` | plan | engine | live (front matter active, updated 2026-12-15) | `.ai/engine/plans/sessions-and-events.md` |
| `.ai/areas/hub-hosts/README.md` | router | deployment | live: the area card; its lists generated by `bebop map` | folded into `.ai/deployment/README.md` |
| `.ai/areas/hub-identity/README.md` | router | identity | live: the area card; its lists generated by `bebop map` | folded into `.ai/identity/README.md` |
| `.ai/areas/hub-identity/ai-identity-at-connect.md` | plan | identity | live (front matter active, updated 2026-12-13) | `.ai/identity/plans/ai-identity-at-connect.md` |
| `.ai/areas/hub-identity/identity.md` | plan | identity | live (front matter active, updated 2026-12-22) | `.ai/identity/plans/identity.md` |
| `.ai/areas/hub-identity/sign-in-and-sessions.md` | plan | identity | live (front matter active, updated 2026-12-15) | `.ai/identity/plans/sign-in-and-sessions.md` |
| `.ai/areas/hub-knowledge/README.md` | router | ui | live: the area card; its lists generated by `bebop map` | folded into `.ai/ui/README.md` |
| `.ai/areas/hub-knowledge/knowledge.md` | plan | ui | live (front matter active, updated 2026-12-04) | `.ai/ui/plans/knowledge-beside-the-screens.md` |
| `.ai/areas/hub-providers/README.md` | router | ops | live: the area card; its lists generated by `bebop map` | folded into `.ai/ops/README.md` |
| `.ai/areas/hub-providers/platform-foundations.md` | plan | ops | live (front matter active, updated 2026-12-22) | `.ai/ops/plans/platform-foundations.md` |
| `.ai/areas/hub-tenancy/README.md` | router | commercial | live: the area card; its lists generated by `bebop map` | folded into `.ai/commercial/README.md` |
| `.ai/areas/hub-tenancy/billing.md` | plan | commercial | live (front matter active, updated 2026-12-11) | `.ai/commercial/plans/billing.md` |
| `.ai/areas/hub-tenancy/tenancy-to-cloud.md` | plan | commercial | live (front matter active, updated 2026-12-21) | `.ai/commercial/plans/tenancy-to-cloud.md` |
| `.ai/areas/machine-engine/README.md` | router | machines | live: the area card; its lists generated by `bebop map` | folded into `.ai/machines/README.md` |
| `.ai/areas/machine-engine/desktop-commander-gaps.md` | research | machines | live (front matter active, updated 2026-12-05) | `.ai/machines/research/2026-12-05-desktop-commander-gaps.md` |
| `.ai/areas/product/README.md` | router | product | live: the area card; its lists generated by `bebop map` | folded into `.ai/product/README.md` |
| `.ai/areas/product/chat-space.md` | plan | product | live (front matter proposed, updated 2026-12-22) | `.ai/product/plans/chat-space.md` |
| `.ai/areas/product/cloud-edition.md` | plan | commercial | live (front matter active, updated 2026-12-22) | `.ai/commercial/plans/cloud-edition.md` |
| `.ai/areas/product/commercial-launch.md` | plan | product | live (front matter active, updated 2026-12-22) | `.ai/product/plans/commercial-launch.md` |
| `.ai/areas/product/editions.md` | decision | commercial | live (front matter active, updated 2026-12-22) | `.ai/commercial/plans/editions.md` |
| `.ai/areas/product/gates-inventory-2026-12-22.md` | research | ops | live (front matter active, updated 2026-12-22) | `.ai/ops/research/2026-12-22-gates-inventory.md` |
| `.ai/areas/product/organization-audit-2026-12-22.md` | research | engine | live (front matter active, updated 2026-12-22) | `.ai/engine/research/2026-12-22-organization-audit.md` |
| `.ai/areas/product/plans-recovered-2026-12-22.md` | research | product | live (front matter active, updated 2026-12-22); its item 15 (two code comments with the withdrawn suffix) no longer holds: none left at f7f77d75 | `.ai/product/research/2026-12-22-plans-recovered.md` |
| `.ai/areas/product/program.md` | plan | product | superseded: front matter active but updated 2026-12-04; its order is replaced by the POA&M (2026-12-19) and its §8 by ADR 0025; archived with `superseded-by: .ai/poam.md` | `.ai/product/archive/program.md` |
| `.ai/areas/product/roadmap.md` | plan | product | superseded: a second list of what is next beside the POA&M (ADR 0025 point 6); front matter active, updated 2026-12-12; archived with `superseded-by: .ai/poam.md` | `.ai/product/archive/roadmap.md` |
| `.ai/areas/product/vision-playback.md` | plan | product | live (front matter proposed, updated 2026-12-22); some lines are overtaken: ADR 0020 is on main, SETUP.md says one hour | `.ai/product/plans/vision-playback.md` |
| `.ai/areas/ui/README.md` | router | ui | live: the area card; its lists generated by `bebop map` | folded into `.ai/ui/README.md` |
| `.ai/areas/ui/components.md` | plan | ui | live (front matter active, updated 2026-12-21) | `.ai/ui/plans/components.md` |
| `.ai/areas/ui/launch-ui-research.md` | research | ui | live (front matter active, updated 2026-12-12) | `.ai/ui/research/2026-12-12-launch-ui.md` |
| `.ai/areas/ui/launch-ui.md` | plan | ui | live (front matter active, updated 2026-12-19) | `.ai/ui/plans/launch-ui.md` |
| `.ai/areas/ui/mobile-experience.md` | plan | ui | live (front matter active, updated 2026-12-22) | `.ai/ui/plans/mobile-experience.md` |
| `.ai/areas/ui/operator-console.md` | plan | ops | live (front matter active, updated 2026-12-22) | `.ai/ops/plans/operator-console.md` |
| `.ai/areas/ui/ui-audit-2026-12-22.md` | research | ui | live (front matter active, updated 2026-12-22) | `.ai/ui/research/2026-12-22-ui-audit.md` |

### `.ai/decisions/`: the decision log

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `.ai/decisions/0001-hosted-board-postgres-and-clickhouse.md` | decision | agenticff | live: accepted 2026-11-09 | `.ai/agenticff/decisions/0001-hosted-board-postgres-and-clickhouse.md` |
| `.ai/decisions/0002-bound-board-offline-cache-and-queued-drafts.md` | decision | agenticff | live: accepted 2026-11-09, superseded in part by ADR 0005 | `.ai/agenticff/decisions/0002-bound-board-offline-cache-and-queued-drafts.md` |
| `.ai/decisions/0003-hosting-pooled-free-per-instance-paid.md` | decision | commercial | live: accepted 2026-11-15 | `.ai/commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md` |
| `.ai/decisions/0004-optional-cache-dragonfly.md` | decision | engine | live: accepted 2026-11-15 | `.ai/engine/decisions/0004-optional-cache-dragonfly.md` |
| `.ai/decisions/0005-agenticff-postgres-everywhere.md` | decision | agenticff | live: accepted 2026-11-15 | `.ai/agenticff/decisions/0005-agenticff-postgres-everywhere.md` |
| `.ai/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md` | decision | identity | live: proposed, awaiting the operator's acceptance; code already depends on it | `.ai/identity/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md` |
| `.ai/decisions/0007-core-and-enterprise-boundary.md` | decision | commercial | live: accepted 2026-12-07 | `.ai/commercial/decisions/0007-core-and-enterprise-boundary.md` |
| `.ai/decisions/0008-one-account-one-session-list-one-event-stream.md` | decision | engine | live: proposed, awaiting the operator's acceptance; code already depends on it | `.ai/engine/decisions/0008-one-account-one-session-list-one-event-stream.md` |
| `.ai/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md` | decision | process | live: accepted 2026-12-21 | `.ai/process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md` |
| `.ai/decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md` | decision | deployment | live: accepted 2026-12-21 | `.ai/deployment/decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md` |
| `.ai/decisions/0011-paths-are-the-boundaries-names-are-aliases.md` | decision | deployment | live: accepted 2026-12-21 | `.ai/deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md` |
| `.ai/decisions/0012-the-original-coldlight-is-absorbed-not-reinvented.md` | decision | ui | live: accepted 2026-12-22 | `.ai/ui/decisions/0012-the-original-coldlight-is-absorbed-not-reinvented.md` |
| `.ai/decisions/0013-one-ui-fabric-tokens-recipes-components-sections-templates-pages.md` | decision | ui | live: accepted 2026-12-22 | `.ai/ui/decisions/0013-one-ui-fabric-tokens-recipes-components-sections-templates-pages.md` |
| `.ai/decisions/0014-visual-families-and-backdrops-are-chosen-by-scope-as-token-data.md` | decision | ui | live: accepted 2026-12-22 | `.ai/ui/decisions/0014-visual-families-and-backdrops-are-chosen-by-scope-as-token-data.md` |
| `.ai/decisions/0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md` | decision | ui | live: accepted 2026-12-22 | `.ai/ui/decisions/0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md` |
| `.ai/decisions/0016-every-control-answers-a-hand-and-delight-is-rationed.md` | decision | ui | live: accepted 2026-12-22 | `.ai/ui/decisions/0016-every-control-answers-a-hand-and-delight-is-rationed.md` |
| `.ai/decisions/0017-the-ui-takes-actions-events-and-intents-as-typed-signals-only.md` | decision | ui | live: accepted 2026-12-22 | `.ai/ui/decisions/0017-the-ui-takes-actions-events-and-intents-as-typed-signals-only.md` |
| `.ai/decisions/0018-stories-first-are-the-look-and-accessibility-baseline.md` | decision | ui | live: accepted 2026-12-22 | `.ai/ui/decisions/0018-stories-first-are-the-look-and-accessibility-baseline.md` |
| `.ai/decisions/0019-one-phone-shell-the-portal-with-the-assistant-as-one-surface.md` | decision | ui | live: accepted 2026-12-22 | `.ai/ui/decisions/0019-one-phone-shell-the-portal-with-the-assistant-as-one-surface.md` |
| `.ai/decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md` | decision | identity | live: accepted 2026-12-22 | `.ai/identity/decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md` |
| `.ai/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md` | decision | engine | live: accepted 2026-12-22 | `.ai/engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md` |
| `.ai/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md` | decision | engine | live: accepted 2026-12-22 | `.ai/engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md` |
| `.ai/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md` | decision | engine | live: accepted 2026-12-22 | `.ai/engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md` |
| `.ai/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md` | decision | engine | live: accepted 2026-12-22 | `.ai/engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md` |
| `.ai/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md` | decision | process | live: accepted 2026-12-22 | `.ai/process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md` |
| `.ai/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md` | decision | ops | live: accepted 2026-12-22; its line "ADR 0020 (accepted, on branch onboarding, not yet on main)" is overtaken: 0020 is on main | `.ai/ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md` |

### `.ai/patterns/`: how code is written

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `.ai/patterns/README.md` | pattern | engine | live: the shared rules G1 to G10 and the patterns' index | `.ai/engine/patterns/shared-rules.md` |
| `.ai/patterns/api.md` | pattern | engine | live: how this code is written today (last commit 2026-12-23) | `.ai/engine/patterns/api.md` |
| `.ai/patterns/board-operations.md` | pattern | agenticff | live: how this code is written today (last commit 2026-12-21) | `.ai/agenticff/patterns/board-operations.md` |
| `.ai/patterns/connectors.md` | pattern | clients | live: how this code is written today (last commit 2026-11-24) | `.ai/clients/patterns/connectors.md` |
| `.ai/patterns/documents.md` | pattern | machines | live: how this code is written today (last commit 2026-12-21) | `.ai/machines/patterns/documents.md` |
| `.ai/patterns/domain-template/*.rs (the nine template files)` | pattern | engine | live: the template `bebop new domain` writes from | `.ai/engine/contracts/domain-template/` |
| `.ai/patterns/domain-template/README.md` | pattern | engine | live: how this code is written today (last commit 2026-12-21) | `.ai/engine/contracts/domain-template/README.md` |
| `.ai/patterns/hub-pages.md` | pattern | ui | live: how this code is written today (last commit 2026-12-21) | `.ai/ui/patterns/hub-pages.md` |
| `.ai/patterns/identity-and-config.md` | pattern | identity | live: how this code is written today (last commit 2026-12-21) | `.ai/identity/patterns/identity-and-config.md` |
| `.ai/patterns/integration.md` | pattern | ops | live: how this code is written today (last commit 2026-12-21) | `.ai/ops/patterns/integration.md` |
| `.ai/patterns/knowledge.md` | pattern | ui | live: how this code is written today (last commit 2026-12-16) | `.ai/ui/patterns/knowledge.md` |
| `.ai/patterns/layout.md` | pattern | engine | live: how this code is written today (last commit 2026-12-23) | `.ai/engine/patterns/layout.md` |
| `.ai/patterns/link.md` | pattern | machines | live: how this code is written today (last commit 2026-12-21) | `.ai/machines/patterns/link.md` |
| `.ai/patterns/machine-capability.md` | pattern | machines | live: how this code is written today (last commit 2026-12-21) | `.ai/machines/patterns/machine-capability.md` |
| `.ai/patterns/mcp-tools.md` | pattern | clients | live: how this code is written today (last commit 2026-12-21) | `.ai/clients/patterns/mcp-tools.md` |
| `.ai/patterns/measurement.md` | pattern | ops | live: how this code is written today (last commit 2026-12-23) | `.ai/ops/patterns/measurement.md` |
| `.ai/patterns/persistence.md` | pattern | engine | live: how this code is written today (last commit 2026-12-21) | `.ai/engine/patterns/persistence.md` |
| `.ai/patterns/tests-and-ci.md` | pattern | testing | live: how this code is written today (last commit 2026-12-22) | `.ai/testing/patterns/tests-and-ci.md` |
| `.ai/patterns/ui.md` | pattern | ui | live: how this code is written today (last commit 2026-12-23) | `.ai/ui/patterns/ui.md` |

### `.ai/process/`: how work flows

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `.ai/process/adapters.md` | rule | process | live: a delivery contract (last commit 2026-12-21) | `.ai/process/patterns/adapters.md` |
| `.ai/process/capture-event.schema.json` | rule | process | live: DG-CAPTURE-1's event schema | `.ai/process/contracts/capture-event.schema.json` |
| `.ai/process/capture.md` | rule | process | live: a delivery contract (last commit 2026-12-21) | `.ai/process/patterns/capture.md` |
| `.ai/process/cross-project-training-standard.md` | research | process | live: research checked 2026-11-10, a recommended design | `.ai/process/research/2026-11-10-cross-project-training-standard.md` |
| `.ai/process/evaluations.json` | rule | process | live: the delivery evaluations | `.ai/process/contracts/evaluations.json` |
| `.ai/process/lifecycle.md` | rule | process | live: a delivery contract (last commit 2026-12-21) | `.ai/process/patterns/lifecycle.md` |
| `.ai/process/plan-template.md` | pattern | process | live: the plan template | `.ai/process/patterns/plan-template.md` |
| `.ai/process/retry-lifecycle.md` | rule | machines | live: DG-RETRY-1, the broker's retry lifecycle | `.ai/machines/patterns/retry-lifecycle.md` |
| `.ai/process/workflow.md` | rule | process | live: a delivery contract (last commit 2026-12-21) | `.ai/process/patterns/workflow.md` |

### `.ai/rules/`: what bebop enforces

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `.ai/rules/boundary/hosting-through-the-seam/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-12-21) | stays |
| `.ai/rules/build/members-in-image-context/rule.toml` | rule | deployment | live: enforced by bebop (last commit 2026-11-27) | stays |
| `.ai/rules/docs/area-cards-current/rule.toml` | rule | process | live: enforced by bebop (last commit 2026-12-21) | stays; its scope follows the taxonomy |
| `.ai/rules/docs/decision-records/rule.toml` | rule | process | live: enforced by bebop (last commit 2026-12-21) | stays; its scope follows the taxonomy |
| `.ai/rules/docs/front-matter/rule.toml` | rule | process | live: enforced by bebop (last commit 2026-12-21) | stays; its scope follows the taxonomy |
| `.ai/rules/docs/links-resolve/rule.toml` | rule | process | live: enforced by bebop (last commit 2026-12-21) | stays; its scope follows the taxonomy |
| `.ai/rules/docs/live-not-on-archive/rule.toml` | rule | process | live: enforced by bebop (last commit 2026-12-21) | stays; its scope follows the taxonomy |
| `.ai/rules/layout/file-size-cap/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-11-29) | stays |
| `.ai/rules/layout/module-home/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-11-29) | stays |
| `.ai/rules/layout/tests-with-their-domain/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-12-20) | stays |
| `.ai/rules/naming/crate-name-matches-folder/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-11-29) | stays |
| `.ai/rules/naming/domain-role-files/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-11-27) | stays |
| `.ai/rules/naming/folder-case/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-11-27) | stays |
| `.ai/rules/naming/forbidden-folder-names/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-11-27) | stays |
| `.ai/rules/naming/layer-folders/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-11-29) | stays |
| `.ai/rules/naming/table-prefix/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-12-23) | stays |
| `.ai/rules/shape/front-door/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-12-21) | stays |
| `.ai/rules/shape/tests-per-subject/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-12-13) | stays |
| `.ai/rules/shape/typed-api-listed/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-12-13) | stays |
| `.ai/rules/shape/typed-api/rule.toml` | rule | engine | live: enforced by bebop (last commit 2026-12-13) | stays |

### `.ai/archive/`: done, superseded and stale

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `.ai/archive/agenticff/absorb-preserved-sources.md` | plan | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-12-04) | `.ai/agenticff/archive/absorb-preserved-sources.md` |
| `.ai/archive/agenticff/absorption/README.md` | research | agenticff | superseded (updated 2026-12-04) | `.ai/agenticff/archive/absorption/2026-12-04-preserved-source-inventory.md` |
| `.ai/archive/agenticff/absorption/a01-review.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a01-review.md` |
| `.ai/archive/agenticff/absorption/a01-selection.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a01-selection.md` |
| `.ai/archive/agenticff/absorption/a02-review.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a02-review.md` |
| `.ai/archive/agenticff/absorption/a03-aggregate.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a03-aggregate.md` |
| `.ai/archive/agenticff/absorption/a03-cli-retries.md` | plan | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-20) | `.ai/agenticff/archive/absorption/a03-cli-retries.md` |
| `.ai/archive/agenticff/absorption/a03-configuration.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a03-configuration.md` |
| `.ai/archive/agenticff/absorption/a03-http.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a03-http.md` |
| `.ai/archive/agenticff/absorption/a03-principals.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a03-principals.md` |
| `.ai/archive/agenticff/absorption/a03-projects.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a03-projects.md` |
| `.ai/archive/agenticff/absorption/a03-review.md` | history | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a03-review.md` |
| `.ai/archive/agenticff/absorption/a04-access.md` | plan | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a04-access.md` |
| `.ai/archive/agenticff/absorption/a05-catalog.md` | plan | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/a05-catalog.md` |
| `.ai/archive/agenticff/absorption/branch-execution.md` | plan | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/branch-execution.md` |
| `.ai/archive/agenticff/absorption/implementation.md` | plan | agenticff | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/agenticff/archive/absorption/implementation.md` |
| `.ai/archive/agenticff/absorption/s1 to s5 `-files.json` and `-surfaces.json` (ten files)` | history | agenticff | superseded: the preserved sources' manifests (2026-11-29) | `.ai/agenticff/archive/absorption/` |
| `.ai/archive/agenticff/agenticff-crate.md` | plan | agenticff | stale (front matter, updated 2026-11-29) | `.ai/agenticff/archive/agenticff-crate.md` |
| `.ai/archive/agenticff/agenticff-factory.md` | plan | agenticff | stale (front matter, updated 2026-11-29) | `.ai/agenticff/archive/agenticff-factory.md` |
| `.ai/archive/agenticff/board-operations-b3.md` | plan | agenticff | superseded: done 2026-11-29, kept as history | `.ai/agenticff/archive/board-operations-b3.md` |
| `.ai/archive/agenticff/october-registered-agents.md` | history | agenticff | superseded: superseded-by `.ai/archive/agenticff/absorption/implementation.md` (updated 2026-11-29) | `.ai/agenticff/archive/october-registered-agents.md` |
| `.ai/archive/ci/ci-macos-intel-postgres.md` | plan | deployment | superseded: done 2026-12-11, kept as history | `.ai/deployment/archive/ci-macos-intel-postgres.md` |
| `.ai/archive/ci/main-builds.md` | plan | deployment | superseded: done 2026-11-24, kept as history | `.ai/deployment/archive/main-builds.md` |
| `.ai/archive/ci/serde-json-security-20261208.md` | plan | security | superseded: done 2026-12-10, kept as history | `.ai/security/archive/serde-json-security-20261208.md` |
| `.ai/archive/ci/tell-the-hosted-edition.md` | plan | deployment | superseded: done 2026-12-11, kept as history | `.ai/deployment/archive/tell-the-hosted-edition.md` |
| `.ai/archive/ci/windows-free-port.md` | plan | deployment | superseded: done 2026-12-11, kept as history | `.ai/deployment/archive/windows-free-port.md` |
| `.ai/archive/deploy/mirror-fallback.md` | plan | deployment | superseded: done 2026-11-11, kept as history | `.ai/deployment/archive/mirror-fallback.md` |
| `.ai/archive/deploy/self-hosted-and-provenance.md` | plan | deployment | stale (front matter, updated 2026-11-24) | `.ai/deployment/archive/self-hosted-and-provenance.md` |
| `.ai/archive/deploy/server-baseline.md` | plan | deployment | superseded: superseded-by `.ai/areas/deploy/ai-operated-deployment.md` (updated 2026-11-29) | `.ai/deployment/archive/server-baseline.md` |
| `.ai/archive/deploy/v0.1-release-readiness.md` | plan | deployment | superseded: superseded-by `.ai/archive/product/solo-release.md` (updated 2026-11-29) | `.ai/deployment/archive/v0.1-release-readiness.md` |
| `.ai/archive/devtool/alpha-stage-obvious.md` | plan | process | superseded: done 2026-11-10, kept as history | `.ai/process/archive/alpha-stage-obvious.md` |
| `.ai/archive/devtool/documentation-map.md` | history | process | superseded: superseded-by `.ai/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md` (updated 2026-11-19) | `.ai/process/archive/documentation-map.md` |
| `.ai/archive/devtool/rewrite.md` | plan | engine | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/engine/archive/rewrite.md` |
| `.ai/archive/devtool/structure-cleanup-map.md` | research | engine | superseded (it maps main 5104f35 of 2026-11-16; updated 2026-11-29) | `.ai/engine/archive/2026-11-16-structure-cleanup-map.md` |
| `.ai/archive/devtool/structure-cleanup.md` | plan | engine | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/engine/archive/structure-cleanup.md` |
| `.ai/archive/hub-agenticff/agenticff-module.md` | plan | agenticff | superseded: superseded-by `.ai/archive/agenticff/agenticff-crate.md` (updated 2026-11-29) | `.ai/agenticff/archive/agenticff-module.md` |
| `.ai/archive/hub-agenticff/notes-that-reach-them.md` | plan | agenticff | superseded: done 2026-11-10, kept as history | `.ai/agenticff/archive/notes-that-reach-them.md` |
| `.ai/archive/hub-agenticff/october-audit-history.md` | history | agenticff | superseded: done 2026-11-29, kept as history | `.ai/agenticff/archive/october-audit-history.md` |
| `.ai/archive/hub-agenticff/october-board-configuration.md` | history | agenticff | superseded: done 2026-11-29, kept as history | `.ai/agenticff/archive/october-board-configuration.md` |
| `.ai/archive/hub-agenticff/october-shared-workflows.md` | history | agenticff | superseded: done 2026-11-29, kept as history | `.ai/agenticff/archive/october-shared-workflows.md` |
| `.ai/archive/hub-agenticff/october-task-search.md` | history | agenticff | superseded: done 2026-11-29, kept as history | `.ai/agenticff/archive/october-task-search.md` |
| `.ai/archive/hub-authz/staff-roles.md` | plan | identity | superseded: done 2026-12-10, kept as history | `.ai/identity/archive/staff-roles.md` |
| `.ai/archive/hub-client-catalog/connectors.md` | plan | clients | superseded: done 2026-11-24, kept as history | `.ai/clients/archive/connectors-plan.md` |
| `.ai/archive/hub-feedback/telemetry-and-feedback.md` | plan | ops | superseded: done 2026-12-06, kept as history | `.ai/ops/archive/telemetry-and-feedback.md` |
| `.ai/archive/hub-identity/api-keys.md` | plan | identity | superseded: done 2026-12-04, kept as history | `.ai/identity/archive/api-keys.md` |
| `.ai/archive/hub-identity/connect-scopes-and-guest-merge.md` | plan | identity | superseded: done 2026-12-03, kept as history | `.ai/identity/archive/connect-scopes-and-guest-merge.md` |
| `.ai/archive/hub-identity/dormancy-and-reauth.md` | plan | identity | stale (front matter, updated 2026-11-16) | `.ai/identity/archive/dormancy-and-reauth.md` |
| `.ai/archive/hub-identity/october-local-users.md` | history | identity | superseded: done 2026-11-29, kept as history | `.ai/identity/archive/october-local-users.md` |
| `.ai/archive/hub-kernel/ai-development-capture.md` | plan | process | superseded: done 2026-11-10, kept as history | `.ai/process/archive/ai-development-capture.md` |
| `.ai/archive/hub-kernel/kernel.md` | plan | engine | superseded: done 2026-11-29, kept as history | `.ai/engine/archive/kernel.md` |
| `.ai/archive/hub-machines/ai-sessions.md` | plan | machines | stale (front matter, updated 2026-11-29) | `.ai/machines/archive/ai-sessions.md` |
| `.ai/archive/hub-machines/claude-on-your-machine.md` | plan | machines | superseded: done 2026-12-11, kept as history | `.ai/machines/archive/claude-on-your-machine.md` |
| `.ai/archive/hub-mcp/hub-mcp-surface-b4.md` | plan | clients | superseded: done 2026-11-29, kept as history | `.ai/clients/archive/hub-mcp-surface-b4.md` |
| `.ai/archive/hub-mcp/token-economy.md` | plan | clients | superseded: done 2026-12-03, kept as history | `.ai/clients/archive/token-economy.md` |
| `.ai/archive/hub-ops/dev-build-and-diagnostics.md` | plan | ops | superseded: done 2026-12-03, kept as history | `.ai/ops/archive/dev-build-and-diagnostics.md` |
| `.ai/archive/hub-ops/october-hub-audit.md` | history | ops | superseded: done 2026-11-29, kept as history | `.ai/ops/archive/october-hub-audit.md` |
| `.ai/archive/hub-settings/hub-settings.md` | plan | ops | superseded (updated 2026-11-29) | `.ai/ops/archive/hub-settings.md` |
| `.ai/archive/hub-site/landing.md` | plan | site | stale (front matter, updated 2026-11-29) | `.ai/site/archive/landing.md` |
| `.ai/archive/hub-site/phone-fit.md` | plan | site | superseded: done 2026-11-11, kept as history | `.ai/site/archive/phone-fit.md` |
| `.ai/archive/hub-tenancy/comped-plans-and-usage.md` | plan | commercial | superseded: done 2026-12-09, kept as history | `.ai/commercial/archive/comped-plans-and-usage.md` |
| `.ai/archive/hub-tenancy/control-plane-overview.md` | plan | ops | superseded: done 2026-12-12, kept as history | `.ai/ops/archive/control-plane-overview.md` |
| `.ai/archive/hub-tenancy/hosting-split.md` | plan | commercial | superseded: superseded-by `.ai/areas/hub-tenancy/tenancy-to-cloud.md` (updated 2026-12-12) | `.ai/commercial/archive/hosting-split.md` |
| `.ai/archive/hub-tenancy/operator-overview.md` | plan | ops | superseded: done 2026-12-11, kept as history | `.ai/ops/archive/operator-overview.md` |
| `.ai/archive/hub-tenancy/plans-in-postgres.md` | plan | commercial | superseded: done 2026-12-11, kept as history | `.ai/commercial/archive/plans-in-postgres.md` |
| `.ai/archive/hub-tenancy/sign-up-in-postgres.md` | plan | commercial | superseded: done 2026-12-11, kept as history | `.ai/commercial/archive/sign-up-in-postgres.md` |
| `.ai/archive/link/link-and-join-b2.md` | plan | machines | superseded: done 2026-11-29, kept as history | `.ai/machines/archive/link-and-join-b2.md` |
| `.ai/archive/machine-engine/desktop-commander-b1.md` | plan | machines | superseded: done 2026-11-19, kept as history | `.ai/machines/archive/desktop-commander-b1.md` |
| `.ai/archive/machine-engine/desktop-commander-parity-plan.md` | plan | machines | superseded (updated 2026-12-06) | `.ai/machines/archive/desktop-commander-parity-plan.md` |
| `.ai/archive/machine-engine/documents-research.md` | research | machines | superseded: done 2026-12-01, kept as history | `.ai/machines/archive/2026-11-30-documents-research.md` |
| `.ai/archive/machine-engine/documents.md` | plan | machines | superseded: done 2026-12-03, kept as history | `.ai/machines/archive/documents-plan.md` |
| `.ai/archive/machine-engine/group-settlement.md` | plan | machines | superseded: done 2026-11-11, kept as history | `.ai/machines/archive/group-settlement.md` |
| `.ai/archive/machine-engine/macos.md` | plan | machines | superseded: done 2026-12-03, kept as history | `.ai/machines/archive/macos.md` |
| `.ai/archive/machine-engine/write-pdf.md` | plan | machines | superseded: done 2026-11-30, kept as history | `.ai/machines/archive/write-pdf.md` |
| `.ai/archive/product/free-edition.md` | plan | product | superseded: superseded-by `.ai/archive/product/one-user-edition.md` (updated 2026-12-12) | `.ai/product/archive/free-edition.md` |
| `.ai/archive/product/license.md` | plan | product | superseded: done 2026-11-29, kept as history | `.ai/product/archive/license.md` |
| `.ai/archive/product/one-user-edition.md` | plan | product | superseded: superseded-by `.ai/archive/product/standalone-build.md` (updated 2026-12-10) | `.ai/product/archive/one-user-edition.md` |
| `.ai/archive/product/path.md` | plan | product | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-12-06) | `.ai/product/archive/path.md` |
| `.ai/archive/product/solo-release.md` | plan | product | superseded: done 2026-12-04, kept as history | `.ai/product/archive/solo-release.md` |
| `.ai/archive/product/standalone-build.md` | plan | product | superseded: superseded-by `.ai/areas/product/program.md` (updated 2026-11-29) | `.ai/product/archive/standalone-build.md` |
| `.ai/archive/product/vibe-coder.md` | plan | product | stale (front matter, updated 2026-11-29) | `.ai/product/archive/vibe-coder.md` |
| `.ai/archive/runtime/root-steps.md` | plan | machines | superseded: done 2026-12-06, kept as history | `.ai/machines/archive/root-steps.md` |
| `.ai/archive/ui/browser-experience.md` | plan | ui | superseded: superseded-by `.ai/areas/ui/components.md` (updated 2026-11-29) | `.ai/ui/archive/browser-experience.md` |
| `.ai/archive/ui/home-dashboard.md` | plan | ui | superseded: done 2026-12-11, kept as history | `.ai/ui/archive/home-dashboard.md` |
| `.ai/archive/ui/mobile-navigation.md` | plan | ui | superseded: done 2026-11-29, kept as history | `.ai/ui/archive/mobile-navigation.md` |

### `docs/`

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `docs/agent-board.md` | reference | agenticff | live: the board contract, revised 2026-11-20 | stays |
| `docs/agenticff-benchmark-plan.md` | plan | agenticff | stale: proposed 2026-11-09; the harness is commercial-launch 6.3 now | `.ai/agenticff/archive/agenticff-benchmark-plan.md` |
| `docs/agenticff-factory-board-plan.md` | plan | agenticff | superseded: plan of 2026-11-09 to 11-11, replaced by `.ai/areas/hub-agenticff/agenticff-factory-flow.md` | `.ai/agenticff/archive/agenticff-factory-board-plan.md` |
| `docs/agenticff-http.md` | reference | agenticff | live: the board's HTTP API (last commit 2026-11-29) | stays |
| `docs/agenticff-issue-lifecycle-and-wardenmesh-plan.md` | plan | agenticff | stale: initial strategy of 2026-11-09, not a receipt | `.ai/agenticff/archive/agenticff-issue-lifecycle-and-wardenmesh-plan.md` |
| `docs/auth.md` | reference | identity | live: accounts and sign-in, `auth.mode hub` (last commit 2026-11-24); predates ADR 0020's built-in account | stays |
| `docs/commercial-bar.md` | research | product | live: the bar of 2026-12-19, the source of the POA&M's weaknesses ("bar N") | `.ai/product/research/2026-12-19-commercial-bar.md` |
| `docs/deploy.md` | reference | deployment | stale: the release-tarball path (`deploy/linux/promote-hub.sh`); the hosted hub runs the compose stack (last commit 2026-11-15) | stays |
| `docs/desktop-commander-teardown.md` | research | machines | live: the evidence-backed teardown of 2026-11-03, read by the parity work | `.ai/machines/research/2026-11-03-desktop-commander-teardown.md` |
| `docs/desktop-commander-user-evidence.md` | research | machines | live: user evidence of 2026-10-17, tracked by POA&M 80 | `.ai/machines/research/2026-10-17-desktop-commander-user-evidence.md` |
| `docs/devagotchi/README.md` | history | agenticff | superseded: the preserved-design coverage; its absorption plan was superseded 2026-12-04 | `.ai/agenticff/archive/preserved-design-coverage.md` |
| `docs/foundation-archive-readme.md` | history | product | superseded: the October 2026 foundation's readme | `.ai/product/archive/foundation-archive-readme.md` |
| `docs/identity.md` | reference | identity | superseded: its banner says so, on 2026-11-15, by `auth.mode hub` (`docs/auth.md`); the `auth.mode devagotchi` it describes is removed | `.ai/identity/archive/identity-model.md` |
| `docs/implementation-and-release-plan.md` | plan | product | superseded: the plan of 2026-11-23, replaced by the POA&M (ADR 0009); `AGENTS.md` still sends agents to it | `.ai/product/archive/implementation-and-release-plan.md` |
| `docs/implementation-guide.md` | plan | product | superseded: the execution guide of 2026-10-17 (packets P0, G0) | `.ai/product/archive/implementation-guide.md` |
| `docs/map.md` | reference | engine | live: generated by `bebop map`, checked in CI | stays |
| `docs/parity/desktop-commander.md` | reference | machines | live: real calls and answers, 2026-12-12 (launch-ui L17) | stays |
| `docs/performance-and-experience-spec.md` | plan | engine | live: proposed budgets of 2026-10-17, cited by `docs/product.md` (§5); no page-load budget yet | `.ai/engine/plans/performance-and-experience.md` |
| `docs/plan-phone-and-signals.md` | plan | ui | superseded: approved 2026-11-06, replaced by `.ai/areas/ui/mobile-experience.md` | `.ai/ui/archive/plan-phone-and-signals.md` |
| `docs/plan/hub-auth-and-identity.md` | plan | identity | superseded: the plan of 2026-11-15, replaced by `auth.mode hub` (`docs/auth.md`), as its banner says | `.ai/identity/archive/hub-auth-and-identity.md` |
| `docs/platform.md` | reference | product | live, with stale rows: Feature flags "Missing" (flags on main, 27e800d9); addresses and Bootstrap rows "branch, not pushed" for work on main | stays |
| `docs/product-and-platform-plan.md` | plan | product | superseded: the architecture plan of 2026-10-17 (edits to 2026-11-18), replaced by `docs/product.md`, editions and the ADRs; its D-rows cited by ADR 0006 stay readable there | `.ai/product/archive/product-and-platform-plan.md` |
| `docs/product.md` | reference | product | live: the one product description; its status table was checked at 2b3feec and is rewritten 2026-12-23 | stays |
| `docs/roles-and-permissions.md` | reference | identity | live: generated from the access matrix, checked by `authz::tests::proof` | stays |
| `docs/security-baseline.md` | rule | security | live as the baseline; its line on the deployments that run it names an old hosted deployment and DevPulse, and is stale (last commit 2026-12-23) | stays |
| `docs/signals.md` | reference | engine | live: implemented (increment 117), schema held equal by a test | stays |
| `docs/spec-first-connect.md` | plan | machines | superseded: done (approved 2026-11-04; first connect built, `tests/first_connect.py`) | `.ai/machines/archive/spec-first-connect.md` |
| `docs/spec-machine-update.md` | plan | machines | superseded: done (approved 2026-11-05; `tests/machine_update_probe.py`) | `.ai/machines/archive/spec-machine-update.md` |
| `docs/spec-phone-app.md` | plan | ui | superseded: P1 built (`site/pwa.rs`, `tests/android_browser.py`); the phone is `.ai/areas/ui/mobile-experience.md` now | `.ai/ui/archive/spec-phone-app.md` |
| `docs/spec-ticket-anchors.md` | plan | agenticff | stale: approved 2026-11-06; whether every anchor is built was not checked | `.ai/agenticff/archive/spec-ticket-anchors.md` |
| `docs/task-graph-and-mesh-contract.md` | plan | agenticff | stale: proposed contract of 2026-10-17, runtime pending; duplicated at `apps/website/public/reference/` | `.ai/agenticff/archive/task-graph-and-mesh-contract.md` |
| `docs/telemetry.md` | reference | ops | live: what a hub sends, the install id of 2026-12-22 | stays |

### The root and the other folders' READMEs

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `.github/copilot-instructions.md` | router | process | live: Copilot's adapter to `AGENTS.md` | stays |
| `.github/pull_request_template.md` | rule | process | live; names `.ai/areas/<area>/`, which the taxonomy replaces | stays |
| `AGENTS.md` | router | process | live: the root router; it still sends agents to `docs/implementation-and-release-plan.md` and `docs/product-and-platform-plan.md` (ADR 0025 point 5) and says no branch, PR or worktree (contradiction 2) | stays |
| `CHANGELOG.md` | history | deployment | live as history; its last dated entry is 2026-12-02 | stays |
| `CLAUDE.md` | router | process | live: imports `AGENTS.md` | stays |
| `README.md` | reference | product | live, with stale lines: it opens on the solo developer (2026-11-22) where `docs/product.md` makes the hosted service the priority (2026-12-19) | stays |
| `SECURITY.md` | rule | security | live: how to report a defect | stays |
| `apps/desktop/README.md` | reference | machines | live (not checked against the app) | stays |
| `apps/website/README.md` | reference | site | stale: the Worker site of 2026-07-28; POA&M 114 archives `apps/website` | stays |
| `apps/website/public/reference/task-graph-and-mesh-contract.md` | plan | site | duplicate of `docs/task-graph-and-mesh-contract.md` (2026-10-17), published by the old website | stays |
| `audit/README.md` | reference | testing | live: the upstream Desktop Commander evidence at f508e52 | stays |
| `deploy/SETUP.md` | rule | deployment | live: the AI's install runbook (2026-12-22), one-hour claim link | stays |
| `deploy/compose/README.md` | reference | deployment | live: the compose stack (2026-12-21) | stays |
| `deploy/compose/site/README.md` | reference | deployment | live | stays |
| `deploy/devspace/README.md` | reference | deployment | live as the devspace's how-to; "the hosted devspace the plan describes" names no live plan (POA&M 74) | stays |
| `deploy/linux/README.md` | reference | deployment | stale: cites "plan §11b" of the archived product plan; not checked against `install-devagotchi.sh` | stays |
| `deploy/proxmox/README.md` | reference | deployment | live (not checked) | stays |
| `deploy/shippin/README.md` | reference | deployment | stale: it names an earlier hosted deployment inside Shippin's workspaces and an old second domain, against ADR 0007 (contradiction 13) | stays |
| `desktop-bridge-audit-and-foundation.md` | research | product | superseded: the foundation audit of 2026-10-16 | `.ai/product/archive/desktop-bridge-audit-and-foundation.md` |
| `devtool/bebop/README.md` | reference | engine | live | stays |
| `engine/connectors/README.md` | reference | clients | live | stays |
| `engine/documents/fixtures/README.md` | reference | machines | live | stays |
| `engine/documents/fonts/README.md` | reference | machines | live | stays |
| `engine/hub/AGENTS.md` | router | engine | live; routes to `.ai/areas/hub-<domain>/README.md`, which the taxonomy replaces | stays |
| `engine/hub/CLAUDE.md` | router | engine | live: imports its `AGENTS.md` | stays |
| `engine/hub/README.md` | reference | engine | stale: 1,272 lines, last dated 2026-11-02 ("plan §11a"); a router-sized front page is ADR 0025's | stays |
| `engine/hub/site/default/content/** (nine pages)` | reference | site | live: the built-in site's words (blog, docs, guides, help, privacy, terms, llms) | stays |
| `engine/providers/README.md` | reference | ops | live | stays |
| `runtime/link/README.md` | reference | machines | live | stays |
| `tests/fixtures/neutral-site/content/** (five pages)` | reference | testing | live: a test fixture, a site that is not ours | stays |
| `ui/.ai/README.md` | router | ui | superseded: the program's §8 card for `ui/`, which ADR 0025 replaced; duplicate of `.ai/areas/ui/README.md` | `.ai/ui/archive/ui-boundary-card.md` |
| `ui/AGENTS.md` | router | ui | live; routes to `.ai/areas/ui/README.md`, which the taxonomy replaces | stays |
| `ui/CATALOG.md` | reference | ui | live: generated by `npm run catalog` | stays |
| `ui/CLAUDE.md` | router | ui | live: imports its `AGENTS.md` | stays |
| `ui/README.md` | reference | ui | live | stays |
| `ui/design/README.md` | research | ui | live: the boards for review (components C0), 2026-12-15 | stays |
| `ui/src/coldlight/README.md` | reference | ui | live | stays |
| `ui/src/coldlight/blocks/Visual/references.md` | pattern | ui | live: the flat vector 2.0 reference, 2026-12-12 | stays |
| `verification/README.md` | history | testing | stale: the October 2026 foundation runs | stays |

### `plugins/`

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `plugins/README.md` | reference | clients | live (2026-12-11) | stays |
| `plugins/devagotchi/skills/agenticff/SKILL.md` | rule | clients | live: the plugin's instructions to an AI for the board | stays |
| `plugins/devagotchi/skills/connect/SKILL.md` | rule | clients | live: the plugin's connect steps | stays |
| `plugins/devagotchi/skills/machines/SKILL.md` | rule | clients | live: the plugin's machine steps | stays |

### `agenticff/`, the submodule (AgenticFF's own repository)

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `agenticff/.ai/dev/plans/october-audit-history.md` | plan | agenticff | duplicate in topic of `.ai/archive/hub-agenticff/october-audit-history.md` (the hub's record of the same restoration); an absorption plan of 2026-11-20 to 11-22 | stays in AgenticFF's own repository |
| `agenticff/.ai/dev/plans/october-baseline-absorption.md` | plan | agenticff | stale: an absorption plan of 2026-11-20 to 11-22; the absorption was superseded 2026-12-04 | stays in AgenticFF's own repository |
| `agenticff/.ai/dev/plans/october-board-configuration.md` | plan | agenticff | duplicate in topic of `.ai/archive/hub-agenticff/october-board-configuration.md` (the hub's record of the same restoration); an absorption plan of 2026-11-20 to 11-22 | stays in AgenticFF's own repository |
| `agenticff/.ai/dev/plans/october-create-dependencies.md` | plan | agenticff | stale: an absorption plan of 2026-11-20 to 11-22; the absorption was superseded 2026-12-04 | stays in AgenticFF's own repository |
| `agenticff/.ai/dev/plans/october-principal-workload-reads.md` | plan | agenticff | stale: an absorption plan of 2026-11-20 to 11-22; the absorption was superseded 2026-12-04 | stays in AgenticFF's own repository |
| `agenticff/.ai/dev/plans/october-principal-workload.md` | plan | agenticff | stale: an absorption plan of 2026-11-20 to 11-22; the absorption was superseded 2026-12-04 | stays in AgenticFF's own repository |
| `agenticff/.ai/dev/plans/october-shared-workflows.md` | plan | agenticff | duplicate in topic of `.ai/archive/hub-agenticff/october-shared-workflows.md` (the hub's record of the same restoration); an absorption plan of 2026-11-20 to 11-22 | stays in AgenticFF's own repository |
| `agenticff/.ai/dev/plans/october-task-search.md` | plan | agenticff | duplicate in topic of `.ai/archive/hub-agenticff/october-task-search.md` (the hub's record of the same restoration); an absorption plan of 2026-11-20 to 11-22 | stays in AgenticFF's own repository |
| `agenticff/README.md` | reference | agenticff | live (2026-11-29) | stays |

### The commercial repository (read only)

Its paths are inside that repository. Every row's home: it stays there.

| Path | Kind | Category | Status | Home after this change |
|---|---|---|---|---|
| `AGENTS.md` | router | deployment | live: the agents' entry point: setting up the commercial server, then the core's runbook (last commit 2026-12-18) | stays in the commercial repository |
| `README.md` | reference | commercial | live: what the commercial edition is, its image and how a server follows it (last commit 2026-12-23) | stays in the commercial repository |
| `docs/README.md` | reference | ops | live: running the commercial management plane: updates, database isolation, operator access (last commit 2026-12-23) | stays in the commercial repository |
| `docs/engineering.md` | research | commercial | live: the engineering reference and its first example for the founder's review (a candidate) (last commit 2026-12-23) | stays in the commercial repository |
| `docs/releasing.md` | reference | deployment | live: the commercial image's tags and how a server follows one (last commit 2026-12-21) | stays in the commercial repository |
| `docs/vision.md` | plan | commercial | live: the operator's statement of 2026-11-14: one suite, three ways to get it, lazy provisioning; its line that multi-tenancy sits outside core's default build is not true of the code yet (contradiction 17) (last commit 2026-12-10) | stays in the commercial repository |
| `.agents/skills/devagotchi-workspace/SKILL.md` | rule | commercial | live: an AI's steps for a customer workspace page and its typed API (last commit 2026-12-14) | stays in the commercial repository |

### Notes held outside the repository

32 notes, read only. They are named here by what they hold, not by name, and nothing of a
credential, a person, a host or a path is copied. One row per topic. ADR 0025 point 9 says a fact
the next agent needs goes into the repository; the rows that say "only outside the repository"
are those still to carry in.

| Topic: the fact in a few words | Kind | Category | Home in this repository now |
|---|---|---|---|
| The product vision: three ways to get it (self-hosted, managed and consulting, the commercial cloud), the suite it belongs to, lazy provisioning, the platforms (the hub on Linux, machines on Windows, Linux and macOS), the experience bar | plan | product | `docs/product.md`; `.ai/commercial/plans/editions.md`; `.ai/commercial/plans/cloud-edition.md` ("The suite around the service"); `.ai/product/research/2026-12-22-plans-recovered.md` (R1 to R119) |
| The hosted service is Devagotchi's own service, which Shippin powers and offers in its suite; never an address on a Shippin domain | plan | product | ADR 0007; cloud-edition decision 3 |
| Commercial first (2026-12-07): the commercial release first, the solo test later on a lab instance of its own, no release tag until a true baseline | plan | product | `.ai/product/archive/roadmap.md` D3 (no tag); the POA&M's head (the hosted service first); where the solo test runs is held only outside the repository, on purpose (private infrastructure) |
| The order after telemetry (2026-12-06): the parity gate's last items, then the operator's own hub, the in-chat views, then the benchmark harness with visuals fit for the alpha's announcement | plan | product | superseded by the POA&M; the harness is `.ai/product/plans/commercial-launch.md` 6.3 |
| The core flow first (2026-12-04): a hub on a server, the person's local MCP through the plugins, a local UI beside the chat; Porta waits | rule | clients | `.ai/clients/plans/plugins.md` G2, G3, G11, G12; `.ai/connections/plans/connections-gateway.md` X11; its "the Go AgentHub is not absorbed now" is overtaken by POA&M 84 (2026-12-19) |
| AgenticFF is AgentHub renamed (2026-11-29): its own boundary and crate, a submodule, its kept table names | reference | agenticff | `agenticff/README.md`; `docs/product.md` "Repositories"; `.ai/engine/patterns/persistence.md` and ADR 0005 (the kept `_agenthub_migrations` and `board_*` names) |
| Absorb the operator's work first, in large batches; the Go AgentHub stays Go and AgenticFF is authored in Rust | rule | agenticff | `.ai/operator-rules.md` rules 5 and 6; POA&M 84 |
| Unabsorbed local work found 2026-11-18 and absorbed; "absorbed" means every local copy was checked, not only the remote | rule | process | the absorption is history (`.ai/archive/agenticff/`); the check-every-copy rule is only outside the repository: POA&M row to carry it in |
| Alpha means pre-release: fix forward, no compatibility layers, no shims when code moves; since 2026-12-22, build on the recommended answer and record it so the operator can reverse it | rule | process | `.ai/README.md`; `.ai/process/patterns/lifecycle.md`; the no-shims rule in `.ai/product/archive/program.md`; "build on the recommended answer" only in ADR headers (0027) and outside the repository: POA&M row to carry it in |
| Nothing is live yet (2026-11-10): say what was run and what was only read | rule | process | `.ai/README.md` (the alpha banner) and `AGENTS.md` (report honestly); overtaken in part by `docs/product.md` intent 2 (the server becomes production in place) |
| Claim readiness: do not urge the claim until the service serves others (sign-up with the required fields, invites, onboarding, a polished panel and hub on browser and phone) and, since 2026-12-23, the panel shows measurements and debugging behind roles and flags, and the claim leads into the site, the panel and test hubs for customers | rule | ops | POA&M 79 and 87; the bar of 2026-12-23 is only outside the repository: POA&M row to carry it in |
| The claim link may be handed to the owner in chat: it is theirs, single use, one hour; never another secret | rule | identity | `deploy/SETUP.md` rule 4; ADR 0020; POA&M 109 |
| One account with roles; staff are customers too and see the panel through a role-only link; when the operator names a problem, build the fix, not a gap list | rule | identity | `.ai/ops/plans/platform-foundations.md`; POA&M 76 and 79; "build, not audit" only outside the repository: POA&M row to carry it in |
| The UI requirements: the spring palette, never white, black or beige grounds, flat vector 2.0 with glass only where it floats, the assistant dock always present, finished to the original ColdLight's level as a library that can be lifted out | rule | ui | `.ai/ui/patterns/ui.md` U14 to U19; ADRs 0012 to 0019; POA&M 103 |
| Pseudonymous product statistics, and the three gates (roles, flags, the plan) decided in the engine | plan | ops | ADR 0027; `docs/telemetry.md` |
| LiftOffDB, a planned database for concurrent writes; not before the alpha is proven | plan | clients | `.ai/commercial/plans/editions.md` "Open, not a commitment"; plugins G12 |
| How a core merge reaches the hosted server, and how the commercial repository's pin follows core | reference | deployment | the commercial repository's `docs/releasing.md`; POA&M 04 |
| The operator's CI runners and lab host, the limits on using it, and never touching a host on an inferred identity | rule | deployment | POA&M 04 (the operator's own runners); `.ai/product/plans/vision-playback.md` D3 (nobody connects to a guessed host); the rest held only outside the repository, on purpose (private infrastructure) |
| Merge on green with CI's fast report (since 2026-12-16) and fix the nightly on main; stay on main with a short branch per change, deleted on merge; never chain commit and push after a test run | rule | process | `AGENTS.md` (work on main, 2026-12-16); `.ai/testing/patterns/tests-and-ci.md`; contradiction 2 |
| Every branch is the session's to absorb; another agent may work in the same worktree, so read its log before editing | rule | process | only outside the repository: POA&M row to carry it in |
| The maintainer machine's traps: LF line endings (migrations are checksummed), shell heredocs that mangle backslashes, one cargo target folder per worktree removed with it, one heavy test run at a time on Windows, Linux tests in Docker, a local Postgres for the hub's tests, where the editable checkout lives | reference | process | in part `.ai/testing/patterns/tests-and-ci.md` and `.ai/engine/patterns/persistence.md` (`assert_line_endings`); the rest only outside the repository: POA&M row to carry it in (a maintainer pattern in `.ai/process/patterns/`) |
| Application before cloud: the commercial work was held until 2026-12-06, then started (free random names, chosen names, own domains) | plan | commercial | `.ai/commercial/plans/cloud-edition.md` "Decisions of 2026-12-06", C12 to C15; its line on the repository's old owner is stale (contradiction 17) |
| An index of the notes | router | process | only outside the repository |

## Added the same day, after this list was made

- The provisioning decisions arrived on main after the list was made (49572f68): ADRs 0028 to 0033,
  decisions, live (accepted 2026-12-23), homes `.ai/deployment/decisions/` (0028 to 0032) and
  `.ai/commercial/decisions/` (0033). Their own
  record of which earlier notes disagree is in the commercial repository's provisioning sources,
  not in this repository, so it is not repeated here.
- `.ai/taxonomy.toml` (rule data, process, live): the taxonomy itself (ADR 0034).
- A card (`README.md`) in every category and sub-folder of `.ai/`, generated by `bebop map`.
- The rules `docs.taxonomy` and `docs.mentions-resolve` (rule, process, live), and the rule
  `docs.area-cards-current` renamed `docs.cards-current`.

## The code organisation's starting point (the audit, 2026-12-23)

Measured on f7f77d75 by the independent audit (`.ai/product/research/2026-12-23-independent-audit.md`); the start from which POA&M 111, 112 and 113 (and
133 to 140) are measured.

| Measure (ADR) | On 2026-12-23 |
|---|---|
| Rules the ADRs 0021 to 0025 name that bebop does not have | 17 (among them `boundary.layer-dependencies`, `naming.role-names-are-not-folders`, `layout.front-door-size`, `boundary.other-domains-through-their-service`, `docs.area-card-per-domain`, `shape.sql-only-in-store`, `boundary.environment-at-entry-points`, `boundary.own-config-only`, `boundary.sealing-through-the-vault`, `naming.migration-names`, `docs.routers`) |
| Baselined exceptions behind bebop's pass | 354: `naming.domain-role-files` 260, `layout.file-size-cap` 35, `layout.tests-with-their-domain` 30, `layout.module-home` 18, `shape.tests-per-subject` 11 |
| Files over 500 lines (0021 point 4) | 35 Rust (22 not tests) and 3 UI files |
| SQL outside `store.rs` (0023 point 2) | 145 non-test Rust files (101 in the hub, 31 in AgenticFF), against 20 `store.rs` files holding SQL |
| Hub domains without a card of their own (0021 point 8) | 16 of 28, and 3 more only under another domain's; 14 of 18 crates (before the taxonomy, which gives every domain and crate a category card) |
| Configuration read outside `config/` (0022 points 4 to 6) | 67 non-test hub files import `crate::config` outside it; 10 read the environment; `config/` defines other domains' sections in 20 files |
| Role-named folders (0021 point 4) | 5 |
| Front doors over 200 lines (0021 point 6) | 144 of 328 `mod.rs` (94 of 241 in the hub) |
| UI pages importing another page's files (0013, 0024) | 3, and 89 imports of shared helpers kept in route folders |

The taxonomy move adds one more baseline: `docs.mentions-resolve`, 47 files that still name a
moved `.ai/` or `docs/` path, each group with its reason in the baseline's header (migrations,
recorded manifests, other repositories' paths, test data, and files other branches change); every
other file's mentions were fixed (POA&M 218).

## What was scrubbed (2026-12-23)

The repository is public. A first, scripted pass replaced 162 mentions and broke sentences and
commands; it was reverted, and the mentions below were edited one by one instead, each read in its
context. Only what is truly private was replaced: the names of notes kept outside the repository,
machine and server names, IP addresses, local paths, and private repositories. The product's own
repository names (the core, AgenticFF's and the commercial one, `devagotchi/devagotchi-cloud`),
which `deploy/SETUP.md`, `deploy/setup.json` and `.github/workflows/image.yml` publish, stay
named. So does Shippin's hosted environment, Gold, which `deploy/shippin/README.md` names in
public. Shippin's organisation, `shippinAI`, is kept by judgment (that file does not name it, but
the public changelog did); whether it is private is the operator's call. The Go hub's own private
repository is redacted everywhere, the changelog included.

What replaced each kind:
- a note kept outside the repository: "note 1" to "note 14", numbered once in
  `.ai/product/research/2026-12-22-plans-recovered.md`, "How it was found";
- a server: "the home base server" (its development and production servers where the two were
  meant), "the operator's lab server", "the operator's CI server" and its runners;
- a machine: "the operator's laptop", and `laptop` in examples of what a screen or an event says;
- an IP address: "the home base server" or `<server IP>`;
- a local path: "the operator's local clone" or "own checkout", or a temporary folder;
- a private repository: "the Go AgentHub's own repository (private)", "a private repository of the
  operator's", the operator's DevPulse project.

Where: `.ai/product/research/2026-12-22-plans-recovered.md`, `.ai/poam.md` (rows 04, 84, 95,
105, 114 and the preview server's paragraph), `.ai/product/plans/{chat-space,commercial-launch,
vision-playback}.md`, `.ai/product/archive/{program,roadmap}.md`, `.ai/commercial/plans/cloud-edition.md`,
`.ai/connections/plans/connections-gateway.md`, `.ai/engine/plans/sessions-and-events.md`,
`.ai/identity/plans/ai-identity-at-connect.md`, `.ai/ui/plans/{components,launch-ui}.md`,
`.ai/ui/patterns/ui.md`, `.ai/ui/research/2026-12-22-ui-audit.md`,
`.ai/product/research/2026-12-23-independent-audit.md`,
`.ai/machines/research/2026-11-03-desktop-commander-teardown.md`; thirteen archived records,
whose other words also changed where they named this repository's moved files (ADR 0034 point 8):
`.ai/agenticff/archive/absorption/2026-12-04-preserved-source-inventory.md`,
`.ai/agenticff/archive/absorption/s1-files.json` (one path; noted in its folder's card),
`.ai/agenticff/archive/agenticff-factory.md`, `.ai/agenticff/archive/preserved-design-coverage.md`,
`.ai/engine/archive/kernel.md`, `.ai/identity/archive/{hub-auth-and-identity,identity-model}.md`,
`.ai/machines/archive/claude-on-your-machine.md`,
`.ai/product/archive/{free-edition,implementation-and-release-plan,product-and-platform-plan,program,roadmap}.md`;
`docs/{agent-board,deploy,platform}.md`,
`docs/parity/desktop-commander.md`, `AGENTS.md`, `CHANGELOG.md` (one private repository's name);
two accepted decisions (0007, 0012) and the proposed 0008, each with a dated note at its end that says what was redacted and that nothing decided changed;
and, outside the documents, the events front door's example (`engine/hub/src/events/mod.rs`),
a comment in `.github/workflows/ci.yml`, a story's sample machine and a test fixture's broker name.

Left as written, because they describe code that once hardcoded such a path:
`.ai/machines/archive/link-and-join-b2.md`, `.ai/machines/patterns/link.md`,
`.ai/product/archive/path.md` and `.ai/identity/archive/connect-scopes-and-guest-merge.md`. The
operator's first name stays where the documents use it.

Left in code, 27 files: the operator's old machine name, used as the example machine. In the hub:
`engine/hub/src/events/tests/{catalog,stream}.rs`, `engine/hub/src/input/asks/tests.rs`,
`engine/hub/src/machines/clis/tests.rs`, and the doc comments of
`engine/hub/src/{agenticff/model,input/model,machines/link/calls,notify/push/service}.rs`. In the
UI: the types generated from those comments (`ui/src/api/generated/{agenticff,input}.ts`); the
ConnectionMap pattern (`ui/src/coldlight/patterns/ConnectionMap/ConnectionMap.{stories.svelte,test.ts,variants.ts}`)
and the catalog generated from it (`ui/catalog.json`, `ui/CATALOG.md`); three design canvases
(`ui/design/canvas/{ChatCards,Main,SignIn}.dc.html`); the agenticff and asks screens' fixtures and
tests (`apps/web/src/routes/(space)/agenticff/{fixtures.ts,approvals/fixtures.ts,approvals/ApprovalsView.test.ts,board/fixtures.ts,ticket/fixtures.ts,ticket/TicketView.test.ts}`,
`apps/web/src/routes/(space)/asks/{fixtures.ts,AsksView.test.ts}`); and
`ui/src/service-worker/notify.test.ts`. POA&M 236 renames them; this list is its closing check.

The redacted names stay in the public git history up to the commits that replaced them; whether to
rewrite that history is the operator's call.

## Merge notes: the branches in flight beside this one

`docs-together` lands on main first. A branch that also edits `.ai/poam.md` or `docs/map.md`
(`base-camp-fixes` among them) then rebases onto it, and:
- takes this branch's structure of `.ai/poam.md` whole: the milestone table, the "Being built now"
  table, every row's cells as they are here, the rows added from 152 on with no sprint, and the
  goal numbering (an "intent N" or an old "goal N" in its own rows reads as the table in
  `docs/product.md` maps it);
- re-applies by hand only its own row edits: for `base-camp-fixes`, rows 192, 194, 195, 65, 77 and
  108, each in the cell it changed, against this branch's text of that row;
- regenerates `docs/map.md` and the cards with `bebop map`, never merges them by hand;
- moves any path it adds under `.ai/` to its category's folder, as `docs.taxonomy` asks.

## Counts

- Rows in the document tables: 299 (292 in this repository and its
  submodule, 7 in the commercial repository); 23 topics from the notes held
  outside the repository.
- By status: live 180, stale 21, superseded 93, duplicate 5 (corrected 2026-12-23 after the
  review: `docs/identity.md` and `program.md` are superseded, not stale, and `roadmap.md` is
  superseded, not a duplicate).
- By category, as the taxonomy now files them: product 23, site 5, deployment 26, ops 16, identity 16, engine 42, machines 26, clients 12, connections 2, ui 32, agenticff 50, commercial 15, testing 4, security 3, process 27.
- Duplicates and contradictions: 29, 28 of them open (27 is resolved).
