---
status: active
category: product
type: work-order
updated: 2026-12-22
---

# Devagotchi as a commercial product: the whole list

The operator's, restated 2026-12-16 ("the product is devagotchi.com, auth.devagotchi.com,
mcp.devagotchi.com", first said about two weeks earlier and recorded nowhere until now). One list;
the other plans (launch-ui.md, components.md, cloud-edition.md, telemetry-and-feedback.md,
dev-build-and-diagnostics.md) are reconciled into it, not repeated. An item is done only when its
"done when" is verified; nothing is committed before that, and nothing a person sees is pushed
before the operator has looked at it in the local loop (deploy/scripts/dev.sh).

Evidence for the counts: three read-only inventories of the repository, 2026-12-16 (118 settings,
7 with a Svelte screen, 84 with no UI; 20 Svelte routes, 64 server-rendered pages; 108 mutating
API endpoints, 91 with no UI caller).

## The operator's order, 2026-12-17

The operator: "the first step is the deployment for the commercial build should properly have UI
where it first loads with an IP address and unique port for the operations panel … guide the user
to claiming the operations panel, they create the first default password for the built in account,
they then create their account, the roles … establish the foundation for subscriptions/one off
purchases (one time credits) … grainular roles by major taxonomy … diagnostic/dev UI … Agentic
Factory Flow properly working and loading". Built in this order; each step's items are below.

1. **First run on the server's own address** (1.7, then 1.5's claim in the app): the operations
   panel at `https://<IP>:<port>`, the claim, then the founder's own account (2026-12-19: no
   built-in account, as ai-operated-deployment "First run" sets out).
2. **Roles by taxonomy** (3.5, then 3.2's screen).
3. **What a customer buys** (4.6 in core; 4.3 and 9.4 in the cloud repository, billing.md).
4. **The diagnostics a person can use deeply** (8.5).
5. **AgenticFF in the app** (5.4, with agenticff-factory-flow.md's floor; its F4, built on a
   branch of devagotchi/agenthub and not pushed, absorbed first).

What exists, from two read-only inventories the same day: the installer needs `--domain` and has
no address-only mode; the hub has one listener and refuses `http://` for its own accounts unless
local; `hosts` refuses an IP; no built-in account exists (the claim page says "there is no
built-in password to keep", a choice this order reverses); roles are owner, operator and staff,
organisation roles and AgenticFF policies, with no permission model; core has plans and limits
but no billing, credits or purchases; the ops screens show raw hop names with no explanation;
AgenticFF's board is only the hub's server-drawn pages.

## 1. Domains and identity

| # | Item | Done when |
|---|---|---|
| 1.1 | **One service on its own hosts, as a commercial SaaS is.** devagotchi.com: the public site (landing, pricing, docs, blog, legal), built for search. app.devagotchi.com: the signed-in product, the customer's dashboard and, by role, Cloud Admin. auth.devagotchi.com: sign-in for everyone and the OAuth issuer for AI apps. mcp.devagotchi.com: the MCP endpoint AIs connect to. api.devagotchi.com: the public API for integrations. status.devagotchi.com is 9.7's, served apart from this server so it answers when this server does not. **Built 2026-12-16:** the hub's `hosts` (`config/hosts/mod.rs`), each path's home and the 308s (`web/hosts/mod.rs`), the edge's names (`deploy/compose`, `install.sh --hosts devagotchi.com`), the development loop on `devagotchi.localhost`. | Each host's paths answer and the others redirect (308), tested (`web/tests/hosts.rs`, done); then live on the commercial server: DNS for auth., mcp., api. (the operator's), `install.sh --hosts devagotchi.com` there. |
| 1.2 | **OAuth on the new hosts.** Issuer https://auth.devagotchi.com; mcp.devagotchi.com's protected-resource metadata names it; tokens are for https://mcp.devagotchi.com/mcp. AI apps connected before reconnect once (their token was for the app's `/mcp`); `devagotchi login` reads the hub's card and finds sign-in and MCP wherever they are. **Built 2026-12-16**, with an AI app's whole connect through auth to mcp tested end to end. | Claude, ChatGPT and Codex connect to mcp.devagotchi.com end to end, live. |
| 1.3 | **One sign-in across the hosts.** Passkeys with relying party devagotchi.com, accepted from pages on the app and on auth; the session cookie `__Secure-dg_session` for .devagotchi.com. **Built 2026-12-16**, tested (the cookie's domain, a passkey from auth's origin). | Sign in on auth.devagotchi.com, arrive signed in on app.devagotchi.com: in the local loop, then live. |
| 1.0 | **The addresses, as the operator set them on 2026-12-19:** the operations panel on the server's IP and a port of its own, Cloud Admin there alone; each customer in their hosted space on `app.`, later on their own name; `docs/platform.md` "The addresses" is the map. This replaces Cloud Admin "by role" on `app.` (1.1, 1.4). | POA&M 55, 56. |
| 1.4 | **Each person lands in their own place.** A visitor: the landing page. A customer: their Home. Staff: Cloud Admin, read-only. The operator: Cloud Admin. **Built 2026-12-16:** a sign-in with nowhere named returns to `/`, which sends each person on by role (`ui_build::landing_for`); the landing page's Sign in names nowhere; on the product's hosts a visitor on the app is sent to the site, and a person signed in on the site to the app. Staff are refused any change on Cloud Admin (`tenancy::web::roles::acting`). | A test signs in as each and checks where they land (`web/tests/landing.rs`, `web/tests/hosts.rs`, done); then live. |
| 1.5 | **The operator set up through the UI.** The founder's first sign-in on a fresh install becomes the operator through a setup wizard (passkey or password, profile), or the installer names the founder by email. No claim code read from a server log. **Built 2026-12-16:** the installer asks the hub for the claim link (`devagotchi hub claim-link`, `identity::cli::claim_link`; a new one each run, nothing once claimed, on the audit chain without the code) instead of reading its log; the claim and owner links are on sign-in's host; finishing the profile (`/welcome`) goes to `/`, so the founder lands on Cloud Admin. Naming the founder by email was there already (`--operators email:ADDRESS`, a verified address). Still the hub's own server-drawn page: the claim itself (`identity/web/claim.rs`), to move into the app's UI with the operator looking at it in the local loop. | Done on a fresh install in the local loop, then on the commercial server. |
| 1.6 | **GitHub sign-in** beside Google, email and passkeys. | A GitHub account signs in on auth.devagotchi.com. |
| 1.7 | **First run on the server's own address** (the operator's order, step 1). `install.sh` with no domain brings the stack up with the operations panel at `https://<public IP>:<port>`, a port drawn once and kept: an IP certificate from Let's Encrypt (generally available 2026-01-15; six-day, renewed by Caddy), or, when port 80 or 443 cannot be reached, Caddy's own certificate with its SHA-256 fingerprint printed beside the link. The page guides the claim (rewritten 2026-12-19 from how current self-hosted products do it, ai-operated-deployment "First run"): the setup code, then the founder's own account, which becomes the owner (no built-in account: the operator, "the built in password is pointless"); then the domain, from the panel (1.1). No passkeys on an IP (a browser refuses an IP as a relying party): passwords until the domain. Today: `--domain` required (install.sh:246), one listener (serve/mod.rs:299), `http://` refused for the hub's own accounts (config/auth.rs:354), `hosts` refuses an IP (config/hosts/mod.rs:52). | On a fresh server: the installer prints the address and fingerprint, the founder claims it in a browser, signs in with each account, and the built-in one is refused on the public hosts. |

## 2. Postgres

| # | Item | Done when |
|---|---|---|
| 2.1 | **One version, 19** (deploy/postgres.version). Done for the tests, CI and the dev loop. Left: the self-hosted compose stack, with an upgrade path for an installed 18 (backup, dump, start 19, restore); AgenticFF's own CI; devagotchi-cloud's check; a CI check that every pin agrees. | The deploy test upgrades a real 18 install; the pin check passes. |
| 2.2 | **Queries through SeaQuery** (sea-query 1.0.2, sea-query-sqlx 0.9.1, on sqlx 0.9). The 959 raw queries converted module by module, the commercial dashboard's modules first (tenancy, analytics, identity). Migrations and row-level security policies stay SQL. A repository rule then refuses new raw queries outside migrations. | Each converted module's tests pass on Postgres 19; the rule is in place. |
| 2.3 | **Postgres in Cloud Admin:** version, size, connections, health; backups run, listed, downloaded and restored from the UI. The operator named the whole of it DataMaestro (2026-12-11, recovered 2026-12-22): "datamaestro will represent all of the postgres (think supabase but friendlier) UI that never brings the keys back to the frontend but properly saves to vault on postgres, and has pgvector". So beyond health and backups: the data browsed and edited from a friendly screen, every key written into the one vault (ADR 0022, point 7) and never read back to the browser, and pgvector available. Only health and backups have a "done when" today; the rest waits for the operator's order. Built 2026-12-24 on branch `database` (POA&M 211's first screen, 319): pgvector in every hub's database (the pgvector image, pinned by digest, the `vector` extension added at each start, its absence said on `/healthz`), and Cloud Admin › Settings › Database (`database_get`, `database_vault_get`, `service:read`): the version, size, connections and their limit, health, extensions and migration histories, and every secret the service keeps sealed by its name, domain, table, time and hint, never its value. Next, in this order: backups run, listed, downloaded and restored from the screen (`service:manage`); the six sealed tables into the one vault (POA&M 138); the data browsed and edited. | Done on the commercial server from the UI. |

## 3. Roles and privileged access

| # | Item | Done when |
|---|---|---|
| 3.1 | **Measurement tables under row-level security** (visits, counts, telemetry), readable by staff and the operator alone. | Tests: a non-staff account is refused at the endpoint and in the database. |
| 3.2 | **A roles screen:** operator, staff, customer, organisation roles and agents, granted and revoked from the UI. | Each role has a test; the screen is looked at. |
| 3.3 | **Privileged access (PAM):** root steps, unsandboxed grants and operator actions need a fresh passkey check, are audited, and are listed on a screen. | Tests for the step-up and the audit row. |
| 3.4 | **Support access:** staff see a customer's account only with the customer's consent, for a limited time, audited. | Tests for consent, expiry and audit. |
| 3.5 | **Permissions by taxonomy** (step 2). A permission is a domain and an action (`customers:read`, `billing:manage`, `machines:operate`, `staff:manage`, `settings:manage`, `support:access`, `audit:read`); a role is a named set of them. Built-in staff roles (Owner, Admin, Billing, Support, Operations, Read-only) and customer roles (Owner, Admin, Member, Billing, Viewer, beside the organisation roles that exist), custom roles from the screen (3.2). Checked in one place on the hub and in row-level security; every grant and revoke on the audit chain. References: Stripe's dashboard roles, GitHub's organisation and custom repository roles, AWS IAM's action names. | Each built-in role has a test for what it may and may not do; a custom role made and used from the UI. |

## 4. The commercial dashboard (Cloud Admin)

| # | Item | Done when |
|---|---|---|
| 4.1 | **The growth measurements:** sign-up to admission to first machine to first command; weekly active people; retention; usage per plan; errors; cost to serve (built). Recorded once, charted. | The charts show real data on the commercial server. |
| 4.2 | **Customers:** list, admission, early-access terms, plans, notes. The work stranded on devagotchi-cloud's `commercial/action-history` (8 commits, 63 files), reviewed against the approved look, then merged. | Looked at in the local loop; its tests pass. |
| 4.3 | **Billing:** checkout, subscriptions, invoices (Stripe and PayPal connect today). | A test-mode purchase completes. |
| 4.4 | **Service health:** the hub, Postgres, machines online, the running build, the last release. | Shown on the commercial server. |
| 4.5 | **Every hub setting in Cloud Admin:** the 27 that only an old server page edits move into the app; the 37 with no UI get a screen (sign-in providers, mail, tenancy, telemetry, the site and its branding, limits). **2026-12-18:** the 12 live settings (new accounts and their limits, passwords, machine updates, workflow links, visits, feedback) are on Cloud Admin → Settings → Service (`settings_list`, `settings_save`), saved by the same path as `/admin`. Next: sign-in providers, email, ClickHouse, Vaultix and signal sinks, then the keys set at deploy that a screen can own (the domain and hosts). | The settings inventory shows none without a screen. |
| 4.6 | **What a customer buys** (step 3). Products of two kinds: a plan (recurring, what exists as `tenancy_plans` and its limits) and a one-time purchase (a pack of credits). A credits ledger in core: each grant (a purchase, a plan's monthly allowance, a gift from staff) and each spend (metered use, from `analytics_usage`) one row, with expiry and a balance the customer and staff both see; entitlements read the plan and the balance. Payments stay in the cloud repository (billing.md): a paid checkout grants through a core hook, as `set_plan` moves plans. | A test-mode one-time purchase grants credits, metered use spends them, and both sides see the same balance. |

## 5. The customer product

| # | Item | Done when |
|---|---|---|
| 5.1 | **The shell, the assistant dock (glass) and Home**, as the approved boards (apps/web/design). | Matches the boards in both themes; looked at in the local loop. |
| 5.2 | **Machines:** list, detail, update, revoke, and every machine setting (54, 47 with no UI): broker limits, files and shells, access settings, sandbox policies, updates. | The machine settings inventory shows none without a screen. |
| 5.3 | **Approvals on the phone and in the browser:** push reaching a real phone, the app installed on a real phone, the approval email. | An approval made on a real phone. |
| 5.4 | **The board in plain words:** projects, tickets, approvals, workflows, from the 64 server-rendered pages into the app. | Each page's actions work from the app; the Rust page is deleted. |
| 5.5 | **Connecting an AI app:** a wizard for Claude, ChatGPT, Codex, Cursor and Grok. | Each connects through the wizard. |
| 5.6 | **Security:** sessions (where each came from), end one or all others, change the password (the endpoints are built; there is no screen). | Done from the screen. |
| 5.7 | **Keys, agents, connections and secrets:** API keys, agents, the 27 connections (OAuth where the provider offers it), Vaultix for secrets. | Each is managed from its screen. |
| 5.8 | **No action without a screen:** each of the 91 API actions no screen calls gets one, or is removed. | The endpoint inventory shows none. |

## 6. The Desktop Commander promise, proven

| # | Item | Done when |
|---|---|---|
| 6.1 | **Parity on Linux and macOS machines** (proven on Windows, 2026-12-12, docs/parity/desktop-commander.md). | Every tool's counterpart called through mcp.devagotchi.com on each OS. |
| 6.2 | **A non-technical walkthrough:** commands, files and PDF asked in plain words, recorded with every rough edge. | Recorded; each rough edge becomes an item here. |
| 6.3 | **The benchmark and baseline harness, last** (the operator, 2026-12-06, recovered 2026-12-22). His order: the parity gaps first (C6, C7, C8, C10), then his own runs (C11, C12), then the in-chat views (A10), "and then do the harness that makes no sense to do first that is just wasting my time and money and that better be quality visuals that will alllow me to create quality social content when announcing the initial alpha". So it runs after 6.1 and 6.2, and what it produces is charts and images fit to post. | Its visuals, made from a real run through mcp.devagotchi.com, accepted by the operator for the alpha's announcement. |

## 7. devagotchi.com, the public site

| # | Item | Done when |
|---|---|---|
| 7.1 | **The landing page, pricing, docs and comparison**, as the approved Landing board. The operator, 2026-11-16 (recovered 2026-12-22): "the video was suppose to be converted into a smooth interactive series of events the user can trigger onclick or after 3-4 seconds it will change to the next". Pricing shows the tiers of [cloud-edition](../../commercial/plans/cloud-edition.md) decision 6. | Looked at; live on devagotchi.com. |
| 7.2 | **SEO:** meta and Open Graph tags, structured data, sitemap, robots and llms.txt (these exist), a page-load budget, Search Console. | An audit passes on devagotchi.com. |
| 7.3 | **The blog, guides, help, videos and changelog** (1.1's blog; 9.6's help centre; 9.12's release notes on the site), written and published from Cloud Admin, white-label (POA&M 99). **2026-12-22, branch `site-blog`, not pushed:** the hub's `content` domain (six kinds as one typed model, seeded from the site's files, the hub's copies in Postgres, drafts, scheduling, the audit chain), its public pages with feed, sitemap and structured data, Cloud Admin › Content, and a how-to's video rendered from its steps (`apps/turnkey-video/render-how-to.sh`). | Looked at on the preview server: a post written, scheduled and published from Cloud Admin, its page, feed and sitemap read, a how-to's video rendered and attached. |

7.3's model and pages follow, as read on 2026-12-22: Ghost's content API (posts, pages, tags,
authors as resources: https://docs.ghost.org/content-api/), Docusaurus's sidebars (related documents
grouped into ordered categories: https://docusaurus.io/docs/sidebar), Hugo's front matter (TOML
between `+++` lines: https://gohugo.io/content-management/front-matter/), schema.org's
`BlogPosting`, `HowTo` and `VideoObject` (https://schema.org/BlogPosting, https://schema.org/HowTo,
https://schema.org/VideoObject) with Google's required video fields (name, thumbnail, upload date:
https://developers.google.com/search/docs/appearance/structured-data/video), YouTube's
privacy-enhanced embed (www.youtube-nocookie.com: https://support.google.com/youtube/answer/171780),
Atom (RFC 4287: https://www.rfc-editor.org/rfc/rfc4287), sitemaps.org's `lastmod`
(https://www.sitemaps.org/protocol.html), and Remotion's `--props` file and `calculateMetadata`
(https://www.remotion.dev/docs/cli/render, https://www.remotion.dev/docs/calculate-metadata). The
field groups as data are Advanced Custom Fields' idea; its field-groups page answered 404 that day,
so nothing is quoted from it.

## 8. Deploy and development

| # | Item | Done when |
|---|---|---|
| 8.1 | **The local loop** (deploy/scripts/dev.sh): Postgres 19, the hub, the app with live reload. | Done 2026-12-16. |
| 8.2 | **Release tells the cloud by itself** (image.yml, done in code). Needs the operator's GitHub App (CLOUD_APP_ID, CLOUD_APP_KEY). | A merge reaches the commercial server with no one starting anything. |
| 8.3 | **The Linux hub image without waiting for the macOS builds.** | A merge reaches the commercial server in under 30 minutes. |
| 8.4 | **The commercial server's setup in a repository:** hosts, edge, environment, operator, backups. It is undocumented today. | A new server is brought up from it. |
| 8.5 | **The diagnostics a person can use deeply** (step 4; dev-build-and-diagnostics.md's D4 and D5 gaps). Every term on the ops screens explained where it is shown, from one glossary (`.ai/lexicon.yaml` feeding the product's `knowledge.json`, so the words cannot drift): "Took" and "Hops" become Duration and a waterfall of where the time went (span, trace, waterfall: the tracing vocabulary). Advanced logging switched from the UI with an end time, per account: today dev stats opens a process-wide debug window, so one account's switch logs everyone's calls at debug (platform/diagnostics/src/trace/mod.rs:135). Calls and their hops kept past a restart (today the newest 1,000, in memory) to feed the charts; AgenticFF's logs in the bundle. | The operator reads a slow call's waterfall and each term's tooltip, turns on advanced logging for one account, and sees only that account's calls at debug. |

## 9. What any commercial SaaS needs beyond the product

| # | Item | Done when |
|---|---|---|
| 9.1 | **Legal:** terms, privacy policy, data processing agreement, subprocessors list, cookie consent that declines the non-essential by default. | Published on devagotchi.com and linked from sign-up. |
| 9.2 | **A person's own data:** export everything, and delete the account and its data (GDPR). | Done from the app, with the deletion tested. |
| 9.3 | **Email that arrives:** SPF, DKIM and DMARC for devagotchi.com; transactional mail (sign-in, approvals, receipts) from one sender; support@ and hello@ that reach the operator. | Mail-tester score passes; each kind of mail received. |
| 9.4 | **Billing for real:** trials, upgrades and downgrades, coupons, refunds, failed-payment retries and notices, tax (Stripe Tax), invoices a customer downloads. | Each tried in the payment provider's test mode. |
| 9.5 | **Teams:** organisations, invites, roles within a team, a seat per member; enterprise SSO later. | A team of three works on shared machines. |
| 9.6 | **Support:** a help centre on devagotchi.com, a contact form that opens a ticket on the operator's own board, the assistant dock answering from the docs. **2026-12-24, branch `site-pages`, not pushed (POA&M 317):** the contact form is the site's Talk to an expert page (`/expert`); a request is kept by the feedback domain (`feedback/requests`), emailed to the owner when mail is set, and read and answered in Cloud Admin › Requests, not yet a ticket on the board. | A ticket raised and answered. |
| 9.7 | **Status and incidents:** status.devagotchi.com with each service's health and past incidents; the operator alerted on the phone when something fails. | A test outage shows on the status page and alerts the phone. |
| 9.8 | **Watching the service:** uptime checks on every host, errors collected and grouped, logs searchable, the cost of each customer. | The operator sees each from Cloud Admin. |
| 9.9 | **Abuse and security:** rate limits per account and per address, sign-up abuse checks, an edge in front (DDoS and TLS), security.txt and a way to report vulnerabilities, secrets rotated on a schedule. | Each tested; security.txt published. |
| 9.10 | **Backups proven:** daily backups kept off the server, a restore drill done and timed. | A restore done from a real backup. |
| 9.11 | **A place to try first:** a staging copy of the commercial service that gets each build before customers do. | Each build reaches staging, then production. |
| 9.12 | **What changed:** release notes in the app and on devagotchi.com, and the update notice. | Shown for each release. |
| 9.13 | **Limits a customer can see:** each plan's limits shown, usage against them, a clear message and an upgrade when one is reached. | Tried on each plan. |

## 10. Open work to finish or close

| # | Item | Done when |
|---|---|---|
| 10.1 | devagotchi-cloud `commercial/action-history`: item 4.2. | Merged or replaced. |
| 10.2 | #419 (CI on the operator's own runners): folded into main or closed. | No open PR left. |
| 10.3 | Dependabot, monthly, one PR per ecosystem. | Each merged when its check passes. |
| 10.4 | AgenticFF is AgentHub, renamed on 2026-11-29 (the operator, 2026-12-19: "agenthub and agenticFF where the same thing"): what exists only in the Go agent-hub (the AI gateway, Studio) is AgenticFF's to absorb, not a second product. | Absorbed into AgenticFF, or dropped by the operator. |
