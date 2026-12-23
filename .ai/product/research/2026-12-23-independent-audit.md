---
status: active
area: product
kind: research
updated: 2026-12-23
---

# The independent audit of 2026-12-23: 14 claims, each with its verdict and evidence

Audited commit: **f7f77d75** (origin/main at 2026-12-23 08:23 -0500). During the audit main moved one
commit, a87a3dab (Claude Code hook settings only, 2 files), which changes no product code.
Live site: **devagotchi.com**, read with GETs only: no sign-in, no claim, no form, no SSH.
Local runs: a worktree of its own with its own target dir (both deleted afterwards), the binary built
from f7f77d75, a fresh Postgres database for every run, Chrome.
Its evidence files (logs, screenshots, the files named in backticks below) are kept outside the
repository, with the session that made them; this page is their summary.

## Verdicts

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 1 | devagotchi.com serves a recent build, claim open, MCP 401 with OAuth metadata, blog/guides/help/changelog, TLS valid, invite-only | **PARTLY** | `live-wellknown.txt`: `"build":"main-14afe25"` (core commit 2026-12-23 05:17, 2 commits behind main), `"sign_up":"closed"` (= invite only, `engine/hub/src/tenancy/access/model.rs:258`). `live-session-flags.txt`: `/api/v1/identity/claim` → `{"state":"open"}`. `live-endpoints.txt`: `/mcp` → 401 with `Www-Authenticate: Bearer resource_metadata=…`; both OAuth metadata documents 200; `/blog` `/guides` `/help` `/changelog` 200. `live-tls.txt`: Let's Encrypt cert for devagotchi.com, valid to 2027-01-24, verify OK. **But** the landing promises sign-up "for free with Google, GitHub or your email" and "your account is made the moment it connects" (`live-shots/live-landing-1280.png`), while the sign-in page offers only email and password (`live-shots/live-auth_login-1280.png`) and sign-up is invite only; `/healthz` says `"mail":{"configured":false}`, so "Forgot password?" cannot send anything there. |
| 2 | The bare IP the server's IP address serves TLS | **FAIL** | `live-tls.txt`: handshake ends with `tlsv1 alert internal error` (alert 80), curl `SEC_E_INTERNAL_ERROR`; plain HTTP redirects to the failing `https://the server's IP address/`. Cause found: `live-tls-ask.txt`: the live hub's own `GET /tls/ask?domain=the server's IP address` answers **`no`** (404), so Caddy never asks Let's Encrypt for the IP. |
| 3 | The claim end to end: one-hour single-use link, built-in password, master account (username and email sign-in), names, age attestation, no date of birth | **PASS (locally)** | `test-claim_browser.log`: 11 PASS, `CLAIM BROWSER PASSED`, 34 s. `db-claim-age.txt`: `auth_accounts` has `age_attested`, `age_threshold`, `age_attested_at`, no birth/dob column anywhere in the schema. One hour: `engine/hub/src/identity/accounts/claim/tests.rs:104`; spent code refused (409 `claimed`). Screens: `admin/shots/01-claim-step1.png`, `02-claim-step2.png`. Not tried on the live site (forbidden). |
| 4 | The M1 journey (claim, own space, `<name>.hub.<domain>` over TLS, AI over OAuth, `whoami`, invite, second space refusing the first's token) | **PARTLY** | Bare hub, here: `test-m1_journey_bare.log`: 8 PASS, `M1 JOURNEY PASSED (a bare hub, http://localhost:15547)`, plain HTTP. Through Caddy: CI run 51282326685 job `hub (compose)` ran `python ../../tests/m1_journey_browser.py --channel chrome --stack .` and passed (`ci-51282326685-hub-compose.log` lines 1137, 1233-1241, `https://ada.hub.localhost:8443/mcp`), https://github.com/devagotchi/devagotchi/actions/runs/51282326685. That TLS is **Caddy's own local CA on `*.hub.localhost`**, not Let's Encrypt, at 9b1995ca, which is 10 commits and 267 files before f7f77d75; push CI skips the job (`ci-latest-push-runs.txt`). On devagotchi.com no space exists (unclaimed), and `hub.devagotchi.com` and a random space name both fail the TLS handshake (`live-tls2.txt`). |
| 5 | Sign-up administration in Cloud Admin: the rule (nobody / invite only / waiting list / open), invites (single and multi-use, expiry, plan, early-adopter grant), the waiting list | **PARTLY** | `test-admin_browser.log`, screens in `admin/shots/`. The rule changes from the UI for 3 values, and the service card and sign-up page follow each one (`06-signups-rule-open/early_access/closed.png`). **"Nobody" is not in the UI** (3 buttons, `05-signups-rule-start.png`); set through the API, Cloud Admin shows a raw `none` badge and no choice selected (`06-signups-rule-nobody-via-api.png`). Invites: single-use 7 days and multi-use 30 days with plan Free and an early-adopter grant to 2027-06-30, both made in the UI (`08`, `09`, `10`); Grace used the single one, Hedy and Ivan the multi one, a reuse of the single one is refused (`11-signup-kat-single-reused-form.png`, `12-invites-after-use.png`). Waiting list: a stranger asks, waits, appears, is let in (`13`, `14`, `15`), but **the list shows only a space id** (`t-d6d9ddf2-…`), no name or email (`14-waiting-list-with-alan.png`). |
| 6 | Roles and permissions: matrix coverage, a customer cannot open Cloud Admin | **PARTLY** | Matrix: 114 rows, one per typed endpoint (`engine/hub/src/authz/matrix/model.rs:62-202`); its five proof tests pass in CI (`ci-51343137089-hub-postgres.log`, 1405 of 1405). **The hub also serves about 234 static route paths outside the matrix** (`routes.json`, listed below). Customer: Grace gets 404 `not_found` on `/api/v1/tenancy/console`, `/api/v1/tenancy/invites` and the sign-up rule, and `/cloud` says "Cloud Admin is for the people who run this hub" (`admin/shots/16-customer-opens-cloud.png`): PASS. |
| 7 | Feature flags: declared flags, hosted defaults, `not_available` when off, UI hides it from `identity_session_get` | **PARTLY** | Five flags, `engine/hub/src/flags/model.rs:157-167` (list below). Off for everyone through `flags_set`: `ops_insights_get` went from 200 to 404 `not_available`, the session answer says `"analytics.dashboards": false`, and Activity left Cloud Admin's menu (`admin/shots/17-cloud-nav-dashboards-on.png` vs `18-…-off.png`): PASS. **No screen lists or changes flags**: no UI file calls `flagsList`/`flagsSet` (the code's own note: "until Cloud Admin › Settings › Flags is built", `flags/model.rs:12`). **The live build sends no `flags`** in `identity_session_get` (`live-session-flags.txt`): the field arrived in b2af0df4, after the deployed 14afe25. Hosted defaults read from code only; I could not see live values without signing in. |
| 8 | Logging and measurement: JSON logs with request ids and secrets scrubbed, the Installs page, OpenTelemetry off by default | **PARTLY** | `admin/hub-logs/hub.2026-12-23.jsonl`: 9 of 9 lines are JSON; the one line inside a request carries `request_id` (`r-0874e262c41f440f`); no password, invite code or email in any log. **The claim link with its code is written to the log** at start (by design, ADR 0020 calls it "not a secret"). The whole drive (claim, 4 sign-ups, invites, rule and flag changes) produced only 9 lines. Installs page renders (`admin/shots/19-installs.png`, "This hub takes no reports"). **Every self-managed install sends its daily report to `https://app.devagotchi.com/api/v1/telemetry/reports`** (`engine/hub/site/default/site.json:17`), which answers 404 "No hub at this address" (`live-telemetry-endpoint.txt`). OpenTelemetry: `OtelConfig::default()` has `endpoint: None` (`engine/hub/src/config/observe/mod.rs:68-75`): off by default, PASS. |
| 9 | Machines: link and run a command on Linux and Windows here; macOS evidence | **PASS on Windows and Linux here; macOS unproven since 2026-12-21** | Windows, here: `test-e2e-windows.log`, `E2E PASSED`, 389 `ok`, 71 s (steps below). Linux, here (Debian bookworm in Docker, `rust:1.99.1-bookworm`, built from the same tree): `linux/e2e-linux.log`, `E2E PASSED`, 390 `ok`, 61 s; build `linux/linux-build.log`, 9 min. macOS: no Mac here. CI's last green macOS on every leg was nightly 50879867872 (2026-12-21). In the last nightly 51119129385 the Apple-silicon jobs (core macos-latest, host-install macos-15, e2e macos-15) **never got a runner**: 0 steps, cancelled after 15 min. Only `e2e (macos-15-intel)` ran and passed, including link enroll, a probe through the link and `run` (`ci-nightly-e2e-macos15-intel.log`). |
| 10 | Plugins: `tests/plugins_connect.py` with Claude Code and Codex | **PASS (locally)** | `test-plugins_connect.log`: 294 PASS, 0 FAIL, `PLUGINS CONNECT PASSED in 38.3 s`; Claude Code 2.1.357, codex-cli 0.177.4; 4 address forms on a commercial hub plus a self-hosted hub; `plugins-receipt.json`. Limits: Claude's model is the test's scripted stand-in (`tests/fake_anthropic.py`), all over localhost HTTP, not against devagotchi.com. |
| 11 | The UI: ColdLight families and components in Storybook, Foundations and three real pages at 390 and 1280, `npm run test-stories` | **PARTLY** (Storybook passes; the real app has defects it does not catch) | `ui-build-storybook.log`: built in 237 s, 591 stories. `storybook-shots/`: all 27 Foundations stories at 1280 and 390, no console error (one favicon 404), no sideways overflow at 390 (`storybook-shots/results.json`). The six families (chrome, flat, glass, neumorphic, retro, stark) render, each distinct (`storybook-shots/foundations-depth--the-six-steps-in-every-family-1280.png`); the Families page itself shows four of them. `ui-test-stories.log`: **384 files, 2364 tests passed**, 211 s. Real pages on a claimed local hub (`app-shots/`, `/home`, `/machines/add`, `/account/address`, `/cloud/signups/invites` at 390 and 1280): no sideways overflow, but **every page logs Content-Security-Policy errors** (two inlined fonts blocked by `font-src 'self'`, an inline style blocked by `style-src 'self'`; `app-shots/results.json`), "Add a passkey" is a default browser-blue link (`app-home-1280.png`), the side rail's background stops below its last entry instead of running the window's height, visible without scrolling in a 1280x900 window (`admin/shots/14-waiting-list-with-alan.png`, `app-home-1280.png`), and `/account/address` shows no app shell (`app-account_address-390.png`). |
| 12 | Dedicated hubs for clients: provision, list, tag, manage | **FAIL (not built)** | Nothing in core or in the commercial repository provisions, lists, tags or manages a hub for a client, and no screen does. `.ai/poam.md:122` (item 60, "A managed instance is set up by hand", Open) and `:129` (item 67, moving a customer to a dedicated cell, Open). The cloud crate's front door: "Provisioning (C5) replaces `TenantHooks` here, in its own module, next." (the commercial repository's `crates/cloud/src/main.rs:13`). What exists: the hand-run scripts `deploy/compose/install.sh` and `deploy/proxmox/hub-up.sh` (the latter tested only against a stub Proxmox, `tests/proxmox_hub_up.py`). |
| 13 | Code organisation against ADRs 0021-0025 | **FAIL (far from them)** | `bebop-check-all.txt`: "15 rules checked, no violations, 11 warnings", but the pass rests on **354 baselined exceptions**, and **17 rules the ADRs name do not exist** (`adr-rules-exist.txt`). My own measures (`layout-measure.json`) are in the section below. |
| 14 | The nightly CI: latest full run's red jobs and why | **FAIL** | Last scheduled run 51119129385 (2026-12-22, 8f4d0360, `ci-nightly-51119129385.txt`), https://github.com/devagotchi/devagotchi/actions/runs/51119129385: red `hub (postgres)` and `e2e (ubuntu-24.04)`; three macOS jobs cancelled with no runner. Newest full run, by hand, 51282326685 (2026-12-23, 9b1995ca): red `e2e (ubuntu-24.04)` and `core (ubuntu-24.04-arm)`; all macOS cancelled. Details below. |

## What is missing, claim by claim

**1. The live site.** The checks listed in the claim pass. What a visitor reads does not match what the
hub does:
- The landing offers sign-up "for free with Google, GitHub or your email" and an account made "the
  moment it connects". The hub is invite only and its sign-in page has no Google or GitHub button.
- `/healthz` reports mail not configured, so password reset by email cannot work on the live hub.
- `app.devagotchi.com` answers "No hub at this address", yet the landing's own illustration still shows
  `app.devagotchi.com/oauth/authorize` and `curl … https://app.devagotchi.com/join/…`.
- The deployed build is 14afe25, two commits behind main. f7f77d75's Release was still building its
  macOS archives when I looked (run 51343137155).
- Why it is invite only: `SIGN_UP`'s default for the hosted edition is `invite_only`
  (`engine/hub/src/tenancy/access/model.rs:215-218`, ADR 0020), so a fresh commercial install starts
  there.
- Why it is live although nobody claimed it: ADR 0010 puts every main push on devagotchi.com. An
  unclaimed hub serves its public pages and a claim page that anyone can open, but nobody can claim it
  without the code that `devagotchi hub claim-link` prints on the server.

**2. The bare IP.** The hub refuses a certificate for its own IP. `certificate_allowed` says yes to an
IP only if it is an `Address` entry on the hub's list of names (`engine/hub/src/hosts/service.rs:194-198`),
and the live `/tls/ask` says `no`. So the address is not on that list on the server. The likely cause is
`DEVAGOTCHI_HUB_PUBLIC_IPV4` unset in the server's `.env`, or the IP never added under Settings ›
Domains. I could not confirm which without server access. The code path for IP certificates (Let's
Encrypt's short-lived profile, `deploy/compose/compose.yaml:189-235`) has never answered on the live
server.

**3. The claim.** Works locally in a real browser. Not proven on devagotchi.com (I was not to claim it),
and the email step cannot work there until mail is configured.

**4. M1.** Missing: M1 over real TLS on a real domain. It ran over plain HTTP here, and through Caddy only
with Caddy's own CA on `localhost` names, 10 commits ago. Nothing per push runs it through Caddy. No space
address under `hub.devagotchi.com` has ever been served with a public certificate.

**5. Sign-up administration.**
- The UI has three of the four rules. "Nobody" can only be set through `flags_set`, and then the page
  shows a raw `none` badge with no choice selected.
- "Multi-use" means unlimited until expiry. There is no "N uses" choice.
- The waiting list and the customers list show a space id (`t-…`), not the person's name or email, so an
  operator cannot tell who they are letting in.

**6. Roles.** The matrix covers only the typed API (114 endpoints). The hub serves about 234 more route
paths whose access is decided in their handlers, not in the matrix. By group (full list in `routes.json`):
- server-rendered app and admin pages: `/app/*` 41, `/admin/*` 16, `/orgs/*` 12, `/operator/*` 7,
  `/machines/*` 9, `/approvals/*` 5, `/account/*` 4, `/owner*` 2
- older JSON API: `/api/v1/orgs/*` 12, `/api/v1/projects/*` 11, `/api/v1/principals/*` 4,
  `/api/v1/access-requests/*` 4, `/api/v1/tasks/*` 3, `/api/v1/resume-alerts/*` 3, and roles, policies,
  workflows, grants, events, machines access, me, config, stream, tokens, invites/accept,
  telemetry/reports, claim-next, protocol, sandbox-policies, settings/principals
- sign-in: `/auth/*` 12, `/oauth/*` 5, `/passkey/*` 4, `/.well-known/*` 4, `/device`, `/link`,
  `/join/*` 3, `/go/*` 6, `/add*` 3
- static and site: `/assets/*` 13, `/dist/{name}`, the site pages, robots, sitemap, feed, `llms*.txt`,
  `/sw.js`, the manifest, `/healthz`, `/billing/health`, `/webhooks/github/issues`

(The count is from static `.route("…")` calls in non-test code; the typed endpoints mount through their
declarations, so they are not in it.) Also, the compiler reports `authz::store::can_in_postgres`,
`authz::store::act_as` and `Authz::can_in_postgres` as never used (`build-devagotchi.log`).

**7. Flags.** The five flags, and what each defaults to:

| Flag | Kind | Hosted `main` and `release` | Self-hosted | dev and ci builds |
|---|---|---|---|---|
| `analytics.dashboards` | release, remove by 2027-01-31 | off | on | on |
| `notify.push` | release, remove by 2027-01-31 | off | on | on |
| `tenancy.own_domains` | release, remove by 2027-01-31 | off | on | on |
| `dns.untried_adapters` | release, remove by 2027-01-31 | off | on | on |
| `tenancy.sign_up` | ops | `invite_only` | `nobody` | `open` |

Missing:
- any screen to see or change a flag;
- the live hub's UI cannot hide anything by flag yet, because its build predates the field;
- I could not show `notify.push`'s own refusal: on my hub a signed-up customer is refused
  `not_a_person` before the flag gate runs (`engine/hub/src/notify/http.rs:184-196`).

**8. Logs and measurement.**
- The default telemetry target is dead (`app.devagotchi.com`), so nobody's daily report can arrive at
  devagotchi.com's Installs page unless each install overrides the endpoint.
- The log says almost nothing about what happens: sign-ups, invites, rule and flag changes produce no
  log line. They may be in the audit chain; I did not read the chain.

**9. Machines.**
- Windows, here: broker over a named pipe; stdio adapter (granted and account brokers); hub over IPC
  (`machines`, `machine_inspect`, `operation_start`, and `run` returning output and exit code);
  `hub enroll` one-time code; `link enroll`; a spent code refused (exit 2); the hub probe through the
  link; the link stopped (offline), then restarted; the broker stopped, then restarted; `hub revoke`;
  the revoked link exits 2 and the revoked device is refused.
- Linux, here: the same stages, all passed, over a Unix socket (`"os": "linux"` in both brokers'
  capabilities), plus the promote-hub dry run.
- Skipped on both: the analytics probe (needs a ClickHouse container) and `machine_update` (needs two
  builds).
- macOS: nothing has been proven on Apple silicon since 2026-12-21, because its CI runners did not
  start.

**10. Plugins.** Passed with the real CLIs. Not tested against the live service, and with a stand-in for
Claude's model.

**11. UI.** Storybook is in order: it builds, every Foundations story renders at both widths without
an error, the six families are distinct, and the story tests pass (light and dark, phone and computer).
The real app, served by the hub, is not held to the same standard:
- its Content Security Policy blocks two fonts that Vite inlines as `data:` URLs, and an inline style,
  on every page, so some type and some styling silently do not apply;
- "Add a passkey" is an unstyled link;
- the side rail's background stops below its last entry instead of filling the window's height;
- `/account/address` has no navigation.

None of this shows in Storybook, because the stories run without the hub's CSP and shell.

**12. Dedicated hubs.** Not built: no data model for a client's hub, no provisioning, no list, no tags,
no screen. Standing one up is a person running `install.sh` or `hub-up.sh` by hand.

**13. Organisation, measured on f7f77d75.**

| Measure (ADR) | Today |
|---|---|
| Rules the ADRs say bebop holds (0021-0025 *Confirmation*) | 17 named rules do not exist, among them `boundary.layer-dependencies`, `naming.role-names-are-not-folders`, `layout.front-door-size`, `boundary.other-domains-through-their-service`, `docs.area-card-per-domain`, `shape.sql-only-in-store`, `boundary.environment-at-entry-points`, `boundary.own-config-only`, `boundary.sealing-through-the-vault`, `naming.migration-names`, `docs.routers` |
| Baselined exceptions that let bebop pass | 354: `naming.domain-role-files` 260, `layout.file-size-cap` 35, `layout.tests-with-their-domain` 30, `layout.module-home` 18, `shape.tests-per-subject` 11 |
| Files over 500 lines (0021 point 4) | 35 Rust (22 not tests; largest `engine/hub/src/workflows/tests.rs` 1746, `engine/hub/src/site/model.rs` 1455); 3 UI (`AppNav.svelte` 632) |
| SQL outside `store.rs` (0023 point 2) | 145 non-test Rust files (101 in the hub: identity 41, machines 28, tenancy 10, ops 7, catalog 5 …; AgenticFF 31), against 20 `store.rs` files holding SQL |
| Hub domains without an area card (0021 point 8) | 16 of 28 domain folders have none (catalog, config, content, feedback, flags, input, kernel, machines, mcp, notify, offers, ops, settings, site, updates, workflows); 3 more (authz, dns, login) only under another domain's card; 14 of 18 crates have none |
| Config read outside `config/` (0022 points 4-6) | 67 non-test hub files import `crate::config` outside it; 10 read the environment outside it; `config/` still defines other domains' sections in 20 files |
| Role-named folders (0021 point 4) | 5: `agenticff/http`, `agenticff/mcp`, `identity/cli`, `tenancy/orgs/api`, `tenancy/service` |
| Front doors over 200 lines (0021 point 6) | 144 of 328 `mod.rs` (94 of 241 in the hub; `workflows/web/mod.rs` 1080); about 167 of the hub's 241 lack one of Owns, Serves, Settings, Depends on (a text heuristic) |
| UI pages importing another page's files (0013, 0024) | 3: `(app)/+layout.svelte` → `ops/calls/DevStatsDrawer.svelte`; `home/HomeView.svelte` → `asks/AsksList.svelte`; `ops/calls/fixtures.ts` → `ops/tokens/fixtures.ts`. Plus 89 imports of shared helpers kept in route folders (`page-nav.ts`, `domain.ts`, `access.svelte.ts`). |

How far: the ADRs were accepted on 2026-12-22, and the work they create (POA&M 111-113, 133-135) is
open. The checks that would hold the code to them are not written, and every measure above is where the
ADRs found it.

**14. Nightly.**
- Run 51119129385, `hub (postgres)`: 1 of 1292 failed,
  `tenancy::address::tests::domains::a_domain_goes_live_only_when_both_records_check_out`, which
  panicked at `engine/hub/src/tenancy/address/tests/dns.rs:31` with `AddrInUse` (a test binding a fixed
  port).
- Run 51119129385, `e2e (ubuntu-24.04)`:
  - `file_mutation_concurrency.py`: `ipc_timeout` broke "exactly one winner";
  - the browser step: `failed: operator analytics workflow app` (operator: `ERR_HTTP_RESPONSE_CODE_FAILURE`
    at `/home`);
  - the first-connect journey: "FAIL the signed-in browser gets the approval screen".
  - Log: `ci-nightly-e2e-ubuntu.log`.
- Run 51282326685 (by hand, newer), `e2e (ubuntu-24.04)`: `operator_browser.py` timed out waiting for the
  tenant's id on the page, and `clients_oauth.py` timed out in its claim.
- Run 51282326685, `core (ubuntu-24.04-arm)`: the runner received a shutdown signal (exit 143).
- Both runs: every Apple-silicon macOS job was cancelled before a runner took it.
- No scheduled run for 2026-12-23 had appeared by 15:20 UTC (cron `41 9 * * *`).
- The last fully green full run was 50879867872 (2026-12-21).

## What I could not test, and why

- Anything on the live hub behind sign-in: Cloud Admin, its flags' values, invites, its logs. I was not
  to sign in or claim.
- The server's configuration (why the IP is not on its list, whether mail is set): no SSH.
- macOS: no Mac here; CI's Apple-silicon runners did not start.
- The audit chain's contents, a phone push on a real phone, and real Claude, ChatGPT or Codex models
  (the plugin test uses a stand-in for Claude's model).
