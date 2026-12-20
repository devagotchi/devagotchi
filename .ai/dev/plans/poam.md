# POA&M: the plan of action and milestones, worked in sprints

The operator, 2026-12-19: "get your POA&M, and then your sprints for each of these properly so you
stop moving forward until you have it fully implemented and I can start having a VM do pulls we
develop like a true solo dev would setup to see their work evolve into something they can deliver".

**The hosted service, devagotchi.com, is the priority** (the operator, 2026-12-19); the solo founder's
release is important and follows from the same core. Sprints are ordered by it.

A POA&M (NIST SP 800-37; the form FedRAMP uses) lists each known weakness with what fixes it, its
milestones, a scheduled completion date and its status, and keeps every change to a date. Its
weaknesses here are the open lines of [the bar](../../../docs/commercial-bar.md) (Partial or
Missing) and what the operator named on 2026-12-18 and 19. The plan rows each item points to keep
their detail; this file decides **the order and when an item is done**.

## Rules

1. **One sprint at a time.** Only the active sprint's items are worked. A failure found on the way
   is fixed when it blocks the sprint, else it becomes a new item here; nothing else is started.
2. **An item closes only with its evidence:** its tests in CI, the nightly full matrix green, and
   the result seen on the preview server (below) by the operator when a person uses it. A commit
   is not a closure; neither is a passing unit test on its own.
3. **A sprint ends at its review:** the operator checks its exit on the preview server. Then the next
   sprint starts. An item not closed moves to the next sprint with its date changed, and the change
   is written in its row (never silently).
4. **Every push reaches the preview server by itself.** From Sprint 0 on, the operator watches the
   product change there, as a solo developer's own staging server does.

## The preview server

devagotchi.com itself (the operator, 2026-12-19: "i am working on the same server that will
eventually become the production"): the VM on the operator's bare-metal server in the datacenter,
on the commercial image that follows `main` (a push to core moves the commercial repository's pin,
which builds its image, which the server pulls within five minutes). It is where every sprint is
accepted, and it becomes production in place. There is no separate preview server. The operator's
Forgejo (on platinum) is theirs to use for the builds it pulls (item 04).

## Sprints

| Sprint | Goal | Items | Exit, checked on the preview server | Dates |
|---|---|---|---|---|
| 0 | **The commercial server as it should stand: its addresses, its panel, and every push on it** | 01, 02, 04, 05, 55 to 57, 65 | on devagotchi.com: the operations panel answers on the public IP and its port with Cloud Admin alone; `app.` is the customer's space; each host answers its own part; `devagotchi server status` on the server; a push there within 30 minutes; the nightly green | 2026-12-19 to 12-23 |
| 1 | **One shape for every screen, then set it up from its screens, then measure it** | 84, 50 to 54, 68, 78, then 06 to 10, 76, 77, 79, 62 to 64 | the structure check in CI with every page on the shape; machines and Cloud Admin customers drill from overview to list to detail; from screens alone, after the claim: the domain set, mail that arrives, a sign-in provider working | 12-24 to 2027-01-03 (was 12-31; 50 to 54 added 2026-12-19) |
| 2 | **The phone as the assistant** | 11 to 15, 58, 73, 81, 82 | on the operator's phone: a push arrives, kinds switched off stay quiet, an approval answered "always in this project" is not asked again, full access per project ends by itself | 2027-01-01 to 01-08 |
| 3 | **Their AI works everywhere: updates, every client, every OS** | 16 to 18, 61, 80 | a new build shows "what changed" in the app, and the operator's AI says it in chat; Claude Code, Codex, Grok Build and ChatGPT each signed in to the preview server | 01-09 to 01-16 |
| 4 | **A server anyone can run** | 03, 19 to 24, 66 | a VM made with the cloud-init file reaches the claim with nothing typed; only 22, 80, 443 open; a restore done from a real backup | 01-17 to 01-24 |
| 5 | **Every screen, every state** | 25 to 30, 69, 72 | the settings and actions ratchets at zero for what a person does; WCAG 2.2 AA in CI; writes queued offline | 01-25 to 02-01 |
| 6 | **Who may do what** | 31 to 35 | permissions checked at every call; roles granted from a screen; privileged actions ask for a fresh passkey | 02-02 to 02-09 |
| 7 | **See it running** | 36 to 40, 70 | traces and errors in the backend; a status page; an alert on the operator's phone from a test outage; flags | 02-10 to 02-17 |
| 8 | **Sell it and grow it** | 41 to 45, 59, 71 | a test-mode purchase; terms linked from sign-up; a person exports and deletes their data; a customer on their own domain | 02-18 to 02-25 |
| 9 | **The work itself, everywhere** | 46 to 49, 60, 67, 74, 75, 83 | AgenticFF's board and approvals in the app and on the phone; a local view in an AI desktop client | 02-26 to 03-05 |

Dates are the schedule as set on 2026-12-19; each change is written in the item's row, and a sprint's change in its own row.

## Items

Status: **Open**, **Active** (in the active sprint), **Closed** (date and evidence), **Waits**
(on the operator). Risk: **High** blocks deploying, claiming, configuring or a person's safety;
**Moderate** a paying customer would hit; **Low** polish.

| # | Weakness | Found in | Risk | What closes it | Sprint | Scheduled | Status |
|---|---|---|---|---|---|---|---|
| 01 | The nightly full matrix has been red since 2026-12-16: `tests/passkey_browser.py` (before this work); this week's two regressions fixed in e1c08de7 | CI | High | each failure fixed at its cause; a by-hand full run and the next nightly green | 0 | 12-23 | Active: all three fixed (e1c08de7, fff154b4); the full run 50520262821 to read |
| 02 | No command of the product's own on the server, and its names split (`/opt/devagotchi-hub`, units `devagotchi-hub-*`): today `docker compose exec -T hub devagotchi hub claim-link --state-dir … --config …` | bar 8 | High | `devagotchi server` verbs in the one binary (`status`, `logs`, `update`, `backup`, `claim-link`, `owner`), installed on the host by `install.sh`; everything under `/opt/devagotchi` and units `devagotchi-update`, `devagotchi-backup` (ai-operated-deployment S14) | 0 | 12-23 | Active |
| 03 | No install without a domain: `install.sh` refuses to run without `--domain` | bar 8 | High | the server answers at `https://<IP>:<port>` with Caddy's own certificate, its fingerprint printed beside the setup link (S8) | 4 | 01-24 | Open: moved from Sprint 0 on 2026-12-19, as the hosted service is the priority and devagotchi.com has its domain |
| 04 | A push waits for the macOS builds before any server gets it | commercial-launch 8.3 | High | the Linux hub image built from each main commit on its own, on the operator's own runners (the GitHub runners on platinum, or the operator's Forgejo there: their choice, task 0.5); a push on the preview server within 30 minutes | 0 | 12-23 | Active: on 2026-12-19 the Release for fff154b4 failed only because a macOS artifact upload lost its connection (ECONNRESET), and no server got that build: the reason for this item |
| 05 | No server where the developer sees each push | bar 5 | High | the preview server is devagotchi.com (the operator, 2026-12-19): the VM on their bare-metal server in the datacenter, which already follows main through the commercial image; claimed; its build in Cloud Admin | 0 | 12-23 | Active: it served `main-a2021eb`, the newest commit with hub code, on 2026-12-19 (its public `/healthz`); its claim page says it is claimed; left: the operator signs in to Cloud Admin, and a push arrives within 30 minutes (item 04) |
| 06 | Nothing after the claim guides the operator to a working service | ai-operated-deployment S12 | High | onboarding: the domain (its records shown, or written by a DNS provider), email delivery, sign-in methods; each skippable and also in Settings | 1 | 12-31 | Open |
| 07 | Providers are connected and checked, but nothing uses them | platform-foundations P5 | High | mail, sign-in and DNS read the provider in use; the old settings for them go | 1 | 12-31 | Open |
| 08 | Most settings have no screen, and nothing stops the count growing | bar 10, commercial-launch 4.5 | High | sign-in providers, email, ClickHouse, Vaultix and signal sinks in Cloud Admin → Settings; a test that counts settings without a screen and fails if it grows | 1 | 12-31 | Open |
| 09 | DNS records are typed by hand | ai-operated-deployment S9 | Moderate | the hub writes the records through the DNS provider in use (Cloudflare first) | 1 | 12-31 | Open |
| 10 | Mail from the service may not arrive | bar 7, commercial-launch 9.3 | Moderate | SPF, DKIM and DMARC shown and checked for the domain; a mail-tester score | 1 | 12-31 | Open |
| 11 | The person cannot choose what reaches them | bar 11, mobile-experience A1 | High | per kind of event and per project: push, in-app or off; quiet hours | 2 | 01-08 | Open |
| 12 | An approval is yes or no each time | bar 11, mobile-experience A2 | High | once, this task, always in this project, never; the rules listed and taken back in one tap | 2 | 01-08 | Open |
| 13 | Nothing stops a broad grant or makes it end | bar 11, mobile-experience A3, commercial-launch 3.3 | High | full access per project, experimental, timed; everywhere only after a fresh passkey, typed confirmation, an end time and an audit line | 2 | 01-08 | Open |
| 14 | No push has reached a real phone | bar 11, mobile-experience P2g, O6 | High | a push on the operator's iPhone (from the Home Screen) and an Android phone, from the preview server | 2 | 01-08 | Open; the way to it built 2026-12-20 (the operator: "i had this months ago and yet now its gone"): Notifications (`/notify`) turns a device on and off and sends a test approval (`notify_push_*`, 3f2a987c), tested on a fake push service; closes with the test arriving on both phones |
| 15 | Offline, a page shows nothing of its data | mobile-experience O2 | Moderate | reads kept per account with their age, cleared at sign-out | 2 | 01-08 | Open |
| 16 | A hub does not know a newer release exists, and the app shows no "what changed" | docs/product.md (240, 241), commercial-launch 9.12 | High | a release check; the update notice and the release notes in the app | 3 | 01-16 | Open |
| 17 | The plugin never tells the person's AI about an update | docs/product.md (270), the operator 2026-12-18 | High | the hub's MCP answers carry the notice, and the plugin's skill has the AI tell the person | 3 | 01-16 | Open |
| 18 | No AI client has a signed-in session recorded against a hub | plugins G7 | High | Claude Code, Codex, Grok Build, ChatGPT and the Claude apps each connect and sign in to the preview server, recorded | 3 | 01-16 | Open |
| 19 | Making the VM is manual | bar 8, S13 | Moderate | `deploy/cloud-init.yaml` as the provider's user data installs and leaves the setup link | 4 | 01-24 | Open |
| 20 | The server is not hardened at install | bar 8, S15 | High | only 22, 80 and 443 open; security updates applied by themselves; a warning when SSH takes passwords | 4 | 01-24 | Open |
| 21 | Backups stay on the server and no restore was ever done | bar 2, bar 8, commercial-launch 9.10 | High | backups copied off the server; a restore drill done and timed | 4 | 01-24 | Open |
| 22 | No uninstall | bar 8, S14 | Low | `devagotchi server uninstall` removes what was installed and keeps the data unless told | 4 | 01-24 | Open |
| 23 | A stack installed before keeps Postgres 18 | bar 2, commercial-launch 2.1 | Moderate | the upgrade of an 18 volume to 19 (backup, dump, start 19, restore) | 4 | 01-24 | Open |
| 24 | The commercial image is x86_64 only | S10 | Moderate | arm64 too | 4 | 01-24 | Open |
| 25 | Most actions have no screen | bar 10, commercial-launch 5.8 | High | each of the 91 has a screen or is removed; a ratchet test | 5 | 02-01 | Open |
| 26 | 64 pages are still drawn by the hub in Rust | bar 1, bar 10, components C3, C5, C7 | Moderate | converted to the app, the Rust pages deleted | 5 | 02-01 | Open |
| 27 | Accessibility is not checked in CI | bar 10, mobile-experience P2f | Moderate | an axe scan of every page in CI at WCAG 2.2 AA | 5 | 02-01 | Open |
| 28 | The app's screens are not checked at 390 px | bar 10 | Low | the phone-width check over the app's pages | 5 | 02-01 | Open |
| 29 | Words on screen are not explained where they are used | bar 10, commercial-launch 8.5 | Low | the glossary on screen | 5 | 02-01 | Open |
| 30 | A write made offline is lost | bar 11, mobile-experience O3 | Moderate | queued with an operation id and the hub's receipts (ADR 0002) | 5 | 02-01 | Open |
| 31 | Permissions exist but most endpoints do not check them; no roles screen | bar 4, platform-foundations R3, R4, commercial-launch 3.2 | High | every call site checks its permission, in Rust and Postgres; roles granted from a screen | 6 | 02-09 | Open |
| 32 | Privileged actions ask nothing more | bar 3, commercial-launch 3.3 | High | a fresh passkey check, audited and listed | 6 | 02-09 | Open |
| 33 | Support has no consent-based way into a customer's space | bar 4, commercial-launch 3.4 | Moderate | consent, a time limit, the audit | 6 | 02-09 | Open |
| 34 | No second factor other than a passkey, no recovery codes | bar 3 (AAL2) | Moderate | an authenticator app; recovery codes on each account's Security page | 6 | 02-09 | Open |
| 35 | Staff are not held to hardware-bound passkeys | bar 3 (AAL3) | Low | staff accounts require them | 6 | 02-09 | Open |
| 36 | No traces or metrics | bar 6, platform-foundations T1 | Moderate | OpenTelemetry from the hub to the backend the operator connects | 7 | 02-17 | Open |
| 37 | Errors are not collected | bar 6, T1, T3 | Moderate | errors grouped with their traces, browser errors too | 7 | 02-17 | Open |
| 38 | No status page, alerts or service level objectives | bar 6, commercial-launch 9.7, 9.8 | Moderate | the page, burn-rate alerts to the operator's phone | 7 | 02-17 | Open |
| 39 | No feature flags; diagnostics switch on for everyone at once | .ai/patterns/measurement.md, platform-foundations F1 to F3 | Moderate | flags in Postgres, audited; diagnostics per account with an end time | 7 | 02-17 | Open |
| 40 | No staging copy of the commercial service | bar 5, commercial-launch 9.11 | Moderate | each build reaches staging before devagotchi.com | 7 | 02-17 | Open |
| 41 | Nobody can pay | bar 7, commercial-launch 4.3, 4.6, 9.4 | High | checkout, subscriptions, credits, in the provider's test mode first | 8 | 02-25 | Open |
| 42 | Terms and privacy are not linked from sign-up | bar 7, commercial-launch 9.1 | High | published and linked | 8 | 02-25 | Open |
| 43 | A person cannot export or delete their data | bar 7, commercial-launch 9.2 | High | both from the app, the deletion tested | 8 | 02-25 | Open |
| 44 | A customer cannot use their own domain | bar 9, commercial-launch 1.1 | Moderate | per-customer domains with their certificates | 8 | 02-25 | Open |
| 45 | A reseller cannot bring their own plans and legal pages; no edition key | bar 9 | Low | both | 8 | 02-25 | Open |
| 46 | AgenticFF is only server-drawn pages, and not on the phone | commercial-launch 5.4, agenticff-factory-flow | High | its board, tickets, approvals and the factory flow in the app and the phone app | 9 | 03-05 | Open |
| 47 | Nothing of Devagotchi shows on the person's own machine or inside AI desktop clients | plugins G3, G12 | Moderate | views the plugin shows (MCP Apps) from local state and the hub | 9 | 03-05 | Open |
| 48 | An organisation cannot bring its own sign-in or directory | bar 3 | Low | SSO (OIDC, then SAML), then SCIM | 9 | 03-05 | Open |
| 49 | Most queries are raw SQL outside migrations | bar 1, commercial-launch 2.2 | Low | converted to SeaQuery module by module | 9 | 03-05 | Open |
| 50 | The UI has no written taxonomy or page shape, and nothing checks one: each page came out different | the operator 2026-12-19; bar 10; ui.md U3 unchecked | High | ui.md U21 (written 2026-12-19); `ui/scripts/structure.test.ts` in CI: every engine domain has its route folder and `meta.ts`, every domain its overview, every page folder its eight files, and the count off the shape only falls | 1 | 2027-01-03 | Open |
| 51 | No page drills down: no detail page exists, no overview number opens its rows | bar 10 | High | list and detail pages (`[id]`) for machines first, then Cloud Admin customers; every overview number a link to its rows | 1 | 2027-01-03 | Open |
| 52 | The customer app is ten one-off pages at one level; machines has only "add"; AgenticFF and a person's settings are absent from the app | bar 10 | High | the pages moved into their domains on the U21 shape (machines: overview, list, detail, add; identity: apps, keys, security, profile; input: asks; ops: calls, tokens), each with its eight files | 1 | 2027-01-03 | Open |
| 53 | Settings are in three places (Cloud Admin, the server-drawn `/admin`, the server-drawn account pages) and not grouped by the taxonomy | bar 10 | High | one Settings area, sections by domain, for a person and for the operator; each domain's settings page also in its domain (with item 08) | 1 | 2027-01-03 | Open |
| 54 | Every list has one fixed view | bar 10 | Moderate | cards, table and timeline of the same rows, the view and filter in the address | 1 | 2027-01-03 | Open |
| 55 | No operations panel of its own: Cloud Admin is served on `app.devagotchi.com`, the customers' address | the operator 2026-12-17, 2026-12-19; docs/platform.md "The addresses" | High | `ops.devagotchi.com` serves Cloud Admin alone and the customers' hosts never do (55a); its own sign-in with a host-only `__Host-` session cookie, staff on passkeys (55b); the edge may admit only the operator's networks. Corrected 2026-12-19 from "the public IP and a port of its own": no passkeys on an IP, no lasting certificate, a port hides nothing (docs/platform.md) | 0 | 12-23 | Active: 55a built 2026-12-19 (hosts.ops; install.sh --hosts adds ops.; tests in web/tests/hosts/ops.rs); 55b next |
| 56 | Every host answers `/` with the marketing page | docs/platform.md "The addresses" | High | `devagotchi.com` the site; `app.` the customer's Home, or sign-in; `auth.` sign-in; `mcp.` and `api.` a page saying what the address is for, with a link to the site | 0 | 12-23 | Active |
| 57 | The live service's addresses were changed by a preview install line on 2026-12-19: every host answers every path and the hub names itself preview.devagotchi.com | the operator 2026-12-19; seen from outside | High | the live server put back with its own flags by the operator (no data lost); a separate preview server is not wanted: devagotchi.com is where work happens and it becomes production (docs/product.md, intent 2) | 0 | 12-23 | Waits: the operator's `.env` lines |
| 58 | The person's running AI is told nothing while it works: an approval answered, a note left or a machine finishing reaches the phone but not the AI session (the operator 2026-12-19: "channels for the AI") | the operator 2026-12-19; sessions-and-events E4; plugins G4 | High | the hub sends an MCP notification on the account's open sessions for the kinds the person allows, and the plugin brings it into the session where the client takes pushed messages (Claude Code's channels); `events_since` catches up a session that was away | 2 | 01-08 | Open |
| 59 | A solo founder has no way to reach an expert, or to hand their instance to a managed service, from their own app | the operator 2026-12-19; .ai/docs/editions.md | Moderate | "Talk to an expert" in the self-hosted app: what they need, sent with their consent to devagotchi.com's support (a ticket on the operator's board, commercial-launch 9.6); the managed and expert offers on devagotchi.com | 8 | 02-25 | Open |
| 60 | A managed instance is set up by hand | cloud-edition (managed hosting); ADR 0003 | Moderate | the operations panel makes, updates, backs up and restores an instance on infrastructure the customer names, each step audited | 9 | 03-05 | Open |
| 61 | The Desktop Commander promise is proven on Windows only (2026-12-12) | commercial-launch 6.1, 6.2; docs/parity/desktop-commander.md | High | every tool's counterpart called through mcp.devagotchi.com on Linux and macOS machines; a non-technical walkthrough recorded, each rough edge an item | 3 | 01-16 | Open |
| 62 | Self-managed installs report to devagotchi.com, but no screen shows what they report | docs/product.md intent 5 | High | Cloud Admin → Installs: how many installs, on which build, OS and processor, active in the last day, week and month, from `telemetry_received`; nothing personal ever shown | 1 | 2027-01-03 | Open |
| 63 | Nothing measures a tenant against the point where it should leave the shared database | docs/product.md intent 4; ADR 0003 | High | each tenant's machines, calls, storage and database load measured daily; thresholds named per placement in the service's settings; Cloud Admin → Customers shows who is near one, and the tier that pays for the move | 1 | 2027-01-03 | Open |
| 64 | The measurement screens check "is staff", not a permission | docs/product.md intent 6 | High | Insights, Installs, Customers and Revenue and their endpoints check their permissions (`insights:read`, `customers:read`, `billing:read`), in Rust and Postgres; a screen a role may not see is not in its navigation | 1 | 2027-01-03 | Active: in Rust and the menu, 2026-12-20 (every Cloud Admin endpoint checks its permission, `tenancy/console/tests/permissions.rs`); open: the same check in Postgres row-level security, and Installs (no endpoint yet) |
| 65 | The landing page promises what the product does not do, and the app does not look like it | docs/product.md intent 8 | High | every claim on devagotchi.com checked against the product, each one not true marked "coming" or removed; the app's screens take the landing page's look | 0 | 12-23 | Open |
| 66 | ClickHouse is always installed on a self-managed server | docs/product.md intent 1 | Moderate | `install.sh --analytics off` installs no ClickHouse; the hub runs without it | 4 | 01-24 | Open |
| 67 | A customer cannot be moved from the shared database to a dedicated cell or VM | docs/product.md intent 4; ADR 0003 C2c | Moderate | the operations panel exports a tenant and imports it into its new placement; its address does not change | 9 | 03-05 | Open |
| 68 | The app has none of the quality-of-life basics: no command menu, shortcuts, undo, skeletons, remembered views or kept drafts | the operator 2026-12-19; bar 10; ui.md U22 | High | built once in the shell and ColdLight so every page has them: the command menu (Ctrl+K), shortcuts listed with `?`, undo notices, skeletons, remembered views and preferences, kept drafts | 1 | 2027-01-03 | Open |
| 69 | No page is held to a speed budget or checked for keyboard reach | bar 10; ui.md U22 Q1, Q10 | High | Playwright in CI on every page: LCP, INP and CLS within budget, every action reachable by keyboard, every empty state with its action; optimistic changes and bulk actions where lists allow | 5 | 02-01 | Open |
| 70 | Nobody's real experience of speed is measured | ui.md U22 Q1; platform-foundations T3 | Moderate | web vitals from real people, first-party, by page, with their 75th percentile on the measurement screens and an alert past a budget | 7 | 02-17 | Open |
| 71 | Nothing of the site or its SEO is edited from a screen, and the growth funnel is not shown | docs/product.md intent 12 | High | Cloud Admin → Growth: each page's search title, description and share image, the sitemap and the landing words edited from the panel (the site directory written for the operator); the funnel visit → sign-up → first machine → first AI app | 8 | 02-25 | Open |
| 72 | The plugin keeps nothing on the person's machine to sync with their hosted space | docs/product.md intent 13; ADR 0002 | High | a local SQLite copy kept by change cursors, writes queued with operation ids and acknowledged by the hub (with 30) | 5 | 02-01 | Open |
| 73 | Nobody is reminded to install the phone app | docs/product.md intent 14 | Moderate | the app's Home and the person's AI (through the plugin) suggest it while machines run and no phone is installed | 2 | 01-08 | Open; the app's half built 2026-12-20: Home's steps ("Get told on your phone") and Asks lead to Notifications while no device is told; the AI's half (the plugin) not started |
| 74 | A joined machine cannot be turned into devspaces | docs/product.md intent 15 | Moderate | from a joined machine the hub makes a VM or container (Incus first, `deploy/devspace`), installs and joins it as a machine of its own | 9 | 03-05 | Open |
| 75 | The person's AIs on different machines cannot hold a conversation | docs/product.md intent 16 | Moderate | addressed messages between AI sessions through the account, live (with 58), A2A considered for other agents | 9 | 03-05 | Open |
| 76 | Staff are a role link and its removal: no roles, no permissions, no per-person control | the operator 2026-12-19 ("grainular control for staff"); operator-console "After the claim" | High | Staff and Roles in the console: roles as sets of permissions made, edited and deleted; each person's roles; elevation for a time; every staff screen shows only what their permissions allow (with 31, 64) | 1 | 2027-01-03 | Open |
| 77 | The console cannot manage a sign-up or a customer end to end, and has no audit view | operator-console "After the claim" | High | Sign-ups (admit, decline, invite, the rule, where each came from); a customer's detail (plan history, usage, machines, AI apps, notes, audit) with suspend, resume, export and delete; Audit (filter, export); each with its endpoint (C1, C3) | 1 | 2027-01-03 | Open |
| 78 | Nothing stops an option being offered before it can be fully managed, and the console opens on no setup guide | operator-console C1, C4 | High | the inventory test (C1): an offered resource without its six operations fails; the setup guide on Overview, its steps checked by the hub | 1 | 2027-01-03 | Open |
| 79 | Nothing proves that, once claimed, the service is open and its operator has a customer's space of their own, apart from the panel | the operator 2026-12-19 ("at the end of claiming I should have the service available and I should be able to have my own instance as a customer") | High | after the claim: the operator lands on the console's setup guide on `ops.`; the service answers on its addresses with sign-ups as its rule says; the operator's own space on `app.` works as any customer's (a plan, its limits, machines, AI apps, Home), and nothing of the console shows there; a test claims a hosted hub and walks both | 1 | 2027-01-03 | Open |
| 80 | What Desktop Commander's users asked for is written down but not tracked as met | docs/desktop-commander-user-evidence.md (its 11 themes, "proposals, not statements of implemented behavior") | High | each theme's requirement with the test that proves it, run through mcp.devagotchi.com on Windows, Linux and macOS machines (with 61), and its state on docs/parity | 3 | 01-16 | Open |
| 81 | One phone app for everyone, drawn by the server: no tailored experience for staff and for customers | the operator 2026-12-19; mobile-experience T1 | High | the customer's and the staff's phone apps, each its own install and address, on one API | 2 | 01-08 | Open |
| 82 | The gestures exist only on the server-drawn pages, and not as the operator set them | mobile-experience T2 | High | tap to full screen, swipe to close back to the last view, the overlay of views with its Enter button, pull up and pull down, each with its tap, proven on a real iPhone and Android phone | 2 | 01-08 | Open |
| 83 | An AI that keeps failing keeps trying alone | agenticff-factory-flow F18 | High | after three failures the step goes, with its notes, to a different AI; after three more, to the person on their phone; the notes are the project's | 9 | 03-05 | Open |
| 84 | The Go AgentHub's last eleven commits (2026-11-25 to 12-01, the local clone `D:\localdev\agent-hub`, on no remote) were never absorbed: the browser claim with no command line, the Overview checklist and five-tab Settings, the grouped sidebar with drill-downs, live UI settings and visual builders for people who do not code, the AI gateway control plane (virtual keys, budgets), the visual and content Studio. Deferred on 2026-12-04 and not taken up since | the operator 2026-12-19 ("agenthub and agenticFF where the same thing"); commercial-launch 10.4 | High | each feature read from that clone and carried into core's hub and app on today's patterns (U21, U22, operator-console C1 to C6), its screens first: the Overview checklist (C4), Settings by domain, the grouped sidebar and drill-downs, in Sprint 1; the gateway and Studio as AgenticFF's, in Sprint 9 | 1 | 2027-01-03 | Open |
| 85 | `machines::access::maintenance_tests::access_maintenance_recovers_start_receipt_renews_once_and_records_actual_completion` races: in a full hub run (2026-12-20, c476902c+) it received another request where it expected the renewal (`maintenance_tests.rs:53`); alone it passes | found on the way, 2026-12-20 | Medium | the test waits for the renewal by what it is, not by arrival order, or the maintenance sends its requests in one fixed order; three full runs pass | 1 | 2027-01-03 | Open |

## Sprint 0, in detail

The goal: the operator watches each push arrive on their own server.

| Task | Item | Done when |
|---|---|---|
| 0.1 The nightly green: `tests/passkey_browser.py` found at its cause and fixed; the by-hand full run on e1c08de7 read | 01 | a full matrix run and the next nightly green |
| 0.2 `devagotchi server status`, `logs`, `update`, `backup`, `claim-link`, `owner` in the one binary; `install.sh` puts the binary on the host from the release that matches the image | 02 | on a test server, `devagotchi server claim-link` prints the setup link; `tests/deploy_scripts.sh` covers each verb |
| 0.3 Everything under `/opt/devagotchi`; units `devagotchi-update` and `devagotchi-backup`; a stack at `/opt/devagotchi-hub` moved by the next update | 02 | the deploy test installs, updates from the old layout, and finds one layout |
| 0.4 `install.sh` without `--domain`: the public IP (or `--ip`), a port drawn once and kept, Caddy's own certificate for the IP, its SHA-256 fingerprint and the setup link printed | 03 | the deploy test installs with no domain and claims over the IP with the printed fingerprint |
| 0.5 The Linux hub image built from each main commit without waiting for the other platforms | 04 | a push's image exists within 30 minutes |
| 0.6 The preview server: the operator makes the VM and names it; one line installs it on `main`; the operator claims it | 05 | Cloud Admin on the preview server shows the build of the latest push |

Sprint 0's review: the operator, on the preview server, sees a push arrive.
