---
status: active
category: agenticff
type: plan
updated: 2026-12-19
---

# Agentic Factory Flow: the visual factory, and one set of actions the person and any AI share

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-12-03: engaging visuals that teach vibecoders senior-dev
  practice; optimised for AIs to work together whatever the vendor (Claude, Codex, OpenAI);
  AgenticFF properly defined and researched; tooltips, popups and modals; "scripted events
  properly authored for the internal MCP so that it can allow AI to do every action intended by
  the user inside the viewport"; the code prompts the AI to get what is needed from the person;
  an opaque UI holds sensitive values; the AI fills what is not sensitive or already known;
  modular. Then: processes modelled on real-world tools (Azure DevOps), with defined workflows,
  minimum requirements, naming, taxonomy and provenance; notes, doc references, deep research;
  and a separate video process (bibles, storyboards, shots grouped and attached). Earlier (2026-11-29): AgenticFF means Agentic Factory Flow, not "fork": clean
  senior-dev practice, AIs working together rather than against each other, second opinions.
- PR: not_created
- Branch / baseline: `increment-335/agenticff-factory-flow`, from main `5b880c9`
- Objective: one spec that defines the Agentic Factory Flow, the visuals that teach it, and
  the single declaration (an **action**) from which the screen, the MCP tool, the questions to
  the person and the opaque secret field all come. Built in the program's order, increment by
  increment.
- Non-goals: code in this PR. A second scheduler, job system or board (the board, leases,
  review lanes and chain exist: [agent-board.md](../../../docs/agent-board.md)). A UI that
  drives the person's browser by synthetic clicks. Any path where a secret reaches an AI.
- Related: [program](../../product/archive/program.md) step 7 (one PR per domain: 7a Desktop Commander, 7b AgenticFF
  and the AI gateway, 7c friends and family);
  [ui.md](../../ui/patterns/ui.md) U2, U7 to U11; [api.md](../../engine/patterns/api.md);
  [mcp-tools.md](../../clients/patterns/mcp-tools.md); [plugins.md](../../clients/plans/plugins.md) G3 (MCP Apps);
  [connect-scopes-and-guest-merge.md](../../identity/archive/connect-scopes-and-guest-merge.md) (scopes);
  `apps/hub/src/machines/workflows/` (the existing guided flows).

## 1. What the Agentic Factory Flow is

A software factory where people and AIs of any vendor do work the way a good senior team does.
Every rule below is already a mechanism on the board, or a named increment here. The flow is
the same for one vibecoder with one AI and for a team with five.

| Senior practice | What the vibecoder sees | What enforces it | State on main `5b880c9` |
|---|---|---|---|
| Work is broken into small, named pieces | A card per piece of work on the floor | Tickets, epics, children ids (`deva-a3f8.1`) | built |
| One owner at a time, so two AIs never edit the same thing | A ring around the card counting down; the AI's badge on it | Lease, fence, heartbeat; `stale_fence`, `held_by_other` | built |
| Finish before starting more | A station shows "full" | WIP limit per actor | built |
| Know what blocks what | Cards wait behind a chain link | `blocks` dependencies, ready queue | built |
| Found work is written down, never silently done | A new card drops from the one being worked | `discovered-from` | built |
| Plan before code | The Plan station; its note is the plan | A lane whose `complete_to` is the build queue | content only: a workflow preset (F8) |
| Done means proven | Done needs a receipt (tests, a command's output, a screenshot) | `board_verify` and the completion summary | partial: evidence not required by the lane (F9) |
| Someone else reviews | The Check station only lets a different badge in | `distinct_from_previous` (reviewer ≠ author) | built |
| A second opinion from a different AI | The Second-opinion station asks for another vendor's badge | A different AI provider when one is on the board, else a different principal | absent (F9; D1 decided: a different provider when one is available) |
| Hand off with notes | A handoff card with the note on it | `handoff` note + release | built |
| Everything is on the record | A timeline you can replay | Hash-chained events | built |
| Stuck work gets a person | The card turns to "needs you" | Attention state after `max_lease_expiries` | built |

## 2. The visuals: the factory floor teaches the practice

Built from ColdLight only ([ui/CATALOG.md](../../../apps/web/CATALOG.md)): Tooltip, Popover, Dialog,
Notice, ConflictResolver exist; this plan adds blocks made of them (U5).

| Block | What it shows | Teaching moment |
|---|---|---|
| `FactoryFloor` (template) | The board's lanes as stations left to right, cards moving between them as events arrive | The flow itself: work moves one way, through checks |
| `TicketCard` | Title, station, holder badge, lease ring, blockers, receipt badge | Tooltip on each mark: "Claude holds this for 4 more minutes" |
| `AgentBadge` | Who works it: person or AI, the AI's family (Claude, Codex, ChatGPT, Gemini, Cursor, Grok) | Popover: what this agent did on this board today |
| `LeaseRing` | The lease's time left, beating at each heartbeat | First expiry: "The AI went quiet, so its claim ran out and the card went back. Nothing it did is lost." |
| `StationGate` | Why a card may not enter: WIP full, blocked, same author | The rule as one line, the practice behind it in a Popover |
| `ChainTimeline` | A ticket's history as a replayable timeline | "This is the record. Nobody, AI or person, can rewrite it." |
| `PracticeHint` (pattern) | A one-time Popover the first time each event happens to this person | The senior practice in three lines: what happened, why teams do it, what to do now |
| `FlowRunner` (pattern) | A flow's steps, each with who does it (the AI, you, nobody: known) and its live state | §3: the AI working in the viewport |

Rules: every word from content files (U8), every state a story (U7), motion from the Motion
tokens with `prefers-reduced-motion` honoured, nothing only on hover (Tooltip catalog rule),
48 dp targets (U13). A hint is shown once per person per practice, remembered on the account,
reset from Settings.

## 3. One declaration, two drivers: the action

Today a domain declares its HTTP endpoints once (`Endpoint` in `http.rs`, [api.md](../../engine/patterns/api.md))
and, separately, its MCP tools (`mcp.rs`). An **action** is an `Endpoint` that also says how an
AI may call it, so the person's button and the AI's tool are the same call, with the same
scope, audit line and refusals. "The AI can do every action the person can do in the viewport"
becomes a test, not a promise.

### 3.1 What an action declares

```rust
pub const BOARD_TICKET_CREATE: Endpoint = Endpoint {
    name: "board_ticket_create",
    method: HttpMethod::Post,
    path: "/api/v1/agenticff/boards/{board}/tickets",
    input: Some("TicketCreate"),
    output: "Ticket",
    refusals: &["blocked", "wip_limit", "version_conflict"],
    ai: Ai::Tool(AiFacet {                  // or Ai::PersonOnly(why), Ai::Later("<plan>.md <row>: why")
        tool: "board_create",               // the MCP tool this endpoint is
        scope: Some("boards.write"),        // the scope the hub's scope map gives that tool;
                                            // None: no API key may call it (a person's signed-in client only)
        effect: Effect::Write,              // Read | Write | Irreversible (asks the person)
        anchor: "agenticff.board.new-ticket", // where it lives on screen (§3.4)
    }),
};
```

Each input field carries a **class**, as a schema annotation (`x-field-class`) the codegen
carries to the UI and the MCP schema alike:

| Class | Who supplies it | Where it is typed | Example |
|---|---|---|---|
| `known` | The hub, from the token and context | Nowhere: never in the MCP input schema | account, tenant, the bound board, the calling machine, the AI's family |
| `ai` | The AI, from the conversation; the person sees it and can change it | The AI's tool call; shown on screen as "filled by Claude" | ticket title, description, labels |
| `ask` | The person: a choice or fact an AI must not guess | Asked (§3.3); the AI may suggest a default | which repository, which machine, a project's name |
| `secret` | The person only, in the hub's own page | The opaque field (§3.2); never in a tool schema, answer, log, audit line or event | API keys, tokens, passwords, a webhook secret |

Checks (bebop rules plus tests): every field of every action input has a class; a `secret`
field never appears in any MCP schema, answer, audit or event; every action with an `ai` facet
has an MCP tool of that name with the same input minus `known` and `secret`; every screen
control that writes calls an action (ESLint, through the generated client); every endpoint
that is not a tool says why only a person may call it (`Ai::PersonOnly`) or names the plan row
that makes it one (`Ai::Later`).

### 3.2 The opaque field

A `secret` is set only on a hub page the person opens in their own browser, signed in as the
account the request was made for (the MCP spec's phishing rule: the page checks that the
session's subject is the request's). The value goes straight to the sealed store
(`.ai/identity/patterns/identity-and-config.md` rule 5: an empty field keeps the sealed one; the page
never echoes it). The AI sees only `{field, set: true, label, set_at}`. An MCP Apps view never
holds a secret field: what is typed in a view reaches the server through the host.

### 3.3 Asking the person: what is needed, in the client's best way

When an action or a flow step lacks an `ask` or `secret` field, the answer says so, always:

```json
{ "code": "needs_input", "message": "I need the repository and your Lovable key.",
  "needs": [ {"field": "repo", "class": "ask", "question": "Which repository?", "choices": ["…"] },
             {"field": "lovable_key", "class": "secret", "question": "Your Lovable API key" } ],
  "next": "https://app.devagotchi.com/flows/f_…" }
```

The hub then uses the best transport the client declared, never assuming one:

| Transport | For | Clients (researched 2026-12-03) |
|---|---|---|
| MCP elicitation, form mode | `ask` fields: flat strings, numbers, booleans, enums, as the spec allows | Claude Code; VS Code 1.107; others unverified |
| MCP elicitation, URL mode | `secret` fields and third-party sign-in: opens the hub's opaque page | Claude Code; VS Code 1.107; others unverified |
| MCP Apps view `ui://devagotchi/flow` | The FlowRunner in the chat, `ask` fields only | Claude, Claude Desktop, VS Code Copilot, Goose, M365 Copilot (MCP matrix) |
| The answer above, always | Every client: the AI asks in chat for `ask` fields and hands the `next` link for `secret` ones | all |

Spec rules held: form mode never asks for a secret; URL mode shows the full URL and needs
consent; the URL carries no secret and is not pre-authenticated; the request is bound to the
user and client.

### 3.4 The AI working in the viewport

Flows extend the existing `workflows` domain (content in `content/workflows.json`, step kinds
in code); no second flow engine. New step kinds beside `machine`, `phone`, `secure_account`
and `done`:

- `action`: runs an action once its fields are all present; the AI may run it.
- `decide`: a choice only the person makes, in a Dialog.
- `secret`: an opaque field (§3.2).

While a flow runs, the person's open app shows it live over the hub's event stream: the
action's `anchor` names the screen and control, the FlowRunner scrolls to it, marks it "Claude
is filling this", shows the value as it lands, and offers **Take over** (the flow pauses, the
fields stay as filled). Nothing drives the browser; the screen shows the same actions the AI
called, as they are recorded. Trust follows the 2026-10-30 ruling: the AI acts by default,
`Irreversible` actions ask (an approval), everything is on the record and undoable.

## 4. Any vendor, one way in

- Everything is MCP and the hub's REST: no vendor-specific path. Words for AIs come from one
  place (`llms.txt`, MCP instructions, skills), generated from the actions.
- A board principal records the AI's **family** (the hub already knows it per call:
  `analytics::funnel::client_family`), so stations, badges and the second-opinion lane can use
  it.
- Hooks stay per client (`docs/agent-board.md` §7); the plugin marketplace carries them.

## 5. Modularity

A domain owns its actions in its own `http.rs` and `mcp.rs`; flows are content; blocks live in
ColdLight; the AI facet, field classes, needs answers and transports are one implementation in
the hub, used by every domain. Adding a capability is: declare the action, class its fields,
word it, story it. No central switch to edit.

## 6. Processes: defined workflows, minimum requirements, names, taxonomy and provenance

Operator, 2026-12-03: capture real-world patterns (Azure DevOps and other dev apps) so there
are defined workflows with minimum requirements, patterns and names, organised by taxonomy and
provenance, boring and predictable enough to scale and to mind-map.

**A process** is a board's whole definition, as data, shipped as content and versioned:
item types, their hierarchy, their fields with which are required, their states and the state
kind each maps to, the lanes, the naming rules, and the scaffolding a new item gets. It extends
today's `Workflow` row (states, lanes, transitions) instead of adding a second definition.

The model is Azure Boards' because it is the most widely used one and maps onto the board as it
is:

| Azure Boards | Here | Already on the board |
|---|---|---|
| Default processes: Basic, Agile, Scrum, CMMI | Shipped processes; Basic is the default for a vibecoder | one workflow per board |
| Inherited process: a copy of a default with fields, states and types added | A process `extends` a shipped one and changes only what it names; shipped ones are read-only | absent |
| Backlog levels: Epic → Feature → Story → Task | Item types with a parent rule | `kind` task, epic, message; hierarchical ids |
| State categories: Proposed, In Progress, Resolved, Completed, Removed | State kinds: queue, active, review, done, blocked, attention | `StateKind` |
| Required fields and rules per type | **Minimum requirements**: what an item must hold to enter a state (a plan to leave Plan, a receipt to reach Done, a reviewer to close) | the lane's reviewer rule only |
| Area path, iteration path | **Taxonomy**: area (where in the product) and cycle (when), as trees the person edits | labels only |

Shipped processes, each with its words, hints and a preview:

| Process | Item types (parent → child) | For |
|---|---|---|
| Basic | Epic → Issue → Task | a vibecoder's first project |
| Agile | Epic → Feature → Story, Bug → Task | a team shipping a product |
| Scrum | Epic → Feature → Backlog item, Bug → Task; Impediment | teams in sprints |
| Research | Question → Investigation → Source, Finding → Decision | deep research before building (below) |
| Video | Project → Bible, Script → Sequence → Scene → Shot → Take (§7) | films, storyboards and shot planning |

**Names.** Each item type declares its id prefix and title rule (a verb first for a Task, a
noun phrase for an Epic), each area its slug; the scaffolding a new item gets (description
headings, checklist) comes from the type. A name that breaks the rule is refused with the rule
and a suggestion (U9). This is bebop's naming idea, applied to work instead of files.

**Provenance.** Every item records where it came from, as data, shown on the card and
filterable: `person`, `ai` (with family and session), `scan` (a TODO or plan file, with its path
and commit), `import` (GitHub, Linear, Jira, CSV, Notion, with the source id), `research` (the
report and its sources), `signal` (a failed job, CI, a log). The `discovered-from` link stays the
item-to-item record; provenance is the item-to-world one.

**Notes and references.** An item holds notes (existing, append-only) and typed references:
a doc in the repo (path and commit), a URL, an ADR, another item, a file in the account's store.
A reference shows a preview in a Popover; a broken one is flagged, never dropped.

**Planning and deep research.** A Research process item keeps the question, the sources
(each with URL, title, when read, and what it supports), the findings, and the decision it fed,
so a plan in a ticket links back to the research that justified it. An AI doing deep research
writes into it through actions (§3), so its sources are kept, not summarised away.

**The map.** The same data drawn as a mind map: process → area → epic → item, coloured by
state kind, filtered by provenance; the person can open any node. Drawn from the board's data,
never a separate store.

**The UI extends it.** A person creates an inherited process from Settings: add a type, a
field, a state (choosing its kind), a minimum requirement, a naming rule; preview the board;
save. The change is a version on the board's chain; items keep the version they were created
under until moved (the ConflictResolver shows what a move changes).

## 7. The video process: bibles, storyboards and shots

A separate shipped process, because film work has its own taxonomy, modelled on production
tracking (Autodesk Flow Production Tracking, formerly ShotGrid: Project → Sequence → Shot, with
Assets used across shots, and Tasks, Versions and Notes under each):

| Item type | Holds | Minimum requirement to move on |
|---|---|---|
| Bible | world, characters, style, palette, rules of the look; references | approved before Sequences start |
| Asset | a character, prop, location or style frame, used by many Shots | a reference image |
| Script | the text, split into Scenes | locked before Shots are planned |
| Sequence | a group of Scenes with one purpose | a name and order |
| Scene | where and when, who is in it, its Shots in order | its Shots listed |
| Shot | number (`SQ010_SH020`), framing, lens, camera movement, duration, the storyboard frame, the Assets in it, notes | a storyboard frame and a duration before "ready to make" |
| Take / Version | one render or take of a Shot, with who or which AI made it | review by someone else (the factory's Check) |

Shots are grouped by Scene and Sequence, and attached to their Assets and Bible; a storyboard
view lays the frames out in order with timing; a shot list view is the same Shots as a table.
Names follow the industry's `SQ###_SH###` convention, enforced by the type's naming rule. An AI
generating images or video writes Takes through actions, with the model and prompt as
provenance; the person approves a Take as the Shot's chosen one.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| F1 | This spec, linked from the plan registry and the path | none | operator review | in review |
| F2 | `AiFacet` on `Endpoint`, field classes as schema annotations, codegen carries both | start of program step 7a, before its screens | contract tests; the generated client has the classes | merged as #346 (077065ec): `Endpoint.ai` is `Ai::Tool(AiFacet)`, `Ai::PersonOnly(why)` or `Ai::Later("<plan>.md <row>: why")`; `FieldClass` read from `x-field-class` by `field_classes` (`platform/contracts/src/api/`). All 20 endpoints say theirs: 7 person only, 13 later, no tool yet. The codegen writes each `ai` and, for a tool, `<endpoint>Fields`, and refuses a tool's unclassed field. Verified 2026-12-05 on Windows: contracts (72), api-codegen (7, with `--check` clean) and hub (831, on Postgres 18) tests pass; the tool checks run on test-only stand-ins; the UI's check, lint and tests (227) pass; bebop clean |
| F3 | One action, both drivers: an MCP tool checked against its endpoint (first: the add-a-machine screen's `machines_add`, the tool `machine_add`; AgenticFF ticket create follows in step 7b, a stated deviation, below) | F2 | test: the tool's schema is the input minus `known` and `secret`; same audit line from button and tool | merged as #347 (8ed669be), built on branch `increment-346/actions-f3`: `MACHINES_ADD` is `Ai::Tool` (`machine_add`, `machines.manage`, `write`, anchor `machines.add.submit`), and `MachineAdd.name` is classed `ai`. Both drivers write one audit line: `machine_add`, no place, the trimmed lowercase name as target, by the session or the token; the handler records under `Endpoint::audit_name()`, and `machines_add` is no longer written, with no alias. The codegen's tests hold each tool endpoint to the tool the hub serves (`devagotchi_hub::api::tool_inputs`): its input minus `known` and `secret`, each field the same, required alike; no served tool takes a `secret` field. A hub test adds through the button and the tool and reads the same four lines. The class grew `machine_add`'s schema by 21 bytes; its description and field doc were cut to keep the hub's tool list in budget (124,649 of 124,652 bytes). Still open: `connections_list` and `connections_call` say `Later` citing F3 (the tool answers another shape; the app's call is by its key), not changed here. Verified 2026-12-05 on Windows: contracts (73), api-codegen (10, `--check` clean), mcp (52) and hub (832, on Postgres in Docker) tests pass; workspace check clean; the UI's check, lint and tests (227) pass; bebop clean |
| F3b | Every endpoint whose `ai` is `Later` becomes an action (its MCP tool, its fields classed) or is marked `PersonOnly` with why: one decision per endpoint, each written in its `ai` and read by the operator (the catalog, knowledge, a machine's readiness, a connection's removal, the ops token and dev-stats pages, the diagnostics export). One that becomes an action records under `Endpoint::audit_name()` and gets a test that its button and its tool write the same audit line (F3) | F3 | the hub's `api` tests: no endpoint cites F3b any more; the codegen's tool check holds each new action | pending |
| F4 | `needs_input` answers and the opaque secret page bound to the session's subject | F2 | tests: a secret never appears in schema, answer, audit or event; a session for another subject is refused | built on branch `increment-347/actions-f4`, not pushed: the contracts' `NeedsInput` (`code`, `message`, `needs` each `ask` or `secret` with its question and choices, `next`, `request`) and `SecretSet` (`field`, `set: true`, `label`, `set_at`). The hub's `input` domain keeps each request in `input_requests` (migration 0050, forced row-level security): bound to the tenant and the account whose token or session called, the action, what the AI gave (never a secret), the needs and an expiry (an hour; an answered one readable an hour more); the id is `in_` and 128 random bits, not a credential. A tenant's expired rows are deleted when its next request is made. The page `/input?request=<id>` (`apps/web/src/routes/(space)/input/`, prerendered, reading its id from the link) reads through `input_get` and answers through `input_submit`, both `PersonOnly`; they refuse another site, a signed-out browser (sign in, back to the page), any account but the request's (`input_not_yours`, the same as no request), an expired request and an answered one; an answer that is not whole, and the parser's words, are refused without echoing what was typed. The first action is adding a connection: `connections_add` is `Ai::Tool` (`connection_add`, scope `None`, `write`, anchor `connections.add.submit`), its fields `service`, `name` and `request` `ai`, `reference` (Vaultix) `ask`, `key` `secret`. `AiFacet.scope` is now optional: `None` means no API key may call the tool, only a person's own signed-in AI client, and the hub's check compares it with `scope_for` (both `None` here; connection tools stay closed to keys, connections gateway X3); `machines_add` says `Some("machines.manage")`. The MCP tool `connection_add` takes the input minus the key: without a key or a Vaultix reference it answers `needs_input` with the page; called again with `request` it answers `needs_input` while it waits, then the connection and the key only as set. The person's key is added exactly as the screen adds it (checked with the service, sealed as `connection:<tenant>:<name>`); left empty where a key is kept, it keeps it (identity and config rule 5). The screen's button, the tool and the page each write the action's one line, `connection_add` with the connection's name and its service; `connections_add` is no longer written. `connection_add` cost the hub's tool list 1,146 bytes; the `machine` and `project` field docs every machine and board tool repeats were cut, and the budget lowered to 124,605 bytes. Verified 2026-12-05 on Windows: contracts (75), api-codegen (10, `--check` clean, the tool checks holding `connection_add`), mcp (52) and hub (837, on the test Postgres in Docker, none skipped) tests pass, among them `input::tests` (store and page: another account refused on both endpoints, another site, signed out, expired, answered, an answer not whole) and `connections::tests::ask` (a sentinel key in no MCP or HTTP answer, audit line, chain event or stored request; the AI's next call sees the connection and `{field, set, label, set_at}` only; button, tool and page write one line); workspace check clean (its warnings are older); fmt and bebop clean; the UI's check, lint, tests (242), catalog check and build pass. Not run: Linux CI, the Python probes and journeys (`tests/hub_probe.py` now lists `connection_add`), a real service, a real browser on the page |
| F5 | Elicitation transports, negotiated per request | F4 | tests with a form-mode and a URL-mode client and one with neither; receipt in Claude Code | pending |
| F6 | Flow step kinds `action`, `decide`, `secret` in `workflows` | F3, F4 | a flow that creates a board, links a repo (`ask`) and stores a key (`secret`), run by an AI | pending |
| F7 | The live viewport: anchors, FlowRunner, Take over | F6, step 7a's screens | stories for every state; the operator watches Claude fill a flow on his phone | pending |
| F8 | The factory floor blocks, the workflow preset with Plan, Build, Check, Second opinion | program step 7b | stories; a board on the preset at phone and desktop size | pending |
| F9 | Done needs a receipt; second opinion by AI provider (D1) | F8 | lane tests: a different provider asked for when one is on the board, a different principal when none is, a board requiring either; complete without evidence refused | pending |
| F10 | PracticeHint content, once per person per practice | F8 | the operator reads each hint; a reset from Settings | pending |
| F11 | MCP Apps view of the FlowRunner and the floor | F7, plugins G3 | one host by hand (Claude Desktop) | pending |
| F12 | Proof on the home base server and the phone | all | a vibecoder's first board, worked by Claude and checked by Codex, watched on the phone | pending |
| F13 | Processes as data: types, hierarchy, fields, minimum requirements, naming rules, scaffolding; `extends` a shipped process; Basic, Agile and Scrum shipped | F8 | store tests: a requirement refuses a move with its rule; an inherited process changes only what it names | pending |
| F14 | Taxonomy (area, cycle), provenance and typed references on every item | F13 | tests per provenance source; a broken reference flagged | pending |
| F15 | The Research process and the mind map view | F13, F14 | an AI's deep research lands with its sources and links to the decision it fed | pending |
| F16 | The Video process: Bible, Asset, Script, Sequence, Scene, Shot, Take; storyboard and shot-list views | F13, F14 | a short film's shots planned from a script, frames attached, a Take approved | pending |
| F17 | The process editor in Settings, versioned on the chain | F13 | the operator adds a field and a state to an inherited process from the phone | pending |
| F18 | **Three failures, then another AI** (the operator, 2026-12-19: "understand after 3 failures they have to get help from another and have it tailored for AI to share notes and be per project"): an AI that fails the same step three times hands it, with its notes, to a different AI (another vendor where one is on the project); three more failures bring the person in, on their phone; the notes are the project's, read by every AI on it | F9 | lane tests: the third failure hands off with the notes; the sixth asks the person; a handoff never goes back to the AI that failed | not started |

## Risks and approved decisions

- Approved: trust by default, irreversible asks (2026-10-30); coarse scopes (2026-11-29);
  Svelte on ColdLight (2026-11-25); AgenticFF's meaning (2026-11-29).
- Decided 2026-12-04, **D4**: the action groundwork (F2 to F7) lands before Desktop Commander's views in the chat (the file preview with its editor, the config editor; parity gate A10), which are then built on actions.
- Decided 2026-12-04, **D5**: Devagotchi's `give_feedback` (parity gate A9) returns a link to the hub owner's feedback address, set in hub settings and by default the project's GitHub issues, with a summary (tool counts, OS, version) the person reads and edits before sending; the tool itself sends nothing.
- Stated deviation, 2026-12-05, F3: the first action is the add-a-machine screen's
  `machines_add` with the tool `machine_add`, not AgenticFF ticket create as F3's row first
  said. D2 puts F2 to F7 at the start of step 7a, and ticket create is not on the typed API
  yet: it belongs to the AgenticFF step (7b) and becomes an action there.
- Decided 2026-12-03, **D1**: both rules are supported. By default the Second-opinion station
  asks for a different AI provider when the board has one available, and accepts a different
  principal when it has none; a board can require either.
- Decided 2026-12-03, **D2**: F2 to F7 land at the start of step 7a, before Desktop Commander's
  screens; F8 to F10 and F13 to F17 in 7b.
- Decided 2026-12-03, **D3**: the Video process is a shipped AgenticFF process on the same
  engine, with the storyboard and shot list as views over Shots.
- Risk: elicitation support is uneven and the spec still marks URL mode as changeable; the
  `needs_input` answer is the baseline every client gets, so nothing depends on it.
- Risk: MCP Apps views pass typed values through the host, so they never take secrets (§3.2).
- Privacy: a `secret` is stored sealed per account, never shown again, never sent to an AI.

## Verification receipts

None: a plan. Research read 2026-12-03: MCP elicitation (spec 2026-07-28), MCP Apps overview
and client matrix, canimcp URL-mode support; Azure Boards default processes; Flow Production
Tracking's entities; code on main `5b880c9`.

F2 (branch `increment-345/actions-f2`, from main `69363b1e`): the commands and counts are in
its row above, run on Windows against a Postgres 18 in Docker. Not run: Linux CI.

F3 (branch `increment-346/actions-f3`, from main `077065ec`): the commands and counts are in
its row above, run on Windows against the test Postgres in Docker. Not run: Linux CI, the
Python probes and journeys (`tests/hub_probe.py` asserts no audit name F3 changed).

F4 (branch `increment-347/actions-f4`, from main `8ed669be`): the commands and counts are in
its row above, run on Windows against the test Postgres in Docker. Not run: Linux CI, the
Python probes and journeys, a real service's key, the page in a real browser. Not decided
here: a cap on the open requests one account may have (none yet; expired ones are swept).

## Delivery

Implementation: F2 and F3 merged to main (`077065ec`, #346; `8ed669be`, #347); F4 built on
its branch; F3b and F5 to F17 pending. Validation: F4's row. Push: pending. PR: not_created.
Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
