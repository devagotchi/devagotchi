# Pattern: measurement, diagnostics and feature flags

How the product measures itself, how far a person can turn diagnostics up, and how behaviour is
switched without a deploy. The operator, 2026-12-18: "proper feature flags that allow us to have
diagnostic measurements and see how the performance latency and measurements a true senior dev
would want to capture, and define those properly with a checklist". The build steps are
[platform-foundations.md](../areas/hub-providers/platform-foundations.md) T1 to T4 and F1 to F4; the
machine side's budgets and workloads stay in
[docs/performance-and-experience-spec.md](../../docs/performance-and-experience-spec.md) (B01 to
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
| 0 Off | default for a self-hosted hub | the JSON-lines log at `info`, the daily anonymous report | always | built |
| 1 Service | the operator (an ops flag, F2) | metrics, sampled traces, errors to the telemetry provider | until turned off | missing (T1) |
| 2 Advanced, per account | the person for themselves, or staff with `support:access` for a customer, audited | debug logs, every trace whole, arguments redacted, the call waterfall on `/ops/calls` | an end time, at most 24 hours | partial: dev stats opens a **process-wide** debug window, so one account's switch logs every account's calls (`platform/diagnostics/src/trace/mod.rs:135`) |
| 3 Global debug | an operator, audited | debug for the whole hub | an end time, at most 1 hour | missing |

## Feature flags

| Rule | Why |
|---|---|
| **The OpenFeature model**: a flag has a key, a type (boolean, string, number, object), a default, and rules that match an evaluation context (account, tenant, role, plan, edition, host) to a value; each evaluation says why it got its value | The CNCF's vendor-neutral standard, so a flag service can be swapped in later with no change at the call sites |
| **Three kinds.** *Release* flags hide unfinished work and carry a remove-by date, after which a repository rule fails; *ops* flags are kill switches and the diagnostic levels, kept; *experiment* flags come later. Who may do something is RBAC (`authz`), never a flag | A flag that lives forever becomes a second, untested branch of the code |
| **Kept in Postgres** (`flags_*`), changed from Cloud Admin → Settings → Flags by `settings:manage`, every change on the audit chain, read into memory and refreshed on change (LISTEN/NOTIFY, as the events stream does) | A check never waits on the store; a change reaches every request at once and leaves a record |
| **Evaluated in one place** (`flags::Flags::get(key, context)`), and given to the signed-in UI for its own context only | No flag read differently in two places |
| **Tested both ways**: each flag has a test with it on and one with it off | Both branches stay working until the flag goes |

Today: no flag mechanism exists. Hub settings (`hub_settings`, `/admin`) and deploy-time switches
(`DEVAGOTCHI_HUB_ANALYTICS`, `DEVAGOTCHI_TELEMETRY`, `DEVAGOTCHI_LOG`) do part of the job without
targeting, expiry or one evaluation path.

## The signals

| Signal | Kind, unit | Labels | Owner | Today |
|---|---|---|---|---|
| Every HTTP route | `http.server.request.duration` histogram, s; count from it | `http.route`, `http.request.method`, `http.response.status_code` | the hub's axum layer | missing |
| Every MCP tool | `devagotchi.mcp.tool.duration` histogram, s | `tool`, `outcome` (ok or the refusal code), `surface` (hub, local) | the MCP dispatcher | partial: each call's hops, newest 1,000 in memory (`ops/audit/details`) |
| Open MCP sessions | `devagotchi.mcp.sessions` gauge | `client` (from the catalog's aliases, bounded) | `mcp::service::Sessions` | missing |
| A call's hops | spans | `hop` | each process | partial: custom hops, not spans |
| Each query | `db.client.operation.duration` histogram, s | `db.operation.name`, `db.collection.name` (the table) | the store (`platform/store`) | missing |
| The pool | `db.client.connection.count` (used, idle), `.wait_time` | `state` | the store | missing |
| Serializable retries | `devagotchi.store.retries` counter | `outcome` | `transaction!` | missing |
| Outside calls | `http.client.request.duration` histogram, s | `server.address` (the provider's host, from the catalog), `http.response.status_code` | providers' check, connections gateway, sign-in providers, Nomen | missing |
| Machines linked | `devagotchi.link.machines` gauge, `devagotchi.link.reconnects` counter | `state` | `machines::link` | partial: each machine's online state |
| Queues | `devagotchi.queue.depth` gauge, `devagotchi.queue.age` s | `queue` (events, analytics export, push) | each queue's owner | partial: the analytics export's pending count in `/healthz` |
| Sign-ins | `devagotchi.auth.sign_in` counter | `method` (password, passkey, provider, email link, recovery), `outcome` | identity | partial: on the audit chain, not counted |
| Errors | `devagotchi.errors` counter by `BridgeError` code; each error with its trace | `code`, `domain` | where refused | missing |
| The process | CPU, memory, open files, async tasks (OpenTelemetry's process and runtime metrics) | none | the runtime | missing |
| The build | `devagotchi.build.info` gauge = 1 | `version`, `channel`, `edition` | start | partial: `/healthz` says the build |
| The browser | LCP, INP, CLS, TTFB (web vitals) | the route template | the UI, sent first-party | missing (T3) |
| The browser's errors | `devagotchi.ui.errors` counter | the route template, the error's kind | the UI | partial: kept in memory only (`ui/src/api/buffer.ts`) |
| The business | sign-ups, first connections, active accounts, usage per tool | plan | `ops/analytics` (first-party, consented) | built |
| A control used (the operator, 2026-12-20: "track our interactions") | `devagotchi.ui.interaction` counter | `control` (the name the control declares, from its screen's `content.ts`: a fixed list, never its words or values), `interaction` (tap, commit, go, toggle, caution), `route` (the route template), `plan` | ColdLight's `interaction()`, so every control is counted once and no screen adds its own; sent first-party in batches, only where the business analytics is on and consented | missing |
| Search visibility (SEO) | `devagotchi.site.crawl` counter; a page's first contentful paint for crawlers from the web vitals above | `crawler` (from `bots.txt`'s list), `page` (the site's page template), `http.response.status_code` | the site's visit recorder (`ops/analytics/visit.rs`), which already tells crawlers apart | partial: crawler visits told apart, not counted per page |
| What each customer uses of the hosted service | the business row above, by plan and tool, and machines linked per plan | `plan`, `tool` | `ops/analytics` | built; read in Cloud Admin › Insights with `insights:read` |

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
