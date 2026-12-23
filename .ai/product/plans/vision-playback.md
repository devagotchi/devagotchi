---
status: proposed
area: product
kind: plan
updated: 2026-12-22
---

# Vision playback: your product, its people and the order to finish it, for you to correct

- Request: you, 2026-12-22: "is this how a real world SME would advise their customer and address
  all use cases taking the time to understand the true vision and how to truly get this
  accomplished". This page is that step: before more is built, your vision and every use case are
  written back in one place, mostly in your own words, with what stands today, what is missing,
  the order to finish it in, and the decisions only you can make.
- How to use it: correct anything here, in place or in a message. Every reading the first draft
  marked "inferred" was settled from the record on 2026-12-22, at your word "make the corrections":
  each is now your words with their date, a fact with its source, or labelled **recommended**,
  **proposed** or **target** with its reason. Those labels are the writer's, not yours, and stay
  until you answer. Quotes carry the date a file records; where only the sessions are known they say
  (2026-12-20 to 22).
- Once you accept it: section 1 moves into [docs/product.md](../../../docs/product.md) (the one
  product description), section 4's milestones replace the sprint table in
  [the POA&M](../../poam.md) (the one work order, ADR 0009), and this page goes to the archive as
  the record of the playback. Until then it changes no plan.
- Read from: `main` at `acf9519b`, then `01322f0d` (ADRs 0021 to 0025, proposed then, accepted 2026-12-22 at `d31541cc`), and the work in
  flight on 2026-12-22: branch `onboarding` (a WIP commit and uncommitted files, among them a draft
  ADR 0020) and `observability` (uncommitted). No build or test was run for this page; each "today"
  says where its proof is.

## 1. The vision in one page

**What it is.** Devagotchi is the developer's hub on the web for working with AI. A person's AIs
(Claude, ChatGPT, Codex, Grok, and models on their own machines) reach that person's machines,
projects and services through one hub, and the person sees, approves and steers all of it from a
browser or a phone. Desktop Commander is the yardstick: everything it does, in Rust, through the
person's own hub, with its users' complaints answered.

In your words:
- "a true commercial SaaS ... white label ... managed/enterprise later"; "competitor to desktop
  commander and have plugins that will also have UI as well"; "phone app, approvals,
  notifications" (2026-12-20 to 22).
- devagotchi.com "is going to deploy and represent my vm/commercial deployment for not just signed
  up users but also our clients that get custom deployments, and managed VMs on our servers or else
  where so we can have clear tags and then the site, the blog, about us, privacy ... mobile for the
  user and their hub and then the staff also should have the same luxury of being able to have
  mobile tailored and browser tailored, same endpoints ... the plugin for the marketplace for claude
  codex" (2026-12-20 to 22).
- "a strong vm dedicated to this as it will be our main homebase and have crosscutting links for the
  site, the admin panel, and then the actual saas dashboard that lets the user feel like they truly
  have a designated hub space, non technical friendly UI and mobile and app notifications"
  (2026-12-20 to 22).
- The experience bar (2026-12-05, docs/product.md): "Driven by its UI", "For people who are not
  developers", "Better than Desktop Commander", "As easy as running as admin, made safe on purpose".

**For whom.**

| Who | What they come for |
|---|---|
| People who build with AI and do not write code themselves: **the first customer**, ahead of developers ("we are targeting non technical users"; "non technical users are paying us to make this turnkey", you, 2026-12-22) | a hub that just works, in plain words, that teaches as they go |
| Developers with several machines and several AIs | every machine and every AI through one address, approvals on the phone |
| You and your staff | a service you run, measure and grow from its own screens, on a browser or a phone |
| Clients who want it run for them, and enterprises | a managed instance on our servers or theirs, or the whole product under their brand |

**The editions** ([editions](editions.md), [ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md),
[ADR 0007](../decisions/0007-core-and-enterprise-boundary.md)):

| Edition | What it is | Who runs it | Code | Stands today |
|---|---|---|---|---|
| Self-hosted (solo / founder) | one owner and the people they add, on their own server; Postgres, ClickHouse optional; the same app and phone | its owner, from the claim | core, public (FSL-1.1-ALv2) | installs with a domain; claim built; ClickHouse always installed (66); "Talk to an expert" missing (59) |
| The hosted service, devagotchi.com | every customer a tenant in a shared Postgres under row-level security, free and paid tiers, the premium ones with a name the customer picks and self-branding ([cloud-edition](../../commercial/plans/cloud-edition.md) decisions 3 and 6, corrected 2026-12-22); a dedicated cell or VM as a paid option once they outgrow it, address unchanged; "Powered by Shippin" | you and your staff | core plus the commercial repository (private) | runs on your VM, following `main` (ADR 0010); not open to customers |
| Managed deployment | the same release on our servers or the client's, tagged, our staff inside only by the owner's timed grant | us, under contract | the same release | by hand (60) |
| Enterprise white label | ordered on devagotchi.com, set up by our AI on their infrastructure, their brand on every page | the client | the enterprise build | not built (90, 92, 45; cloud-edition C11) |

**Why it beats Desktop Commander.**
- Every machine (Windows, Linux, macOS) connects out to the hub, so the AI reaches all of them at
  one address with no port opened; every theme of `.ai/machines/research/2026-10-17-desktop-commander-user-evidence.md`
  proven, not proposed (80).
- Ease authored as safety: trust by default, irreversible steps ask, grants with scopes that end by
  themselves, secrets typed only on the hub's own page, one audit line per action.
- The phone is the assistant: the ask arrives, you answer with a scope, and your running AI is told.
- Plugins in the Claude and Codex marketplaces, with UI inside the chat (cards) and later on the
  machine itself.
- Your AIs together: frontier and local models in channels of your space (the chat space).
- AgenticFF: a board your AIs share, with a factory flow that plans before it builds.
- Built for non-technical people: plain-word outcomes, the technical detail one step away, learning
  in small pieces beside the work.

**What it is not.**
- Not a model host and not a reseller of anyone's AI subscription: "We are not in the inference
  business" (Chatmaton's charter, kept by the [chat space](chat-space.md)).
- Not a native app: the installed web app is the app, on Android first and the iPhone later ([mobile](../../ui/plans/mobile-experience.md), "Which phone first").
- Not an identity provider for other apps: Nomen is the suite's one identity; Devagotchi keeps its
  own sign-in ([ADR 0006](../../identity/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md), proposed).
- Not a fork per customer: one release runs every edition.
- Not Shippin's code: Shippin hosts it from outside; no Shippin crate in its graph (ADR 0007).
- Not its own AI gateway yet: Porta is its own crate later, Bifrost in its place today; until alpha a
  person imports their own gateway (2026-12-04; [connections](../../connections/plans/connections-gateway.md) X11).
- Never hosted on macOS or Windows: the hub runs on Linux; machines run everywhere.

**Plans recovered on 2026-12-22, each in its one home** (your words of 2026-12-22: "this was all
discussed and needs to be properly organized and interwoven"; the whole list, with its sources, is
[plans recovered](../research/2026-12-22-plans-recovered.md)):
- Premium tiers: a name the customer picks, on `hub.devagotchi.com` now and `shippin.to` later, and
  self-branding; tiers held as plan entitlements (ADR 0027, proposed): [cloud-edition](../../commercial/plans/cloud-edition.md)
  decisions 3 and 6. The suite around the service (lazy provisioning, the shippin.ai devspace and
  community, free tiers as starters, fuqn): the same plan, "The suite around the service".
- The three markets (indie and solo, small and medium business, enterprise) and AgenticFF's basic
  flow in the self-hosted release: [editions](editions.md).
- Porta, the AI gateway, and Vaultix offered from Devagotchi:
  [connections](../../connections/plans/connections-gateway.md) X11 and X12.
- Two kinds of plugin, and the plugin's SQLite copy: [plugins](../../clients/plans/plugins.md).
- Android first, the iPhone later: [mobile](../../ui/plans/mobile-experience.md).
- Linking a sign-in method later, and Nomen's sign-in address: [identity](../../identity/plans/identity.md).
- DataMaestro, the harness and its social visuals, the landing's interactive series:
  [commercial-launch](commercial-launch.md) 2.3, 6.3 and 7.1.
- Cloudflare recommended with a referral link: [platform-foundations](../../ops/plans/platform-foundations.md) D10.

## 2. The people and their journeys

Each table: the step, what exists today and what proves it, what is missing (its POA&M item), and
the check that proves it done.

### 2.1 You, the operator and founder

| Step | Today, and its proof | Missing | Done when |
|---|---|---|---|
| 1. Your AI is given the repository and the server; it asks edition, domain, server and SSH user, repeats them, shows the command before running it | `deploy/SETUP.md`, `deploy/setup.json`; `tests/deploy_scripts.sh` | install without a domain (03); the VM made from cloud-init (19) and hardened (20) | a VM made from `deploy/cloud-init.yaml` reaches the claim with nothing typed |
| 2. It installs Postgres, Caddy, the update timer and backups | `deploy/compose/install.sh` (needs `--domain`) | one command of the product's own on the server (02); backups off the server and a restore done (21) | `devagotchi server status` on the server; a timed restore |
| 3. It pastes the claim link to you, saying it is yours, works once, for one hour | the link survives restarts and redeploys (dbab002a); SETUP.md still says 24 hours | the plain hand-over words everywhere an AI reads the link (109); one hour, single use (87, branch `onboarding`) | the installer, `claim-link`, `/.well-known/devagotchi.json` and the connect skill say "paste this now"; an hour-old link refused |
| 4. You set the built-in account's password, then make your master account: username and email (either signs in), first and last name, 18 or older | `/welcome` finishes an account (launch L12; `tests/first_run.py`); passkey claim in `tests/claim_browser.py`; the built-in account, names and age in flight on `onboarding` (ADR 0020, draft) | 87 | 87's browser test: from install to a second person signing up with an invite |
| 5. You land on Cloud Admin's setup guide: name and brand; the domain with its records set through Cloudflare, each step shown as it happens; mail that arrives (SPF, DKIM, DMARC) and a password-reset mail; sign-in methods (Google); staff; plans; legal pages; search titles; sign-ups | Overview › Setup ("4 of 7 ready"); Settings › DNS records and › Domains (93b66261, ADR 0011); eight DNS adapters on one conformance suite, against stand-ins only (693f9dac); providers connect and check | the guide's steps checked by the hub (06, 78); mail and sign-in reading the connected provider (07); every setting on a screen (08, 53); SPF, DKIM, DMARC (10); terms and privacy linked from sign-up (42); devagotchi.com's own records set through Cloudflare for real (96) | from screens alone after the claim: the domain set, mail that arrives, a sign-in provider working (Sprint 1's exit) |
| 6. Sign-ups stay closed; you make an invite code (single or multi use, expiry, optional early-adopter grant) | Sign-ups › Waiting list; invites and the `closed` rule in flight on `onboarding` | 77 (decline, invite, where each came from), 87 | a code made, used once, listed with who used it, revoked |
| 7. Your own customer space on `app.` works like anyone's, apart from the panel | roles in the shell, Cloud Admin in your menu (launch L11) | 79 | a test claims a hosted hub and walks both |
| 8. You watch it run: real figures, installs, customers, instances | Insights (launch L16, `tests/analytics_browser.py`); Staff and Roles (b7cc321e, bbfa7ab4) | 110, 62, 77, 60 | milestone M3's demo |
| 9. You steer updates: channel, update now, roll back, back up | Settings › Updates (9cf376ce, 6359bdd1); its live report waits on the claim | 93 | a rollback from the screen, its alert on your phone |
| 10. You run it from your phone | one phone app for everyone, drawn by the server | the staff phone app (81) | installed from its own address, showing only the panel |

### 2.2 Staff, by role

Built on main: five built-in roles and your own, every endpoint's decision a reviewed row
(`engine/hub/src/authz/tests/matrix.rs`, `docs/roles-and-permissions.md`), granted from Cloud Admin ›
Customers › Staff and › Roles. Every staff member is a customer too, with a space of their own
(2026-12-10).

| Role | Does | Screens | Missing |
|---|---|---|---|
| Admin | staff, settings, plans | all | a fresh passkey for privileged acts (32); hardware passkeys for staff (35) |
| Billing | plans, prices, invoices, credits, coupons | Revenue | payments (41), specials (98) |
| Support | answers customers, reads health, proposes changes the customer approves | Customers (read), the support board | consent-based access into a space (33); the help centre and tickets (commercial-launch 9.6) |
| Operations | deploys, updates, rolls back and restores instances and cells; incidents | Instances, Updates, Backups | Instances (60), alerts (38), restore drill (21) |
| Read-only | reads the dashboards | Overview, Activity | the same checks in Postgres row-level security (64) |

The journey: invited with a role → signs in with a passkey → sees only the sections their
permissions open (built) → the same on the staff phone app (81) → every act audited (built).

### 2.3 A customer on the hosted service, free and paid

| Step | Today, and its proof | Missing | Done when |
|---|---|---|---|
| 1. Visits devagotchi.com, signs up on a phone with an invite: username, email, password, names, 16 or older (free) or 18 (paid), terms accepted; signing in with Google later offers to link it ([identity](../../identity/plans/identity.md)) | sign-up by email and password (`tests/first_connect_browser.py`); names, age and invite in flight (`onboarding`) | 87; 42; the landing page's claims checked (65) | 87's test at 390 px |
| 2. Lands on their Home in their own space | Home (launch L6) with its steps; the welcome gate | the first-run quest (126, ADR 0016) | the quest's steps checked by the hub |
| 3. Installs the app and turns on notifications from a tap | installable (`tests/app_browser.py` iPhone 13, `tests/android_browser.py` Pixel 7, both emulated); `/notify` (3f2a987c) | a push on a real iPhone and Android phone (14); one phone shell (131, ADR 0019); the reminder from their AI (73) | the operator's receipt on both phones (Android first: rec-b) |
| 4. Connects a machine: their AI's `machine_add` gives one line, the machine asks to join, approved with the code it shows | built (launch L8; `tests/compose_join.py`, `tests/e2e.py`) | macOS cannot be installed or joined yet; parity proven on Windows only (61) | every tool through mcp.devagotchi.com on Windows, Linux and macOS |
| 5. Connects the plugin in Claude Code or Codex, giving only "devagotchi.com" | proven end to end against local hubs (`tests/plugins_connect.py`, 0ea9c2c3) | against devagotchi.com itself (100, waits on 96); ChatGPT, Claude Desktop's package and VS Code (18) | each client signed in to devagotchi.com, recorded |
| 6. Approves on the phone with a scope: once, this task, always in this project, never; takes a rule back in one tap | one ask on every surface (launch L13: `/asks`, push, mail, the in-chat card) | scopes (12); full access per project, timed (13) | a rule answers the next request; its removal makes the hub ask again |
| 7. Their running AI is told the answer | the AI sees it at its next tool call | live delivery into the session (58) | Claude Code's session shows the answer without a tool call |
| 8. Chooses what reaches them, per kind and project, with quiet hours | push on or off per device | 11 | a kind switched off sends nothing |
| 9. Chats with several AIs in channels, frontier and local | nothing ([the chat space](chat-space.md), proposed) | 102 | chat-space M13 |
| 10. Upgrades, or moves from an early-adopter grant to a subscription; sees limits; exports or deletes their data | plans and limits by key | 41, 98, 43; limits shown (commercial-launch 9.13) | milestone M6's demo |
| 11. Puts their own domain on their own Cloudflare (paid) | built on main (6a8f7ff4), against stand-ins | a real domain, Cloudflare and certificate (44, 97) | a test domain answering over TLS |
| 12. Picks their own name on a premium tier, or brands their hub (you, 2026-12-22) | chosen names built in core behind the plan limit `usernames` (cloud-edition C13) | the suffix on devagotchi.com and its Public Suffix List entry (cloud-edition decision 3, your choice); branding (45, 92); the premium tiers as entitlements (rec-a) | a premium test account takes `<name>.hub.devagotchi.com` and its hub answers there; a free one cannot |

Free and paid differ in limits and features, not in architecture (cloud-edition decisions 1 and 6):
free has a random address, limits and the chat routes that cost the service nothing; paid adds a
name the customer picks (on `hub.devagotchi.com` now, `shippin.to` later: decision 3, corrected
2026-12-22), self-branding on a premium tier (decision 6), its own domain, included AI credits and a
dedicated place as an option.

### 2.4 An enterprise client with a managed deployment

| Step | Today | Missing | Done when |
|---|---|---|---|
| 1. Orders on devagotchi.com: edition, domain, server and its access, their brand | nothing | 90 | the order's state seen by them and by us |
| 2. Our AI installs it with that access and hands their owner the claim link | the installer and the claim (as for you) | 90 with 86 | their owner claims it from the link |
| 3. It appears in Cloud Admin › Instances, tagged (client, edition, where it runs, channel) | nothing | 60; **tags are named by no item yet** (D11) | an instance made, updated, backed up and restored from the panel |
| 4. Their brand on every page, their sign-in, their legal pages | the site directory carries words and look | 92, 48 (their own sign-in), 45 | a test with a site that is not ours |
| 5. Our staff work inside only by the owner's grant, timed and audited | the rule (ADR 0003 decision 5); grants not built (cloud-edition C2b) | 33 | no grant, no access; expiry ends it |

### 2.5 A self-hoster

The journey: the README's one line → the claim (2.1, steps 3 and 4) → their app, machines, plugins,
phone and AgenticFF's basic flow ([editions](editions.md)) → one anonymous report a day reaches
devagotchi.com (built: `ops/telemetry`, `docs/telemetry.md`) and shows on your Installs (62; in flight on `observability`) → updates on their
channel (93) → "Talk to an expert" or "Manage my instance" (59). Proven today by
`tests/first_connect.py` (install line, claim, an AI client connecting, the token numbers). Missing:
the install with no ClickHouse (66), with no domain (03), arm64 for the commercial image (24),
uninstall (22).

### 2.6 The AI clients and the plugins

| Client | How it reaches the hub | Today | Missing |
|---|---|---|---|
| Claude Code | the Devagotchi plugin from this repository's marketplace; its connect skill reads `/.well-known/devagotchi.json` | proven locally (`tests/plugins_connect.py`) | devagotchi.com itself (100) |
| Codex | the same plugin, `codex mcp add` | proven locally | the same |
| Claude apps (claude.ai, Desktop) | a custom connector (remote MCP); Desktop's config by `devagotchi setup` | partial | Desktop's package (18) |
| ChatGPT | a custom MCP server (Business, Enterprise) | absent as a plugin | 18 |
| Grok Build, Cursor | connect steps in the client catalog (`engine/connectors`) | steps only | a signed-in session recorded (18) |
| VS Code | none | absent | an extension (docs/product.md, increment 268) |

Every client must: install once, sign in, show UI inside the chat (cards for machines, usage and
asks: built, launch L14), carry the update notice (17), be told answers live (58), and later show
views on the person's machine from a local copy (47, 72). Your AIs on different machines talking to
each other is 75. The two kinds of plugin (for AI clients, and for Devagotchi itself) and the
plugin's SQLite copy are [plugins](../../clients/plans/plugins.md)'s, corrected 2026-12-22.

### 2.7 A visitor to the site

The journey: devagotchi.com → landing (its interactive series, commercial-launch 7.1), pricing (the
tiers of cloud-edition decision 6), docs, blog, about us, privacy, terms → every claim true
or marked coming (65) → a post, a guide or a how-to video (built on main: the `content` domain,
`/blog`, `/guides`, the feed, the sitemap and structured data, 87413c6d) → joins the waiting list or
signs up with an invite (87) → each page's search title and share image edited from Cloud Admin ›
Growth, and the funnel from visit to first AI app (71). The site's `terms.md` and `privacy.md` exist as
defaults, unlinked from sign-up (42). **No item names an "About us" page (D13).**

## 3. The architecture in one picture

```text
  browser (site /, app /app, Cloud Admin /ops)    the installed phone app    AI clients + plugin    email
        |                                               |                          |  MCP at /mcp
        +---- actions: typed endpoints, generated from the hub's Rust ----+---- MCP tools: the same operations
        |     events: one stream per account (ADR 0008)                   |
        |     intents: "show this" (ADR 0017)                             |
  +-----v-------------------------------------------------------------------------------------------+
  | the UI fabric, ui/ (SvelteKit, ColdLight): tokens > recipes > primitives > blocks > sections >   |
  | templates > patterns > pages (ADR 0012 to 0019, accepted); it renders what the engine says       |
  +-----------------------------------+-------------------------------------------------------------+
                                      |  the seam: ui/src/api/ (generated client, one `call`, one refusal: ADR 0024)
  +-----------------------------------v-------------------------------------------------------------+
  | the hub, engine/hub (Rust), inside one binary `devagotchi` that also runs the broker and link   |
  | each domain: mod (front door), model, store, service, http, mcp, cli, tests (ADR 0021)          |
  | identity  authz  machines  agenticff  connections  providers  dns  hosts  events  input  notify |
  | content  updates  settings  ops  tenancy*  offers*  ...                                         |
  +--------+---------------------------------+-------------------------------+---------------------+
           | link, opened by each machine     | Postgres: the record, RLS      | ClickHouse: statistics (optional)
     the broker on Windows, Linux, macOS      | (ADR 0001, 0005, 0008, 0023)   | Caddy edge, TLS on demand (ADR 0011)

  * multi-tenancy: in core today, bound for the commercial repository (ADR 0007, slice M2)
```

**The decisions, by boundary.**

| ADR | Decides | Boundary | Status |
|---|---|---|---|
| [0001](../../agenticff/decisions/0001-hosted-board-postgres-and-clickhouse.md) | boards in Postgres, statistics in ClickHouse | data | accepted |
| [0002](../../agenticff/decisions/0002-bound-board-offline-cache-and-queued-drafts.md) | offline: reads kept, writes queued with receipts; claims, approvals and completion never queued | data, phone | accepted |
| [0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md) | pooled cells for everyone, a dedicated place as a paid option; staff in only by grant | hosting | accepted, amended 2026-12-06 |
| [0004](../../engine/decisions/0004-optional-cache-dragonfly.md) | an optional cache, never the record | data | accepted |
| [0005](../../agenticff/decisions/0005-agenticff-postgres-everywhere.md) | AgenticFF on Postgres as a library, a binary or a container | AgenticFF | accepted |
| [0006](../../identity/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md) | Nomen the suite's one identity; every app its own sign-in in three postures; AI identities | identity | **proposed** |
| [0007](../decisions/0007-core-and-enterprise-boundary.md) | core public, enterprise private, Shippin a host | editions | accepted |
| [0008](../../engine/decisions/0008-one-account-one-session-list-one-event-stream.md) | one account, one session list, one event stream; every surface a view | events | **proposed** |
| [0009](../../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md) | one work order, one decision log, plans by area: the answer to context rot | process | accepted |
| [0010](../../deployment/decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md) | devagotchi.com on `main` until you move it; channels on a screen | deploy | accepted |
| [0011](../../deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md) | every part under its path on every name and the IP; names are aliases | hosts | accepted |
| [0012](../../ui/decisions/0012-the-original-coldlight-is-absorbed-not-reinvented.md) | your original ColdLight absorbed in four batches | UI | accepted 2026-12-22 |
| [0013](../../ui/decisions/0013-one-ui-fabric-tokens-recipes-components-sections-templates-pages.md) | one fabric: five token tiers, five component levels, pages that only place | UI | accepted 2026-12-22 |
| [0014](../../ui/decisions/0014-visual-families-and-backdrops-are-chosen-by-scope-as-token-data.md) | families (flat, glass, neuro, chrome, retro, stark) and backdrops set per section, contrast checked in 72 schemes | UI | accepted 2026-12-22 |
| [0015](../../ui/decisions/0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md) | depth and motion as tokens, an effects tier, budgets per page | UI | accepted 2026-12-22 |
| [0016](../../ui/decisions/0016-every-control-answers-a-hand-and-delight-is-rationed.md) | every control answers a hand; quests, milestones, rationed celebrations | UI | accepted 2026-12-22 |
| [0017](../../ui/decisions/0017-the-ui-takes-actions-events-and-intents-as-typed-signals-only.md) | three typed signals between UI and engine | UI and engine | accepted 2026-12-22 |
| [0018](../../ui/decisions/0018-stories-first-are-the-look-and-accessibility-baseline.md) | every state a story; stories run in CI with axe and screenshots | UI | accepted 2026-12-22 |
| [0019](../../ui/decisions/0019-one-phone-shell-the-portal-with-the-assistant-as-one-surface.md) | one phone shell, the portal Home, the assistant as one surface | UI, phone | accepted 2026-12-22 |
| 0020 | the built-in account returns beside your master account; one-hour link; invites; closed sign-ups | identity | drafted on branch `onboarding`, uncommitted, written as accepted from your words of 2026-12-22 |
| [0021](../../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md) | layers and what each may use; a domain is the major category and keeps its own interfaces; sub-domains nest under it with the same role files, two levels at most; a role name is never a folder; one concept, one domain, its owner in the lexicon; an area card per domain | engine, every crate | accepted 2026-12-22 (on main, d31541cc) |
| [0022](../../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md) | configuration belongs to its domain: each owns its deploy-time section in its `model.rs` and registers its live settings with the one registry; `config/` is the loader only; the environment read at entry points; secrets only through the secret store and one vault | engine, deploy | accepted 2026-12-22 (on main, d31541cc) |
| [0023](../../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md) | data access: Postgres through sqlx and the one store (`platform/store`); new queries with SeaQuery; SQL only in `store.rs`; a migration named by its domain's prefix; row-level security as the tenant and permission wall; one transaction helper | data | accepted 2026-12-22 (on main, d31541cc) |
| [0024](../../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md) | typed contracts from the engine to the UI and the AI: types and bounds in `model.rs`; endpoints and MCP tools one name, `<domain>_[<thing>_]<verb>`; the generated client the UI's only way in; Svelte renders and the engine decides; one refusal shape `{code, message, next}`; the account's events in ADR 0017's envelope as the one live channel | engine and UI, AI | accepted 2026-12-22 (on main, d31541cc); the engine's side of 0017 |
| [0025](../../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md) | context that does not rot: one home per kind of document; one router (`AGENTS.md`) per boundary; a generated card per domain; decisions linked from the code and the rule that holds them; plans only under `.ai/`, `docs/` reference only; one reading order | process | accepted 2026-12-22 (on main, d31541cc); extends 0009 |
| 0026 | where the chat lives (chat-space Q1): core keeps the chat of one environment, the cloud the paid route, metering and moderation, amending 0007's "enterprise chat" | editions, chat | not written; the number the chat-space plan now names (D7) |
| 0027 | three gates, each decided in the engine: roles say who may, feature flags whether it is on, the plan what is included; pseudonymous product analytics | authz, plans, measurement | proposed (on main, 09b6fc96); named here by number only |

**The layers and domains** ([program](program.md) §2, [ADR 0021](../../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md),
accepted): `platform/` (contracts, store, ipc; depends on `platform/` only), `engine/` (machine
engine, hub, lexicon, catalogs, documents), `interfaces/` (only an interface that is a crate of its
own: the local MCP), `runtime/` (the wrapper, the link), `agenticff/` (submodule; `platform/` only),
`apps/`, `ui/` (the generated client only), `devtool/` (bebop, api-codegen; nothing depends on it).
Three crate edges point the wrong way today and go on a baseline (133). Inside the hub a domain is
the major category, a vertical slice that keeps its own `http.rs`, `mcp.rs`, `cli.rs` and `web/`;
a part with a concept of its own nests as a sub-domain with the same role files
(`identity/passkeys/{mod,model,store,service,http}.rs`); a role name is never a folder; each concept
has one owning domain, written in the lexicon (134), and every other domain calls its `service`.
The renames agreed on 2026-11-25 were never applied (112).

**Configuration** ([ADR 0022](../../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md),
accepted): each domain owns its deploy-time section in its `model.rs` and registers its live
settings with the one registry in `settings/` (136); `config/` only loads and composes (137); the
environment is read at entry points only; a secret is a `*_env` name or a 0600 `*_file` filled from
the deploy's secret store, and a secret a person types is sealed into one vault (138). Today
`HubConfig` has 26 public fields, `config/` defines other domains' section types in 12 files, and 88
files outside it import `crate::config`.

**Data** ([ADR 0023](../../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md),
accepted): Postgres through sqlx, opened and scoped only by `platform/store`; every new query a
SeaQuery value with every value bound; SQL only in a domain's or sub-domain's `store.rs` (99 files
hold it elsewhere today: 139); a migration named `NNNN_<prefix><what>.sql` for the domain whose
tables it changes; forced row-level security on every tenant table, and a permission policy on what
staff read (140); `transaction!` the one way to write. The move off sqlx's Any pool is yours to order
(141).

**Where the fabric meets the engine.** "svelte to be the dumb UI that properly displays the rust
engine, sqlx/seaquery, clear signals and types ... proven patterns not against" (you, 2026-12-22).
[ADR 0024](../../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md) (accepted)
is the engine's side and ADR 0017 the UI's. Built: 95 typed endpoints, the client generated from the
hub's Rust, one `call`, the HTTP refusal `{code, message, next}`, the same operation as the AI's
tool, and the account's event table. Decided by 0024, not built: each domain's bounds exported to
the UI so no page writes its own number (142); one refusal shape on HTTP, MCP and the command line,
declared once per domain (143); one name per act, the tool named as its endpoint (`machines_add`,
never `machine_add`: 144); the account's events as the one live channel, `events_stream` over
server-sent events in ADR 0017's envelope, with no polling (127). Not built either: intents and one
Refusal block (ADR 0017: 128); the UI's route folders mirroring the engine's domains (10 of 32 do,
organization audit finding 11).

**The edition boundary** (ADR 0007): core is one environment; multi-tenancy, billing, the panel and
provisioning belong to the private repository. It is moving the wrong way: `tenancy/` is 19,285
lines in core and 129 files in 24 domains import it ([organization audit](../../engine/research/2026-12-22-organization-audit.md)
finding 3). D17 below.

**Context rot.** ADR 0009 is the answer in place: one work order, one decision log, plans by area
with generated cards, checked by bebop. [ADR 0025](../../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md)
(accepted 2026-12-22) extends it to the instruction files, `docs/` and the code's front doors: one home per
kind of document, one router per boundary (145), a generated card per domain (135), decisions
linked from the folders they govern, plans only under `.ai/` (146), one reading order, and the
checks that keep it so (147, 148). Found while writing this and corrected in the same commit: the
POA&M said "not pushed" for nine items now on main, and two sets of numbers were claimed twice
(D9, D7). Still open: about 18 plans live in `docs/`; 17 of 26 hub domains have no area card.
Section 6 says how each is kept from coming back.

## 4. Milestones, each ending in a demo you click through on devagotchi.com

| M | Name | The demo in one line | Needs from you |
|---|---|---|---|
| M1 | Open the doors | your AI installs the home base, you claim and set it up from its screens, and invite a customer who signs up on a phone | D2, D3, D13; the Cloudflare token, the mail account, the Google client, the legal text |
| M2 | Their machine, their AI, their phone | the customer connects a machine and Claude, and answers Claude's request on the phone with a scope | an Android phone (your iPhone later, rec-b), a Mac; D6 |
| M3 | Run the business | real dashboards, Installs, and a tagged managed instance made, updated and restored from the panel | a server to manage; D11; the tracing backend |
| M4a | One UI: the fabric and its looks | Storybook on your phone: every component in every family, backdrop and effects tier; one Home section retro, the next glass over a grid | D5; your eye on each family |
| M4b | One UI: the hand and the delight | the setup guide as a quest, cards that rise and open into their page, undo in place of "are you sure?" | your eye on each |
| M5 | The chat space | Claude, GPT on the customer's key and a local model answer side by side in a channel; the dock on every screen | D7 |
| M6 | Billing and early-adopter plans | a test-mode purchase, an early-adopter grant moved to a subscription, an enterprise order set up and claimed | Stripe test account, prices, early-adopter terms |

**Target** dates, two weeks a milestone; each is set firm when its milestone starts and moves only by
a dated line (POA&M rule 3): M1 by 2027-01-10, M2 by 01-24, M3 by 02-07, M4a by 02-21, M4b by 03-07,
M5 by 03-21, M6 by 04-04.

### M1: Open the doors (install, claim, onboard, invite; browser and phone)

**Foundation, no demo of its own** (checked by CI and bebop):
- 111: the holes in the structure checks closed, each with a shrink-only baseline (web/ and tests/
  looked inside, role-named folders refused, front doors, `mod.rs` capped, SQL only in `store.rs`,
  `crate::tenancy` imports baselined, the UI page-folder rules), with 50 (the UI structure test).
- 112: the agreed renames as one mechanical batch, done in a quiet window: after `onboarding` and
  `observability` merge and before any new branch starts, because it touches every file they touch.
- 113, only for the concepts M1 touches: sign-in (`login/` into `identity`), sessions, roles, settings
  (`config/live` into `settings`), mail, host names. The other concepts follow with the milestone that
  touches each.
- With ADRs 0021 to 0025 accepted (2026-12-22), the items of theirs that M1's own work needs: 133 (the
  layer table and its three wrong-way edges), 135 (an area card for each of the 17 hub domains
  without one), 136 (the settings registry, with 113's settings), 140 (the schema checks), 144 (one
  name per act, in 112's batch) and 145 to 148 (a router per boundary, `docs/` as reference, bebop's
  context rules, the archive warnings). 134, 137 and 139 follow with 113, domain by domain; 142
  and 143 with the UI's signals in M4a; 138 (one vault) once you choose its home; 141 (off the Any
  pool) only when you order it.
- 01 (the nightly green; 85, 94, 95 and 104 to 107 fixed as they block it), 02, 04 (a push on the
  server within 30 minutes), 57, 108 (TLS on the bare IP), 19, 20 and 21 (the home base made from
  cloud-init, hardened, its backups off the server and a restore done before a stranger's data lands).

**Items the demo shows:** 86, 87 with ADR 0020, 109, 96, 06, 07, 08, 53, 10, 42 (pulled forward from
Sprint 8: a stranger signs up in this demo), 77 (sign-ups), 79, 65, and 84's screens (the Go hub's
Overview checklist and Settings by domain, read from its clone first).

**One connected system, proven in order** (the operator, 2026-12-22: "a true foundation to extend and test myself as a customer and the official mcp, auth, identity manager, creating myself as a customer, the automatic URL we established ... none of this is being connected as one true system"): you are the operator and the first customer of the same hub. After the master account, your own space is made at your first use, it answers at its automatic address `<your-name>.hub.<domain>` over a trusted certificate (`tenancy.domains` set at install, the tenant names approved for certificates, the wildcard on the DNS records page), an AI client connects to the official MCP at that address through the hub's own sign-in and consent, and `whoami` answers with your space; a second person invited signs up into a space of their own that neither of you can see across. One automated journey, `tests/m1_journey_browser.py`, walks every link in that order on a real stack in CI (with this stack's Caddy) and then against devagotchi.com; the claim waits for it to pass.

**The demo:**
1. In a fresh chat, give your AI the commercial repository and say "set this up on <server>". It
   asks edition, domain, server and SSH user, repeats them, and shows the install line first.
2. It installs and pastes the claim link with "this is yours; it works once, for one hour".
3. You open it (on the IP or the domain): set the built-in account's password, then make your master
   account. You land on Cloud Admin › Overview, on the setup guide.
4. Domain: connect Cloudflare (the token typed on the page, never in the chat); watch each record set,
   in plain words; the names turn proven.
5. Email: connect the mail provider, Test; SPF, DKIM and DMARC shown; a password-reset mail arrives.
6. Sign-in: Google on, Test. Legal: terms and privacy published. Sign-ups stay closed.
7. Sign-ups › Invites: a single-use code with an early-adopter grant until a date.
8. On a phone, a second person opens devagotchi.com, signs up with the code (16 or older on free),
   lands on their Home and installs the app to the Home Screen.
9. In Cloud Admin › Customers you see them, where they came from and their grant; your own space on
   `app.` shows nothing of the panel.
10. After a redeploy every link still works; a link past its hour is refused and `claim-link --new`
    gives a fresh one.

Proved by 87's browser test (install to a second person signing up with an invite), bebop green on
the new rules, and the nightly green.

### M2: Their machine, their AI, their phone

**Items:** 61 and 80 (Desktop Commander on Linux and macOS, macOS install and join included), 100 and
18 (the plugins against devagotchi.com), 14, 11, 12, 13, 58, 73, 15, 16 and 17 (what changed, in the app
and through the plugin), 51 and 52 for machines (list, detail, add, on the domain shape), 81 (the
customer's half), 82, and ADR 0019's one phone shell (131; the ADR accepted 2026-12-22).

**Proposed, rec-b** (you, 2026-12-22: "android for now"; [mobile](../../ui/plans/mobile-experience.md), "Which
phone first"): M2's phone receipt is the Android phone's. The iPhone's receipt, with the app's
Home Screen help (mobile O5), moves after M2, and items 14 and 82 stay open until it comes.

**The demo:**
1. The customer from M1 installs the plugin in Claude Code from the marketplace and gives it
   "devagotchi.com"; Claude says it is the hosted service and opens sign-in; they consent.
2. "Add this machine": Claude gives one line; they run it on a Linux box and on a Mac; the phone buzzes;
   they approve with the code the machine shows.
3. Claude runs a command, reads a PDF and edits a file on each machine.
4. Claude asks to install Codex on the Mac; on the phone they answer "always in this project"; the next
   matching request is not asked; they take the rule back in one tap; the next one asks again.
5. The moment they answer, Claude's session says so, without calling a tool.
6. They switch off "agent finished" pushes and set quiet hours; nothing buzzes.
7. A new build reaches devagotchi.com; the app shows what changed and Claude says it in the chat.
8. The same from Codex on Windows.

Proved by `tests/plugins_connect.py` run against devagotchi.com's names, `tests/e2e.py` through
mcp.devagotchi.com on Windows, Linux and macOS, and your receipt on a real iPhone and Android phone.

### M3: Run the business (dashboards, Installs, managed deployments with tags)

**Items:** 110 with 39 (flags), 62, 63, 64, 77 (a customer's detail, suspend, export, delete) with 51
for customers, 60 with tags (D11), 93 finished, 03 (an install with no domain, for a client's
server), 81 (the staff half), 89 (Ops › Agents and Ops › Instructions: your parallel agents' last
session and every instruction file measured), 91, and the observability work (36, 37, 38, 70: one
envelope for events, telemetry and logs with their metadata; traces and errors; an alert on your
phone).

**The demo:**
1. Cloud Admin › Overview on the laptop and on the staff phone app: real figures with the last period
   beside them and a line per day; tap a figure and its rows open.
2. Installs: self-managed installs by build, system and processor, active this day, week and month;
   nothing personal.
3. Instances: devagotchi.com's shared cell; "Make an instance" for a test client on a server you
   name, tagged; it installs from cloud-init and its owner gets the claim link; you update it, back it
   up and restore it from the panel, and the restore is timed.
4. Customers: one near a threshold, and the tier that pays for the move.
5. A Support member's phone shows only what Support may see.
6. A measurement still being built shows for one account, behind a flag, until a date.
7. Ops › Agents and › Instructions show the last session of parallel agents and every `.md` they read.
8. A test outage reaches your phone.

### M4a: One UI, the fabric and its looks

**Items:** 114 (the umbrella), ADRs 0012 to 0015 and 0018 (accepted 2026-12-22), then 115 (batch A: the
original's visual layers as tokens in your palette, the SVG filters and surfaces), 119, 120, 121,
122, 123, 124, 129, 130, 103 (ColdLight as its own package, accessibility enforced), 69, 27, 28; and,
with ADRs 0017 and 0024, 127 and 128 (the live channel, one Refusal block) with 142 and 143 (the
engine's bounds and refusals they read).

**The demo:**
1. Storybook, published with every push at a staff-only address, opened on your phone.
2. Switch Family (flat, glass, neuro, chrome, retro, stark), Backdrop (wash, glow, grid, mesh), Effects
   (light, standard, full), light and dark, more contrast: every component readable in each.
3. Home: the figures row retro vector, the map stage glass over a circuit grid, side by side.
4. A card rises under the pointer, sinks when pressed and grows into its page; back reverses it.
5. CI: every story rendered in Chromium, axe with no violation, screenshots compared, page budgets held.

### M4b: One UI, the hand and the delight

**Items:** 116 (batch B: the original's behaviours and every missing component kind), 118 (batch D:
the knowledge games, the presence), 125, 126, 68 (command menu, shortcuts, undo, skeletons, kept
drafts), 54, 26 (each Rust page deleted when its screen ships), 92, 132 (the portal Home).

**The demo:** the setup guide as a quest ending in one rationed celebration; the Devagotchi mark's
moods (at work, waiting for you); a knowledge game while a machine joins; Undo after a change instead
of "are you sure?"; Ctrl+K anywhere; the phone's Home as large live tiles; no server-drawn page left
for any screen converted so far.

### M5: The chat space

**Items:** 102 (chat-space M0 to M7, M10, M13) after D7, 117 (batch C: the AssistantDock from your
chat overlay, Clyffy's orb and presence), 75, 47, 72.

**The demo:**
1. A customer opens their space: #general, their assistant channel, #approvals, #machines; makes
   #launch-plan.
2. Adds Claude through their Claude app, GPT on their own key and a model on their machine through
   Ollama.
3. "@claude @gpt": both answer side by side; each answer says which AI and who paid.
4. An AI's request posts its card in #approvals; its one button opens the ask; they answer on the phone.
5. The dock on every screen opens their assistant channel; on the phone the mark above the tab bar
   opens it as a sheet.
6. A second customer sees none of it.

### M6: Billing and early-adopter plans

**Items:** 41, 98, commercial-launch 4.6 (credits) and 9.4 and 9.13, 88 (service, tier and space
settings), 43, 44, 45, 90, 59.

**Proposed, recovered 2026-12-22:**
- **rec-a** the premium tiers as plan entitlements: a name the customer picks on
  `hub.devagotchi.com` (later `shippin.to`) and self-branding, per [cloud-edition](../../commercial/plans/cloud-edition.md)
  decisions 3 and 6 and ADR 0027 (proposed). The suffix and one premium tier or two are your choice.
- **rec-c** Cloudflare recommended with the service's referral link where a person is sent for an
  account ([platform-foundations](../../ops/plans/platform-foundations.md) D10). The affiliate
  account is yours to open.

**The demo:**
1. Revenue › Plans: free (16 or older), the paid tiers, an early-adopter plan granted until a date.
2. A customer on that grant moves to a paid subscription in test mode; nothing migrates.
3. A coupon at checkout; an invoice they download; a failed payment retried and told.
4. A pack of credits bought once; use spends it; the customer and staff see the same balance.
5. A limit reached says how to get more.
6. The customer exports their data, then deletes their account.
7. An enterprise orders a white-label hub; our AI installs it on their server; their owner gets the
   claim link; their brand on every page.
8. (rec-a) A customer upgrades to a premium tier, picks `<name>.hub.devagotchi.com` and brands their
   hub; a free account is offered both and cannot take them.

### After M6, in this order

AgenticFF in the app and on the phone with its factory flow, and the Go hub's AI gateway and Studio
(46, 83, 84's second half), with Porta behind it (**rec-d**, proposed: connections X11, Bifrost first);
Vaultix offered from Devagotchi (**rec-e**, proposed: connections X12); DataMaestro, the whole Postgres
from Cloud Admin (**rec-f**, proposed: commercial-launch 2.3); the benchmark harness and its visuals
for the alpha's announcement, after the in-chat views (**rec-g**, proposed: commercial-launch 6.3);
devspaces from a joined machine (74); single sign-on and directory sync
(48); the rest of 113 with 134, 137 and 139, and the SeaQuery conversions (49), domain by domain;
141 if you order it; ADR 0007's M2 (tenancy to
the private repository); the solo release (66, 22, 23, 24); a staging copy (40).

## 5. Decisions you must make

| # | Decision | Recommendation |
|---|---|---|
| D1 | Do these milestones replace the POA&M's sprint table, each ending in its demo? | Yes, in one commit; this page then goes to the archive and section 1 into docs/product.md |
| D2 | ADR 0020: the built-in account returns; one-hour single-use link; username and email; names; age; invites; closed sign-ups | Accept, and land it with its code. It contradicts `deploy/SETUP.md` rule 4 and step 7 (24 hours, "no built-in or default account"), docs/platform.md's Bootstrap row, editions.md and commercial-launch 1.7: fix each in the same commit |
| D3 | The strong VM as home base. devagotchi.com runs on a VM on your bare-metal server in the datacenter (the home base server) | A new dedicated VM, made by M1's cloud-init install so the home base is itself the first proof. Its size, **recommended**: about 8 vCPU, 32 GB memory, 500 GB NVMe, Postgres on its own volume, backups copied off the host, because the commercial edition runs the hub, Postgres, ClickHouse and Caddy together on it, with headroom for the managed tenants it will carry; the old VM kept until its names point at the new one. Which host and address, and the SSH user, are yours to give; nobody connects to a guessed host |
| D4 | ADRs 0012 to 0019 (the UI) | **Decided 2026-12-22:** all eight accepted (your answer: "acceptd"), their open choices as each ADR's "Accepted with" records. The recommendation was: Accept 0013, 0017 and 0018 now, so M1's pages are built on templates, signals and stories; accept 0012, 0014, 0015, 0016 and 0019 after you have seen batch A's families (115) in Storybook, since they set the look and you approve looks by eye |
| D5 | Move batch A (115: the visual layers, tokens only) into M1 as its second build? | Yes: it touches no page, and the first customer you invite sees your look. Cost: M1 takes longer |
| D6 | ADR 0006 (one Shippin ID) and ADR 0008 (one event stream) are still proposed though code depends on them (the events domain, ADR 0017, ADR 0020's account propagation) | Accept both; 0006's open question as it recommends, (c). Google "shared with Shippin", **recommended** reading: one Google Cloud project and its verified consent screen, with Devagotchi's own OAuth client and its own return addresses (every name people sign in on, registered with Google, ADR 0011 point 6), because separate clients keep each product's consent and revocation apart; "Continue with Shippin" added once Nomen is ready |
| D7 | The chat space's Q1 to Q4 | As [the plan](chat-space.md) recommends: Q1 the chat is core's, the cloud keeps the paid route, metering and moderation (ADR 0026, amending 0007; the plan said 0011, which the paths decision holds, and says 0026 since this commit); Q2 the chat space is Devagotchi's and Chatmaton stays its own; Q3 yes, on paid plans, after payments; Q4 submit the Sign in with ChatGPT form now |
| D8 | Work in flight when this was written: `onboarding` (M1), `observability` (M3 work, outside M1), the backend ADRs (on main since 01322f0d; accepted 2026-12-22), this playback, and a UI correction (stories in CI, Home's phone layout) | Finish `onboarding` first. Let `observability` land what it has to its tests (the envelope and Installs feed M1's setup and M3), then start nothing more of M3 before M2's demo. ADRs 0021 to 0025 are accepted (2026-12-22, decided), before 112's renames, so the renames follow them. None of this counts against M1's two-build limit (section 6) |
| D9 | Numbers claimed twice: the UI audit and ADR 0012 called batches A to D items 111 to 114, which the POA&M gave to the organization audit's fixes; ADRs 0021 to 0025 labelled theirs 0021-a and so on | Done in this commit, from the next free number in the POA&M (115): batches A to D are 115 to 118, the UI audit's other items 119 to 132, ADRs 0021 to 0025's items 133 to 148, each in every file that names it and added to the POA&M as Open, closing on its ADR's acceptance. Yours to change if you want other numbers. **Decided 2026-12-22:** the numbers stand (ADR 0025, "Accepted with") |
| D10 | The Go AgentHub clone (the operator's local clone, its last eleven commits, head 3cdc8e2 of 2026-12-01, nothing uncommitted) is on no remote: one disk holds the only copy. (Settled, not a decision: the original ColdLight's home, the operator's own checkout, is the private a private repository of the operator's repository on GitHub, under the operator's earlier account, `master` at f85fc58 of 2026-12-21, and 120ee29, the commit the UI audit read, is on it; found by the search of 2026-12-22.) Also: operator rules 5 and 6 say AgentHub is not rewritten into Devagotchi, while POA&M 84 carries its features into core | **Recommended:** push the clone as it is to a new private repository in the devagotchi organisation, before anything else reads it; making that repository is yours to approve, and nothing is pushed until you do. Carry features and screens, not code, into AgenticFF and the app, each commit naming the Go file it follows (as chat-space D15 does). Confirm this reading of rules 5 and 6 |
| D11 | Tags for every deployment ("clear tags") | **Proposed:** `edition` (self-hosted, hosted, managed, enterprise), `runs-on` (our servers, the client's, a named cloud), `customer`, `channel` (release, main, pinned), `placement` (shared cell, dedicated cell, instance); added to item 60 once you agree |
| D12 | Age: 18 or older, 16 on the free tier (ADR 0020) | Keep. **Proposed:** a free member under 18 who upgrades is asked to attest 18 first, because the paid tier's threshold is 18. 16 matches GDPR's default age of consent for online services; 18 matches who can contract |
| D13 | Terms, privacy and About us before the first stranger signs up | Pull 42 into M1, counsel reviewing the site's `terms.md` and `privacy.md`; add an About us page to the content domain (no item names it) |
| D14 | When devagotchi.com leaves `main` for `release` (ADR 0010) | Before the first paying customer (M6), with a staging copy on `main` (40), as ADR 0010 point 4 says |
| D15 | Operator rules, 2026-11-23, left open: is a collision with your instructions fixed on sight, or reported first? | Fixed on sight when the fix only brings a file in line with a decision you accepted (most of section 6's list); reported first when it changes code or a decision |
| D16 | AGENTS.md (2026-12-16): "No branch, PR or worktree unless the operator asks"; ADR 0009 (2026-12-21): parallel agents each in a worktree. Work has sat unpushed on branches for days | One worktree per parallel agent, and its work pushed to main the same day it is green; nothing waits unpushed. Fix AGENTS.md to say so |
| D17 | ADR 0007's M2 (tenancy to the private repository): when | A shrink-only baseline on `crate::tenancy` imports now (111), the move after M3, as ADR 0007 already defers M3 and M6 to the working alpha |

## 6. Ways of working

1. **At most two builds in flight**, each in its own worktree and pushed to main the day it is green
   (D16): one engine build and one UI build. The work in flight when this was written
   (`onboarding`, `observability`, the backend ADR drafts, this playback, and a UI correction for
   stories in CI and Home's phone layout) finishes through its gates and is not counted against
   M1's two-build limit; from M1 on, the limit holds.
2. **Nothing started outside the current milestone.** A failure found on the way is fixed when it
   blocks the milestone, else it becomes a POA&M item (POA&M rule 1).
3. **Each milestone ends with its demo.** You click through its script on devagotchi.com; the next
   milestone starts after your yes. An item closes only with its evidence: its tests in CI, the
   nightly green, and what you saw (POA&M rule 2).
4. **One home for each fact.** The POA&M is the order; an area's plan holds its detail; an ADR holds
   a decision, numbered once from the file on main at the moment it is committed (the two collisions
   in D7 and D9 came from numbers taken from memory). Every merge updates its POA&M row and its plan
   in the same commit, and at each demo the milestone's rows are read against main and corrected.
5. **Your words stay yours.** They are quoted with their date, never rewritten into another decision;
   what an agent infers is labelled recommended, proposed or target, with its reason, never passed
   off as your words, and stays labelled until you answer.
6. **Lessons learned, captured where they act.** Each demo ends with a short "What we learned" under
   its milestone in the POA&M: what you corrected, what broke, what changes. A lesson about how agents
   work becomes a bebop rule or a line in the area's pattern, never a note only an agent's memory
   holds; a lesson about the product becomes a POA&M item.
7. **Context kept small.** An agent reads AGENTS.md, then `.ai/README.md`, then the area card for its
   code, then its item's plan, and nothing in the archive unless pointed there (ADR 0009; ADR 0025
   point 8, accepted 2026-12-22, sets the whole order, the boundary's router and the domain's front door
   included). The
   plans still in `docs/` (about 18) move to their areas, and each hub domain gets its card, as their areas are
   next worked (organization audit findings 13 and 14).

### Collisions found while writing this

Reported under operator rule 3. The numbering and the POA&M's stale lines are corrected in the
commit that finalized this page (you, 2026-12-22: "make the corrections"); the rest wait on the
decision each names.

| Where | What it says | What holds |
|---|---|---|
| `deploy/SETUP.md` rule 4, step 7; docs/platform.md Bootstrap row; editions.md; commercial-launch 1.7 | the claim link lasts 24 hours; no built-in account | you, 2026-12-22: one hour; the built-in account returns (D2) |
| chat-space.md, Q1 and its decision log | Q1's answer "is recorded as ADR 0011" | ADR 0011 is the paths decision; **corrected**: Q1's answer becomes ADR 0026 (D7) |
| ADR 0012, the UI audit, ADRs 0013 to 0019 and 0024; ADRs 0021 to 0025 | batches A to D are items 111 to 114, the audit's others 115 to 128; the backend ADRs' items 0021-a to 0025-d | the POA&M's 111 to 114 are the organization audit's fixes; **corrected**: 115 to 148, added to the POA&M (D9) |
| POA&M items 31, 55, 76, 96, 97, 99, 100, 101, 105 | "branch ..., not pushed" | **corrected**, each naming its commit on main: b7cc321e, f68523ce, bbfa7ab4, 93b66261, 6a8f7ff4, 87413c6d to acf9519b, 0ea9c2c3, 693f9dac, db0272b5; each row stays open until you see it on the server |
| docs/platform.md's addresses table (`ops.` and the IP); platform-foundations' progress for 101 and the roles; cloud-edition's C15 line; operator-console's Staff and Roles and `ui-structure` lines | "branch ..., not pushed" | on main (the same commits); left for the commit that next works each area |
| docs/product.md, "Where it runs" | the phone is Android | you, 2026-12-22: "android for now", the iPhone later; **corrected** in docs/product.md and mobile-experience ("Which phone first"); POA&M 14 still asks for both at once (rec-b) |
| cloud-edition decision 3 | `hub.shippin.app` the second suffix | you, 2026-12-22: `.devagotchi.com` now, `shippin.to` later; **corrected** there, with the recommended `hub.` suffix as your choice |
| plugins G12 | the plugin keeps no state of its own until LiftOffDB is decided | you, 2026-12-19: a SQLite copy synced with the hosted space (POA&M 72); **corrected** there |
| AGENTS.md, Before work | no worktree unless asked | ADR 0009's parallel agents (D16) |
| operator rules 5 and 6 | AgentHub is not rewritten into Devagotchi | POA&M 84 carries its features into core (D10) |
| ADR 0007 | "enterprise chat" in the private repository | chat-space D1 puts the chat in core (D7) |

## Delivery

Written 2026-12-22 on branch `vision-playback` from `main` at `acf9519b`; the same day rebased onto
`01322f0d` (ADRs 0021 to 0025) and finalized: its inferences settled from the record, sections 3
and 5 read against the real ADRs 0021 to 0025, the numbers of every proposed item made unique (115
to 148) and added to the POA&M, the chat plan's ADR number and the POA&M's stale "not pushed" lines
corrected. Still proposed: it becomes active when you accept it, and no ADR here is accepted by it.
Later on 2026-12-22 (branch `plans-recovered`, from `d31541cc`): ADRs 0012 to 0019 and 0021 to 0025
shown as you accepted them (D4, D8 and D9 decided); the plans recovered that day linked from section 1
and the journeys, and those that change a milestone added to it as proposed items rec-a to rec-g
([plans recovered](../research/2026-12-22-plans-recovered.md)).
No code changed; no build or test run. Committed, not pushed.
**DELIVERY INCOMPLETE: NOT PUSHED**
