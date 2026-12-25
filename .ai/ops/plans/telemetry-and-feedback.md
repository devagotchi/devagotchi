---
status: implemented
category: ops
type: plan
updated: 2026-12-25
---

# Telemetry and feedback: Desktop Commander's last two capabilities, done honestly

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-12-04 and 2026-12-05. The solo release needs every Desktop
  Commander capability, and "you are missing at least 2 capabilities from desktop commander ...
  telemetry and i tihnk feedback forms". Telemetry, decided 2026-12-05 in three steps: on by
  default; "be honest the more users share the more we better the experience and grow and get
  more users and can offer bettter free limits and capabilities and features"; then "We want to
  really consider requiring it if possible where we walk the gray line for GDPR but collect the
  telemetry that allows us to avoid gdpr or have it so solo/founder if really necessary we can
  allow opt-out but not super easy", and "We get telemetry data from the server and the plugin".
  Feedback decided 2026-12-04 (D5, [agenticff-factory-flow.md](../../agenticff/plans/agenticff-factory-flow.md)).
- PR: #350 (telemetry, merged `47be24a2`); #351 (feedback, merged `5dc8413d`)
- Branch / baseline: `increment-350/usage-sharing` (telemetry, #350), from main `9e38f477`;
  `increment-351/feedback-form` (feedback), on top of it.
- Objective: a hub sends one small, anonymous telemetry report a day, which its owner reads
  before it leaves and sees each time it was sent; and a person gives feedback from their AI or
  the hub through a page that sends nothing itself.
- Non-goals:
  - Any event stream, per-call send, install ping, or send at the moment telemetry is turned
    off (Desktop Commander's complaints, [teardown](../../machines/research/2026-11-03-desktop-commander-teardown.md) §2).
  - Sending from the broker, the link, the MCP adapter, an installer or the plugin: only the hub
    sends (`deny.toml` keeps the others without an HTTP client, except `read_url`).
  - A third-party analytics service. The receiver is this project's own code.
  - Limits or features that depend on telemetry. Turning it off costs nothing.
  - `track_ui_event`: it comes with the in-chat views (parity A10).
- Related: [desktop-commander-parity.md](../../machines/plans/desktop-commander-parity-plan.md) A9, A11 and B8;
  [G14 rule 4](../../engine/patterns/shared-rules.md) (metadata allow-listed, never content);
  [plugins.md](../../clients/plans/plugins.md) (the plugin's connection); `engine/hub/src/ops/`;
  [docs/telemetry.md](../../../docs/telemetry.md), the page that says what is sent.

## 1. The decision, as the product states it

Written once (`ops::telemetry::WHY` and `HOW_OFF`); the start line, `/admin/telemetry`, the
installers and `docs/telemetry.md` say the same, and a test keeps the doc word for word.

1. **Part of the free edition, on by default.** No switch on a page. A deploy turns it off
   (`DEVAGOTCHI_TELEMETRY=off`, or `telemetry.enabled` in the config file), written down in
   `docs/telemetry.md`: possible, not one click. The installers keep that choice when re-run.
2. **Honest about the exchange.** "It is how the free edition is paid for: it shows us what to
   fix first, and the more hubs send, the better the free limits and features we can offer."
3. **Anonymous by design.** Counts, the build, operating systems and processors, outcome codes,
   a bucketed age, and an id random for each report alone (no persistent install id), so two
   reports of one hub cannot be joined. Never a command, path, file content, name, email or
   address. The receiver never keeps the sender's address. Whether this is anonymous data for
   GDPR is for counsel (Q2), as is the licence wording (Q3).
4. **Shown first, every send listed.** `/admin/telemetry` shows today's report as it would be
   sent and every report made, byte for byte, with when, where and the answer.
5. **Nothing early, nothing extra.** Nothing in the first 24 hours after a hub first starts;
   nothing at install or start; nothing to say it was turned off. A development build and a run
   under CI send nothing.
6. **The plugin through the hub.** The plugin says its version on its own connection
   (`X-Devagotchi-Plugin`); the hub counts calls by AI client family and plugin version. The
   plugin sends nothing itself.

## 2. Built (T2 to T6)

- Report: [`ops/telemetry/report.rs`](../../../apps/hub/src/ops/telemetry/), fields
  listed in `docs/telemetry.md`, checked against fixed vocabularies; a tool the hub does not
  declare and an outcome that is not a code count as `other`.
- Counting without load: the hourly pass folds new audit lines into `telemetry_counts` by the
  chain's primary key (`seq > counted_seq`), one `INSERT ... SELECT ... GROUP BY` per kind; client
  and plugin counts are an in-memory addition per call, folded in the same pass. No index added,
  no write on a call's path.
- Sender: `ops/telemetry/sender.rs`; receiver: `ops/telemetry/receiver.rs`
  (`POST /api/v1/telemetry/reports` with `telemetry.receive`, strict schema, one row per report
  id, a per-address limit held in memory for an hour only); page: `ops/telemetry/web.rs`.
- Platforms: `LinkFrame::Hello.platform` (`linux-x86_64`), kept in `machine_devices.platform`.
- Migration 0051.

## 3. Feedback (parity A9, D5)

- `feedback.address` on `/admin` → Data and signals → Feedback, a live setting of a new kind,
  text (`config::live::Kind::Text`): an `https://` address or `mailto:` one address. Empty: the
  site's `links.issues` with `/new`, the project's GitHub issues.
- `/feedback` (`ui/src/routes/(app)/feedback/`): a title, the person's own words, and the
  summary the hub adds (its build, OS and edition, its machines by platform, the person's own
  calls for 7 days by tool, with how many failed), all editable. Its button opens the address
  with that text: a new GitHub issue, a new email, or a web form with the text to copy. The hub
  sends nothing.
- `give_feedback` is the same action as the page's `feedback_get` (`Ai::Tool`, no API-key
  scope, effect read, anchor `feedback.page.open`): it answers the page's link and the draft, so
  a person's AI offers it. It is always allowed to a connected app, like `get_usage_stats`. The
  tool list stays within its budget by shorter descriptions of seven other tools.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| T1 | This plan; parity rows A11 (new), A9 and B8 restated | operator decisions above | merged with T2 | built |
| T2 | The report on the hub: `Hello.platform` kept on the machine, the day's report from allow-listed data, `telemetry_*` tables, `/admin/telemetry` with today's report and every report made | T1 | hub tests: the field list equals `docs/telemetry.md`'s; sentinel path, command, email, machine name and account id never in a report; anything outside the vocabulary refused | built |
| T3 | The sender: hourly pass, 24 hour wait, 7 day window, failures listed and retried, off by deploy, exempt in development builds and CI | T2 | hub tests against a local receiver with time set: first send after a day, sent once, too old never sent, off keeps and sends nothing | built |
| T4 | The receiver: `telemetry.receive`, strict schema, one per report id, no address kept, totals on `/admin/telemetry` | T2 | hub test: a field outside the schema, an old day and non-JSON refused; a repeat replaces; no address in any row; another hub answers 404 | built |
| T5 | Said everywhere: the start line, both installers' last lines, README, `docs/telemetry.md`, the public site's FAQ and comparison row; the plugin's version header | T2 | deploy test: install says it, a re-run keeps a hand-set off; plugin test: the header is this release | built |
| T6 | Proven on every OS: the e2e matrix runs the hub suite and the deploy test | T3 to T5 | CI, all legs | done: #350, all 20 checks |
| T7 | Feedback: `feedback.address`, `/feedback`, `give_feedback` as an action | T1 | hub tests (`feedback::tests`), UI tests (`FeedbackView`, 11), the tool list within its budget | done: #351 |

## Risks and approved decisions

- Approved 2026-12-05 by the operator: on by default; honest about the exchange; required in the
  free edition where it can be, with an opt-out that exists but is not one click (a deploy
  setting); data shaped to be anonymous; the plugin counted through the hub.
- Approved 2026-12-04 (D5): feedback goes to the hub owner's address, default GitHub issues.
- Open for the operator:
  - Q1: where the project's receiver runs for good. Today the default endpoint is the
    project's hub, `https://app.devagotchi.com/api/v1/telemetry/reports`; until a hub there runs
    with `DEVAGOTCHI_TELEMETRY_RECEIVE=on`, sends fail and `/admin/telemetry` lists them as
    waiting, then too old. The proxy in front of it must not log that path's addresses.
  - Q2: counsel on whether the report is anonymous data under GDPR.
  - Q3: counsel on licence wording that makes telemetry part of free use (the FSL says nothing
    about it today), and on the install and page words once it does.
- The public site said "Does it send telemetry? No." It now says what is sent; the comparison
  row against Desktop Commander keeps what stays true.

## Verification receipts

- 2026-12-05, Windows, Postgres 18 on 127.0.0.1:56432: telemetry, the hub suite 852 passed;
  bebop clean after the role-file move (the first push broke it).
- 2026-12-05, CI on #350 (head `da57f1dc`): all 20 checks green, the e2e matrix on all seven
  legs, the deploy scripts (install says it, a re-run keeps a hand-set off). Merged as `47be24a2`.
- 2026-12-05, Windows, Postgres 18: feedback, the hub suite 855 passed; UI check, lint, 253
  tests, catalog and build; bebop and the API codegen check clean.

## Delivery

Telemetry (T1 to T6): implemented, validated, pushed, PR #350, merged to main as `47be24a2`.
Feedback (T7): implemented, validated, pushed, PR #351, merged to main as `5dc8413d`.
