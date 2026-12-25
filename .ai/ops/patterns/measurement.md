# Pattern: measurement, diagnostics and feature flags

How the product measures itself, how far a person can turn diagnostics up, and how behaviour is
switched without a deploy. The operator, 2026-12-18: "proper feature flags that allow us to have
diagnostic measurements and see how the performance latency and measurements a true senior dev
would want to capture, and define those properly with a checklist". The build steps are
[platform-foundations.md](../plans/platform-foundations.md) T1 to T4 and F1 to F4; the
machine side's budgets and workloads stay in
[.ai/engine/plans/performance-and-experience.md](../../engine/plans/performance-and-experience.md) (B01 to
B05, W01 to W15). Checked against the code on 2026-12-18.

## Rules

1. **One standard.** OpenTelemetry for traces, metrics and logs, over OTLP, with its semantic
   conventions for names and attributes (`http.server.request.duration`,
   `db.client.operation.duration`, `http.client.request.duration`). The product's own are under
   `devagotchi.` (`devagotchi.mcp.tool.duration`). Off unless an endpoint is set or a telemetry
   provider is connected (platform-foundations D6).
2. **Measured once, at the owner.** The code that does the work records it: the axum layer every
   route, the MCP dispatcher every tool, the store every query, the HTTP client every outside call.
   Never a second timer around the same work.
3. **Units and kinds.** Durations are histograms in seconds; events are counters; levels are
   gauges. p50, p95 and p99 come from histograms; nothing averages an average.
4. **Bounded labels.** An attribute's values come from a fixed set: the route template
   (`/api/v1/providers/check`, never a path with an id), the tool's name, the method, the status
   class, the outcome code, the plan. Never an account, tenant, email, machine id or raw path on a
   metric; those belong on a trace's span, and only as ids, never as names or addresses.
5. **Nothing private leaves.** No secret, token, password, argument value or file content in any
   attribute, at any level. Arguments appear only at level 2 (below), redacted by the same
   `redact` the connections gateway uses.
6. **One call, one trace.** The request id is the trace id; each hop (hub, link, machine,
   adapter, ipc, broker, render) is a span. A machine's spans come back with the answer, as hops
   do now.
7. **Sampled, errors kept.** Traces are sampled (10% by default), every error and every call of an
   account at level 2 kept whole; metrics are never sampled.
8. **A budget per operation, an objective per budget.** Each operation a person waits on has a
   budget (the machine side's are B01 to B05). On the service, each becomes a service level
   objective over 28 days, alerted on its error budget's burn rate (fast and slow windows), never
   on a single slow call.

## Diagnostic levels

| Level | Who turns it on | What it adds | For how long | Today |
|---|---|---|---|---|
| 0 Off | default for a self-hosted hub | the log at `info` (a JSON-lines file a day, and standard error: plain on a terminal, JSON lines under systemd or Docker; `log.level`, `DEVAGOTCHI_LOG`), the daily anonymous report | always | built (`ops/observe`) |
| 1 Service | the operator (an ops flag, F2: `observe.service`, `settings:manage` through `flags_set`) | metrics, sampled traces, logs to the telemetry provider | until turned off | built, off as it ships: the target is set at start (`otel.endpoint`, `OTEL_EXPORTER_OTLP_ENDPOINT`, or the telemetry provider in use); the flag pauses and resumes the export live, heard within 10 s (`ops/observe/export`); a target connected after start is sent to from the next start |
| 2 Advanced, per account | the person for themselves (`/ops/calls`, `ops_dev_stats_set`), or staff with `support:access` for a customer (`observe_advanced_set`), audited on the home tenant's chain and the customer's | debug logs, every trace whole, arguments redacted, the call waterfall on `/ops/calls` | an end time, at most 24 hours | built: `observe_levels` (migration 0074), read by every process every 10 s; that account's calls alone log at debug (the call's own flag, carried to each machine; `devagotchi_diagnostics::trace`), and support opens its requests only while it lasts |
| 3 Global debug | whoever runs the service (`service:manage`, `observe_debug_set`), audited | debug for the whole hub, every trace kept | an end time, at most 1 hour | built: a window of `observe_levels`, the process's debug window set from it |

## Feature flags

| Rule | Why |
|---|---|
| **The OpenFeature model**: a flag has a key, a type (boolean, string, number, object), a default, and rules that match an evaluation context (account, tenant, role, plan, edition, host) to a value; each evaluation says why it got its value | The CNCF's vendor-neutral standard, so a flag service can be swapped in later with no change at the call sites |
| **Three kinds.** *Release* flags hide unfinished work and carry a remove-by date, after which a repository rule fails; *ops* flags are kill switches and the diagnostic levels, kept; *experiment* flags come later. Who may do something is RBAC (`authz`), never a flag | A flag that lives forever becomes a second, untested branch of the code |
| **Kept in Postgres** (`flags_*`), changed from Cloud Admin → Settings → Flags by `settings:manage`, every change on the audit chain, read into memory and refreshed on change (LISTEN/NOTIFY, as the events stream does) | A check never waits on the store; a change reaches every request at once and leaves a record |
| **Evaluated in one place** (`flags::Flags::get(key, context)`), and given to the signed-in UI for its own context only | No flag read differently in two places |
| **Tested both ways**: each flag has a test with it on and one with it off | Both branches stay working until the flag goes |

How flags sit beside permissions and plans, and the refusal each gate answers, is
[ADR 0027](../decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md)
point 1. Built (F1, 0027-a and -b): the hub's `flags` domain (`apps/hub/src/ops/flags/`): each flag
declared by its owner's `model.rs` (`pub const FLAGS`), the rules staff set in `flags_rules`
(changed only through settings' save path, `settings:manage`, `flags_set`; each change
`flags.changed` on the home tenant's chain and announced on `devagotchi_flags_changed`, which every
hub process listens to), one evaluator `Flags::get` answering OpenFeature's evaluation details, an
endpoint's `flag` declared on its `Endpoint` and refused `not_available` or `turned_off` after its
permission, and `flags::tests::release` failing a release flag past its last day. The flags and
their defaults are listed in [docs/roles-and-permissions.md](../../../docs/roles-and-permissions.md).
The first ops flag is who may sign up, `tenancy.sign_up` (`nobody`, `invite_only`, `waiting_list`,
`open`; read through `tenancy::access::Admission`), which replaced the setting of that key and the
site file's `early_access.mode`. Built since (0027-c, -i): the UI given its flags in the one
answer, and Cloud Admin › Settings › Flags (F3, `apps/web/src/routes/(cloud)/cloud/settings/flags/`):
every flag with its kind and last day (marked when within 14 days or past), what it ships with on
each edition, its rules and the ones it ships with, its value for the person reading and for
someone signed out, a rule added, changed, moved or removed through the page's own confirm step,
and the latest changes with who and when from the chain; the sign-up rule shown there and changed
only on Sign-ups (`flags_set` refuses it `changed_elsewhere`). The diagnostic levels (F2) are built:
level 1 the ops flag `observe.service`, levels 2 and 3 windows with an end time
(`ops/observe/levels`). Not yet: the evaluation context's targeting key (the analytics id, 0027-d).
Hub settings (`hub_settings`, `/admin`) and deploy-time
switches (`DEVAGOTCHI_HUB_ANALYTICS`, `DEVAGOTCHI_TELEMETRY`, `DEVAGOTCHI_LOG`) still do the rest.

## The signals

| Signal | Kind, unit | Labels | Owner | Today |
|---|---|---|---|---|
| Every HTTP route | `http.server.request.duration` histogram, s; count from it | `http.route`, `http.request.method`, `http.response.status_code`, `error.type` (5xx) | the hub's axum layer | built: `ops/observe/http.rs`, with a span per request (`GET /healthz`) and its id in `x-request-id` |
| Every MCP tool | `devagotchi.mcp.tool.duration` histogram, s | `tool`, `outcome` (ok or error), `surface` (hub), `via` (`hub`, or `machine` for a call with a link hop) | the MCP dispatcher | built: `mcp/handler.rs` (a span per call, under its request's); each call's hops also kept in memory (`ops/audit/details`) and in its trace |
| Open MCP sessions | `devagotchi.mcp.sessions` gauge | `client` (the client's family, bounded) | `mcp::service::Sessions` | built: `ops/observe/gauges/service.rs`, from `Sessions::by_client` |
| A call's hops | spans | `hop` | each process | partial: the request and its MCP call are spans of one trace (a trusted `traceparent` continued); the link's and machine's hops are still custom (T2) |
| Each query | `db.client.operation.duration` histogram, s | `db.operation.name`, `db.collection.name` (the table) | the store (`platform/store`) | built: `platform/store/src/metrics.rs`, from sqlx's own timing of each statement; the statement is never kept |
| The pool | `db.client.connection.count` (used, idle), `.wait_time` | `db.client.connection.state` | the store | built: `platform/store/src/metrics.rs` |
| Serializable retries | `devagotchi.store.retries` counter | `outcome` (`retried`, `gave_up`) | `transaction!` | built: `Store::finish` |
| Outside calls | `http.client.request.duration` histogram, s | `server.address` (the provider's host, from the catalog), `http.response.status_code` or `error.type` | providers' check, connections gateway, sign-in providers, Nomen | partial: every call through `providers::vendor` (the providers' check, the DNS adapters); the connections gateway, sign-in providers and Nomen not yet |
| Machines linked | `devagotchi.link.machines` gauge, `devagotchi.link.reconnects` counter | `state` | `machines::link` | partial: the gauge of connected links (`ops/observe/gauges`); no reconnects counter yet |
| Queues | `devagotchi.queue.depth` gauge, `devagotchi.queue.age` s | `queue` (events, analytics export, push) | each queue's owner | partial: the analytics export's pending count in `/healthz` |
| Sign-ins | `devagotchi.auth.sign_in` counter | `method` (password, passkey, provider, email link, recovery), `outcome` | identity | partial: on the audit chain, not counted |
| Errors | `devagotchi.errors` counter by `BridgeError` code; each error with its trace | `code`, `domain` | where refused | built: the counter at the audit chain (`ops/audit`); each refused or failed HTTP request (its JSON's code, else `http_<status>`) and MCP tool call recorded with its request id, route template or tool, status, account and space by id (`ops/observe/errors`, `observe_errors`, 14 days) |
| The process | CPU, memory, open files, async tasks (OpenTelemetry's process and runtime metrics) | none | the runtime | built: `ops/observe/gauges/service.rs` (`process.memory.usage`, `process.cpu.time`, `process.unix.file_descriptor.count`, `process.thread.count` on Linux; `devagotchi.runtime.tasks` everywhere) |
| The build | `devagotchi.build.info` gauge = 1 | `version`, `channel`, `edition` | start | built: `ops/observe/gauges/service.rs`; `/healthz` says it too |
| The browser | LCP, INP, CLS, TTFB (web vitals) | the route template | the UI, sent first-party | missing (T3) |
| The browser's errors | `devagotchi.ui.errors` counter | the route template, the error's kind | the UI | partial: kept in memory only (`apps/web/src/api/buffer.ts`) |
| The business | sign-ups, first connections, active accounts, usage per tool | plan | `ops/analytics` (first-party, consented) | built |
| A control used (the operator, 2026-12-20: "track our interactions") | `devagotchi.ui.interaction` counter | `control` (the name the control declares, from its screen's `content.ts`: a fixed list, never its words or values), `interaction` (tap, commit, go, toggle, caution), `route` (the route template), `plan` | ColdLight's `interaction()`, so every control is counted once and no screen adds its own; sent first-party in batches, only where the business analytics is on and consented | missing; when built, its batches are records in the envelope (`source` `ui`) |
| The installs (POA&M 62) | the daily report (`devagotchi.telemetry/2`), received | the envelope's `hub`, `build`, `channel`, `edition`; the host's platform | `ops/telemetry` (sent), `ops/telemetry/installs` (read) | built: Cloud Admin › Installation › Installs (`ops_installs_get`, `service:read`) |
| Search visibility (SEO) | `devagotchi.site.crawl` counter; a page's first contentful paint for crawlers from the web vitals above | `crawler` (from `bots.txt`'s list), `page` (the site's page template), `http.response.status_code` | the site's visit recorder (`ops/analytics/visit.rs`), which already tells crawlers apart | partial: crawler visits told apart, not counted per page |
| What each customer uses of the hosted service | the business row above, by plan and tool, and machines linked per plan | `plan`, `tool` | `ops/analytics` | built; read in Cloud Admin › Insights with `insights:read` |

## Kept by the hub itself (Cloud Admin › Service)

The instruments always exist, whether or not anything is exported: the hub's own reader of them
(`ops/observe/measure`, an OpenTelemetry periodic reader every minute with delta temporality) keeps
each minute in its Postgres (`observe_minutes`, 2 days; each hour rolled up from every process's
minutes into `observe_hours`, 35 days), so Cloud Admin › Service › Health reads requests, errors and
p50/p95/p99 per route template and MCP tool, the objectives below over 28 days with their error
budgets and the last hour's burn, the store's queries and pool, outside calls by host and the
processes with no outside collector. Each request's trace (`ops/observe/traces`: its spans, its
statements by operation and table, outside calls, a machine's hops, its log lines scrubbed) is kept
as rule 7 says, the slow ones (a second or more) too, for 3 days, at most 20,000 (`observe_traces`),
and read on Service › A request; a customer's only by its own account, the owner, or staff with
`support:access` while the customer is at level 2. Each page is behind its permission (the
access matrix): `service:read` for Health, Errors, A request and Diagnostics; level 2 for a
customer `support:access`; level 3 `service:manage`. Their release flag `observe.screens` was
retired on 2026-12-25, so staff see the service's measurements from the first minute (the
operator's plan of that day, phase 1). Not
built: row-level security by permission on these tables (platform-foundations R3), burn-rate alerts
(F4), the machine-hop objective (it needs T2's split of the machine's own time).

## The envelope

Every record the hub emits carries the same metadata first (`devagotchi_contracts::Envelope`,
`platform/contracts/src/envelope.rs`; JSON Schema `docs/envelope/v1.schema.json`, held equal to
the type by `ops/observe/tests/envelope.rs`), then its own fields. A receiver can tell any
record's contract, origin and meaning before it reads the rest.

| Field | What it is | Rule |
|---|---|---|
| `schema` | The record's contract and version: `devagotchi.signal/v1`, `devagotchi.telemetry/2` | `devagotchi.` and a plain name; a change that breaks a receiver is a new version |
| `id` | Unique for this record; a receiver deduplicates by it | a signal's is stable (sent again, the same); a report's is random |
| `source` | The domain it comes from: `board`, `tenancy`, `audit`, `telemetry`, `ui` | a plain word |
| `kind` | What happened, in the domain's words: `ticket.claimed`, `tool.read_file`, `report.daily` | at most 96 |
| `at_ms` | When, in milliseconds since the Unix epoch | |
| `hub` | The emitting hub's install id: 32 hex, random, made when it first starts (`telemetry_install`, migration 0070), tied to nothing else; shown in full on `/admin/telemetry`, where its owner replaces it (`ops_telemetry_install_reset`, `settings:manage`, on the audit chain); records already made keep theirs | never derived from a name, an address, hardware or an account |
| `edition` | `self_hosted` or `hosted` | |
| `build` | The build (`main-9e38f47`, `0.2.0`, `dev`) | a build name |
| `channel` | `release`, `main`, `ci` or `dev`, from the build | |
| `attributes` | Bounded attributes, at most 16 | names and words from fixed vocabularies, numbers, flags; never an account, a name, an address or anything typed |

The emitters: a signal to an operator's sink (`notify/signals`, where `hub`, `edition`, `build`
and `channel` are keys version 1 gained, optional to a receiver), and the daily telemetry report
(`ops/telemetry`, version 2, which requires them and takes no other field). Not yet on it: the
board events AgenticFF exports to ClickHouse (`devagotchi_agenticff::clickhouse`, its own
repository) and `devagotchi.ui.interaction` (not built).

## Service level objectives (the hosted service)

| Operation | Objective over 28 days |
|---|---|
| An MCP tool call the hub answers itself (no machine) | 99% under 300 ms |
| An MCP tool call through a machine (excludes the command's own run time) | 99% under the machine budgets plus 150 ms |
| A page or API read | 99% under 500 ms |
| Sign-in and the OAuth token endpoint | 99.9% answered, 99% under 1 s |
| Availability of `/mcp` and sign-in | 99.9% |

## Done when

A slow call is found from an alert, its trace read hop by hop, its query seen, and the fix shown
in the next day's histogram; a flag turned on for one account changes only that account's calls,
and its change is on the audit chain.
