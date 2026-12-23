---
status: done
category: ops
type: plan
updated: 2026-12-03
---

# Dev build on the phone, dev stats, and one-step diagnostics export (spec)

Status: **approved by hades on 2026-12-02** ("an internal build where we have the ability to
toggle dev stats for tracking hops, and its execution so we can optimize and improve"); **D1 to
D6 built** as batch B8 of the [solo release](../../product/archive/solo-release.md) on `increment-334/friendly-screens`
(section 7 has what was built, where the code moved on since this spec, and what proves it).
D7 is pending: it runs on hades's phone.
Issue: not_created. PR: not_created (no PR ceremony on this work, by the user's instruction).

Asked by hades on 2026-11-19: install and test the dev build on the phone, switch on dev
stats, and export everything in one step, in a form an AI agent can process. Written beside
[write_pdf](../../machines/archive/write-pdf.md), whose shared font pack (§4 there) this spec's UI also uses.

## 1. What exists today (read from main at c9f6271, not from memory)

| Need | Today | Where |
|---|---|---|
| The phone app | The hub's installable web app (PWA): manifest, icons, service worker, web push. Installable on Android since increments 245 and 246. No native app, no APK, no Android build target | `engine/hub/src/site/pwa.rs`, `engine/hub/src/notify/push/`, `CHANGELOG.md` |
| Phone tests | Playwright emulating a Pixel 7 against a one-user hub, in CI | `tests/android_browser.py`, `.github/workflows/ci.yml` |
| Real-device test | Planned only (increment 253: adb forward, connect over CDP, check the WebAPK) | `.ai/product/archive/one-user-edition.md` (phase 4, milestone M1) |
| A dev build | Builds are named `main-<sha7>` or `ci-<sha7>`, `dev` locally (`devagotchi version`). A hub can follow `--channel main`. `scripts/fetch-main-build.sh` installs a verified main build on a machine | `runtime/devagotchi/build.rs`, `deploy/compose/install.sh`, `release.yml` |
| Build shown in the app | Planned (increment 236: build and channel in the UI and `/healthz`) | `one-user-edition.md` |
| Tracing | No `tracing` crate. Logging is `eprintln!`. The broker writes one plain line per operation to `broker.log` when in the background, with no rotation and no request id | `engine/machine-engine/src/trace.rs`, `service/background.rs` |
| Stats | Recent tool calls and usage: in memory (last 1,000) for local `devagotchi mcp`; the Postgres audit table through a hub | `interfaces/mcp/src/adapter/history.rs`, `engine/hub/src/machines/history.rs`, `ops/audit.rs` |
| Dev mode | None, in the UI or in config | |
| Export | None. The nearest is `devagotchi ai capture export` (AI-session JSONL, off by default, no redaction) | `engine/kernel/src/capture/mod.rs` |
| Android as a machine (a broker on the phone) | No plan; an open operator question | `.ai/product/archive/path.md` |

So the phone half mostly exists (the PWA), and the diagnostics half does not exist at all.

## 2. The target

1. **Install the dev build on the phone, beside the release one.** A hub on the `main`
   channel serves a PWA named "Devagotchi Dev", with its own manifest `id`, `start_url`
   scope and a "DEV" badge on the icon, so Android keeps both apps installed side by side.
   Settings > About shows the build (`main-<sha7>`), the channel and the service worker's
   version (increment 236, pulled forward).
2. **Switch on dev stats.** One toggle, per account, in Settings (see `hub-settings.md`).
   When it is on:
   - The app shows a small drawer with the build, the last 50 API calls (route, status,
     milliseconds, request id), tool calls and errors per machine, the push and service
     worker state, Web Vitals (LCP, INP, CLS), and memory where the browser reports it.
   - The hub records that account's requests at debug level, under their request ids.
   - The machines that account reaches log their operations at debug level too, for as long
     as the toggle is on (the hub tells each link, and the link tells its broker).
   - It turns itself off after 24 hours unless it is switched on again, so a forgotten
     toggle doesn't fill a disk.
3. **Export in one step.** One button, "Export diagnostics", in the drawer, and the same
   from a shell: `devagotchi diag export`. Both make one bundle (§4).
4. **Check a machine from a shell.** `devagotchi diag check` prints the build and channel,
   the config it loaded, where its logs go and their size, whether the hub and link answer,
   and what the PDF spec (§10 there) adds: the font pack and the converters found.
5. **Hand it to an agent without copying files.** The bundle is kept on the hub for 7 days,
   and a Devagotchi MCP tool, `diagnostics_get`, reads it. An agent like Claude can then
   read the bundle directly through the Devagotchi connector. On the phone the button also
   offers Android's share sheet (the Web Share API with a file), or a plain download.

## 3. The tracing it needs first

Without this the export has little to export. It is the foundation and lands first.

- Adopt `tracing` with `tracing-subscriber` (MIT) in the hub, the link, the broker and
  `devagotchi mcp`, replacing `eprintln!` as each file is touched.
- One request id per call, made at the hub (or by `devagotchi mcp` when there is no hub), and
  carried hub to link to broker in the request envelope (`contracts`). Every log line and
  every audit row carries it, so one tool call can be followed across three processes.
- Output as JSON lines, one object per event, with stable field names (`ts`, `level`,
  `target`, `request_id`, `machine`, `tool`, `ms`, `outcome`, `message`). The terminal
  keeps a readable format in the foreground.
- Files rotate daily with `tracing-appender` and keep 7 days by default. `broker.log` keeps
  its name for today's file, so nothing that reads it now breaks.
- The level comes from config, `DEVAGOTCHI_LOG` (the same syntax as `RUST_LOG`), or the dev
  stats toggle, in that order of strength (toggle strongest).
- The browser side keeps a ring buffer of its own: console errors, failed fetches with their
  request ids, and timings, in memory, cleared on reload.

## 4. The bundle

One file, `devagotchi-diag-<build>-<UTC time>.zip`. Zip, because Android and every desktop
open it without extra apps. Inside:

| File | What |
|---|---|
| `README.md` | What each file is, its fields, and the time window. Written for a person or an agent reading the bundle cold |
| `manifest.json` | Bundle schema version, build, channel, hub and machine versions, OS, the phone's user agent, the time window, what was redacted and how many times |
| `hub.jsonl` | The hub's log lines in the window |
| `machines/<name>/broker.jsonl` | Each selected machine's broker log in the window, fetched through its link |
| `calls.jsonl` | Tool calls with request id, tool, machine, outcome and ms (from the audit table) |
| `usage.json` | Usage stats per tool and per machine |
| `client.jsonl` | The phone's ring buffer, and the dev stats drawer's snapshot |
| `config.json` | Hub and broker settings, with secrets replaced by `"<redacted>"` |
| `capture.jsonl` | Optional, off by default: the AI-session capture export |

Defaults: the last 24 hours, the machines the account reached in that window, and at most
50 MB (oldest lines dropped first, and `manifest.json` says so).

Redaction runs on everything before it is written:
- Known secret fields from the config structs (client secrets, webhook secrets, storage
  URLs with passwords, API keys, claim codes).
- Patterns: bearer tokens, `ghp_` and similar token prefixes, private key blocks, and URLs
  with a password in them.
- The count per rule goes in `manifest.json`. Lines are redacted in place, never dropped
  silently.
- `capture.jsonl` is redacted the same way, which fixes its `"redaction":"not_performed"`.

## 5. Where AgenticFF comes in

The full AgenticFF build is the main chat's task and is not built here. Where this spec
touches it:
- The hub depends on `devagotchi-agenticff` already, with no feature gate
  (`engine/hub/Cargo.toml`), and 10 hub files import it.
- The export takes AgenticFF's workflow and run logs through one small trait,
  `DiagnosticsSource`, that AgenticFF implements on its side. Until it does, the bundle has
  no AgenticFF file and the manifest says so.
- The request id from §3 is in the contracts envelope, so AgenticFF's runs can carry it too.
- For the solo founder first: one account, one hub, the toggle and the export work with no
  team, no tenancy and no ClickHouse.

## 6. Milestones

| Step | What | Accepted when |
|---|---|---|
| D1 | Tracing foundation (§3) in the broker and `devagotchi mcp` | One call through `devagotchi mcp` shows the same request id in its log line and its history row; the log rotates; `DEVAGOTCHI_LOG=debug` raises the level |
| D2 | The same in the hub and the link, with the id carried across | One tool call through the hub shows one id in `hub.jsonl` and in that machine's broker log |
| D3 | Dev PWA beside release: manifest id, name and badge by channel; About shows build and channel | On a real Android phone both apps install side by side and show different builds |
| D4 | Dev stats toggle and drawer, with the 24-hour auto-off | Toggle on, make a few calls, the drawer shows them with ms and ids; the broker logs debug lines while it is on and stops after it is off |
| D5 | Export: the button, `devagotchi diag export`, redaction and the bundle | The zip holds every file in §4; a planted fake secret is redacted and counted; Android's share sheet offers the file |
| D5b | `devagotchi diag check` | It reports a missing font pack, a stopped link and an unreadable log as three separate lines |
| D6 | `diagnostics_get` through the Devagotchi MCP tools | An agent lists and reads a bundle through the hub |
| D7 | Real-device check (increment 253, `tests/android_device.py`) runs the D3 to D5 steps over adb | The script passes on hades's phone |

No CI work until the working alpha, as the user said. Each step lands on main when it works.

## 7. What was built (B8, 2026-12-02)

Main had moved far past c9f6271 when this was built: the `ops` domain and its token page
(B5, TOK6), TOK1's per-call measurements kept beside each audit line, and the UI embedded in the
hub binary (B7, now with `rust-embed`). The milestones were adapted to that code, as follows.

| Step | Built | Where it differs from the spec, and why |
|---|---|---|
| D1 | `platform/diagnostics` (`devagotchi-diagnostics`): `trace` (the call a task serves, its id and hops, the debug window), `logs` (JSON lines with `ts`, `level`, `target`, `process`, `request_id` and the event's fields; `<state>/logs/<process>.<YYYY-MM-DD>.jsonl` via `tracing-appender`, 7 kept; `DEVAGOTCHI_LOG` in `RUST_LOG` syntax). The broker logs each request it settles (`service/wire.rs`), and every readable `broker.log` line is mirrored (`trace.rs`). `devagotchi mcp` makes one id per call, logs it and puts it on the history row (`ToolCall.request_id`) | `broker.log` keeps its readable lines and its name; the JSON log is a separate file a day, so nothing that reads `broker.log` changes. There is no config key for the level yet: `DEVAGOTCHI_LOG`, then the debug window. `eprintln!` stays where a file was not otherwise touched |
| D2 | One id carried in `WireRequest.trace` (`platform/contracts/src/trace.rs`): hub (`mcp/handler.rs`) → link (`HubFrame::Call`, only to a link whose hello said `trace: 1`) → broker (local IPC, `platform/ipc`) → render child (`DEVAGOTCHI_REQUEST_ID`). Each process times its hop and the inner ones ride back: the broker's in `TracedWireResponse`, the machine's in `LinkFrame::Result.hops`. The hub keeps them beside the call (`audit::details::Detail.hops`) | The link's hello gained `trace` (rule 3 of the link pattern) and the golden list three lines. A broker too old for a trace refuses it before running anything, and the IPC client asks again without one |
| D3 | `Site::manifest_for(channel)`: a build that is not a release serves "<name> Dev" with its own `id` (`/app-dev`), `start_url` and a DEV band across an SVG icon listed first; `/healthz` and the calls page say the build and channel (`engine/hub/build.rs` reads `DEVAGOTCHI_BUILD`) | The PNG icons carry no band: the hub has no image crate, so the band is on an SVG data URL. Whether Android's install uses it is D7's to show. The service worker's version is not shown |
| D4 | Dev stats per account on the hub (`ops/diagnostics`, 24 hours, in memory): its calls carry `debug: true`, which opens the debug window in the hub, the link and the broker for 2 minutes after each. The hops' times sit beside TOK1's tokens on `/ops/tokens` (the recent list and a call's detail) and on the new `/ops/calls` (About, the switch, each call's id and hops). While it is on, every app page has the dev stats drawer | The switch is on `/ops/calls`, not a Settings page (the UI has none yet), and lives in the hub's memory: a restart turns it off. The drawer lists the last hour's calls from `ops_tokens_get`; Web Vitals, memory and push state are not in it |
| D5 | `devagotchi diag export` (this machine's broker, mcp, link and hub logs, the calls among them, the broker's config and the link's enrollment) and the "Export diagnostics" button (`POST /api/v1/ops/diagnostics`: the person's calls with their hops and cost, `usage.json`, the hub's log lines of those calls, or the whole log and the hub's config for its owner, and the browser's own buffer from `ui/src/api/buffer.ts`). Both go through `bundle::build`, which redacts with five counted rules and holds the parts to 50 MB, oldest lines first. The button saves the zip or offers the share sheet (Web Share API with a file) | A hub does not fetch a machine's broker log through its link: the bundle says to run `devagotchi diag export` on the machine. No `capture.jsonl` and no AgenticFF source yet (section 5); the manifest says so |
| D5b | `devagotchi diag check`: build and channel, each log folder and its size, whether the broker answers, whether an enrolled link has logged, whether the font pack loads, one line each, exit 1 on any problem | — |
| D6 | `diagnostics_get` (`ops/diagnostics/mcp.rs`): no id lists the caller's bundles (kept 7 days, 16 at most, in memory), an id lists its files, an id and a path read one, cut at 32 KiB. It needs no switch, and an API key needs `machines.read` | The hub's tool-list budget grew by this one tool |
| D7 | Pending: the operator's, on the phone over adb | — |

Proof: the tests named in each file's `tests` module, run at `-j 2` on Windows: the diagnostics
crate (13), the broker's traced request over real IPC (`service::wire`), the hub's
`ops::diagnostics` and `site` tests, `diag` in the binary, and the UI's `CallsView`,
`DevStatsDrawer` and `TokensView` tests. The hub's link test of a traced call
(`machines::link::tests::calls`) needs Postgres and runs in CI only.
