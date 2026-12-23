# Devagotchi: what is being built

> ALPHA = PRE-RELEASE. Read [.ai/README.md](../.ai/README.md) first. The stage is `alpha` in
> [.ai/project.json](../.ai/project.json). Nothing is in production: devagotchi.com is the server
> the work happens on, and it becomes production in place.

This page is the one description of the product: the operator's goals in his own words, with their
dates; devagotchi.com as the base camp; the editions; and every feature, by category, with its
status from evidence, the decision it follows and the [POA&M](../.ai/poam.md) row that delivers it.
Every other document agrees with it; where one says something different, this page holds and the
other is fixed. The statuses were read on 2026-12-23 from the code, the tests and CI at `main`
(f7f77d75 to 129d990d) and from [the independent audit of that day](../.ai/product/research/2026-12-23-independent-audit.md)
("audit V1" to "audit V14": what the audit ran itself, on its own machine or with read-only
requests to devagotchi.com). A status is
never a plan's own claim. Nothing here is claimed as seen by the operator on devagotchi.com unless
it says so.

## The goals, in the operator's words

Quoted as he wrote them, dated, each with the name the industry gives it. Where a goal is
delivered is in the features below and in [the POA&M](../.ai/poam.md)'s milestones.

### What it is

1. **The developer's hub on the web, built for working with AI.** "Devagotchi is a self-hosted hub
   on the web, built and tailored for AI development: a self-hosted, optimized public hub,
   accessible to any of your clients or servers"; "the hub has spokes": Desktop Commander's
   capabilities, secrets, the VPN and connectors, "so that Replit, Lovable, Bolt, Claude, Codex,
   Gemini, Grok, Cursor, VS Code or anything else can truly integrate" (2026-11-23,
   [operator rules](../.ai/operator-rules.md)).
2. **The central point for a solo builder.** Set up each tool and service once, not per project:
   "user starts a new project devagotchi prompts the user want new project under devagotchi?"
   (2026-11-18); "the doorway/entract for our lovable.dev/custom tailored AI devspace for vibe
   coders wanting to become context engineers" (2026-11-20).
3. **The Desktop Commander competitor, with the phone as the assistant.** "competing with desktop
   commander, pdf, the phone/browser window for approvals" (2026-12-16); "the phone as a true
   assistant, and give the user the abiltiy to naturally tune what triggers ... grant scopes that
   can include an experimental full access per project" (2026-12-19).
4. **The experience it must give** (2026-12-05): "fully UI driven properly having a rich visual
   experience but we employ the latest optimizations so it loads fast"; for people who are not
   developers, who take in how development works in small pieces beside the work; better than
   Desktop Commander, in Rust, with its users' biggest complaints answered; "as if they where lazy
   and running as admin but we have taken the time to author and provide that experience in a
   secure manner". The first customer is the person who builds with AI and does not write code:
   "we are targeting non technical users"; "non technical users are paying us to make this
   turnkey" (2026-12-22).

### devagotchi.com, the base camp

5. **devagotchi.com is the official base camp.** "devagotchi.com is the official base camp user
   stats staff manage it. UI and clear steps commercial where we take on all of the technical
   challenges" (2026-12-23). It "is going to deploy and represent my vm/commercial deployment for
   not just signed up users but also our clients that get custom deployments, and managed VMs on
   our servers or else where so we can have clear tags and then the site, the blog, about us,
   privacy ... mobile for the user and their hub and then the staff also should have the same
   luxury" (2026-12-22); "a strong vm dedicated to this as it will be our main homebase and have
   crosscutting links for the site, the admin panel, and then the actual saas dashboard that lets
   the user feel like they truly have a designated hub space" (2026-12-22). *A SaaS control plane
   and its tenants' spaces.*
6. **The server being worked on becomes production.** "I do not need preview ... i am working on
   the same server that will eventually become the production" (2026-12-19). *One environment,
   promoted in place* (ADR 0010).
7. **The hosted service is the priority.** "the solo founder is important but the commercially
   available hosted version is the priority" (2026-12-19).
8. **It provisions accounts on servers by region.** "our commercial build needs to actually
   provision accounts and be able to have them get made on assigned servers based on region"
   (2026-12-23); "the commercial cloud is authored so on demand/lazy provisioning so until they take
   advantage of vaultix, and the others it stays dormant" (2026-11-15). *Fleet, placement and
   provisioning jobs* (ADRs 0028 to 0033).
9. **Ready to claim means it serves other people.** "We want to not waste my time rushing to claim
   something ... because it never supported other users or ability to have our users signup or
   accept invite codes" (2026-12-22); and "enough as in i at least have clear RBAC/feature flag
   enforced UI for measurements, debugging, so we can optimize and make sure this is all faithfully
   getting built" (2026-12-23). *Sign-up and invites; an operations console with role- and
   flag-gated measurement and debugging.*
10. **Staff run it, and are customers too.** "if I am a staff member I should be able to view myself
    as a customer even"; the admin panel "via a link that appears only for those with the proper
    role(s)" (2026-12-10, 12-11); "grainular roles by major taxonomy" (2026-12-17). *RBAC.*
11. **User stats, from the service and from every self-managed install.** "I need to be able to get
    stats on deployed instances that are self-managaged" (2026-12-19); "a product that has RBAC
    enforced UI that I can have for measurements" (2026-12-19); "we then anonyous the user itself but
    collect their stats and metadata" (2026-12-22). *Product telemetry and pseudonymous analytics*
    (ADR 0027).
12. **Each customer gets a truly tailored hub,** "users get the experience of a truly tailored hub"
    (2026-12-19): *multi-tenant, pooled*, each customer a tenant kept apart by row-level security,
    with their space, their address and their settings; and "by the time i need to move them from
    maybe a shared postgres instance to their own dedicated vm or instance, their payment tier will
    align" (2026-12-19): *pool and silo tenancy* (ADR 0003).
13. **Honest and aligned.** "its not even representing the actual landing page at all nothing is
    honest anymore or aligned" (2026-12-19): the site says only what the product does, and the app
    looks like the site.
14. **A full management panel for growing the service.** "Once I claim the service I should have a
    full management panel SEO, everything for optimizing and growing devagotchi" (2026-12-19); "have
    the site be proper blog" (2026-12-21).
15. **Billing that is smart.** "billing should be smart and properly have UI that allows me to
    connect like any commercial app does now ... paypal, stripe" (2026-12-11); "subscriptions and
    then one off purchases and tiers" (2026-12-20); "allow custom early adopter offers/plans"
    (2026-12-22); "premium users get to pick their own .devagotchi.com and eventually .shippin.to"
    and "paid premium self-branding" (2026-12-22).

### The editions

16. **Three ways to get it.** "We provide github that allows them to host their own as a founder we
    then also offer managed/consulting deployments and then we have the commercial cloud"
    (2026-11-15). *Open core*: the self-managed release, more limited, "the solo/founder where they
    get postgres and optional clickhouse ... then we have the commercial built version"
    (2026-12-19); solo founders may "contact an expert or manage their own instance" (2026-12-19);
    and later "a white label service potentially for enterprise where they order it from us to setup
    for their infrastructure" (2026-12-20).
17. **Each service its own, wrapped by the suite.** "every service will run an individual service
    that can gets wrapped and offered as part of their suite"; "we have app.devagotchi.com shippin is
    powering devagotchi" (2026-12-10); "I want devagotchi to be devagotchi by itself ... and also
    working with nomen" (2026-12-07, capitals lowered).

### The person's AIs, machines and phone

18. **The plugin keeps a local copy that syncs.** "we have the plugin have sqlite to synchronize
    with their account space we host for them" (2026-12-19). *Local-first sync, server
    authoritative* (ADR 0002).
19. **Always reachable, and every machine a place to work.** "always available via wan where we can
    remind them to enable their phone devagotchi app"; "those systems run installs to setup those
    instances properly as devspaces"; "conversations with other instances of itself running on
    different machines" (2026-12-19).
20. **The phone, tailored for staff and for customers.** "the phone should have tailored mobile
    experiences for staff and users" (2026-12-19); "android for now" (2026-12-22).
21. **AgenticFF is AgentHub,** "agenthub and agenticFF where the same thing" (2026-12-19): one
    product, the board and the factory flow, its own crate, pulled into Devagotchi.

### How it is built

22. **One clean structure.** "A code structure that can be mind-mapped. No shortcuts. No
    compatibility for no reason just to have it run" (2026-11-23); "the architecture should be
    organized taxonomy links standardized naming self describing ... boring and predictable taxonomy
    aligned and nested and grouped" (2026-12-23). *ADRs 0021 to 0025; the taxonomy of `.ai/`.*

## devagotchi.com, the base camp

devagotchi.com is one hub, run by the operator, serving four parts at their paths on every name the
server answers to (ADR 0011):

- **The site** (`/`): the landing, the blog, guides, help, changelog, pricing and the legal pages,
  written and published from Cloud Admin; white-label, from the site directory.
- **Cloud Admin** (`/ops`): where the operator and staff run the service: the setup guide after the
  claim, sign-ups and invites, customers, staff and roles, plans and revenue, user stats and
  installs, measurements and debugging, the providers, the fleet of servers and customers' hubs,
  updates; each screen gated by a role, a flag and the plan (ADR 0027, ADR 0033).
- **Each customer's space** (`/app`, and `<name>.hub.<domain>`): their Home, machines, AI apps,
  approvals, board and settings, apart from every other customer's; the operator and staff have one
  too.
- **The AI address** (`/mcp`) and the typed API (`/api`), through which a customer's AIs and the
  plugins reach their space.

The commercial edition takes on the technical challenges for the person: every step is a screen
with plain words and clear steps, the AI installs and the person approves, the domain's records are
set through the provider the person connects, and nothing asks for a shell. Customers' hubs are made
on the operator's servers, in the region the customer's account is placed in, by jobs that resume
and never by hand ([ADRs 0028 to 0033](../.ai/deployment/decisions/README.md)).

Where it stands (2026-12-23, audit V1, V2, V4): live, its build two commits behind main, unclaimed,
sign-ups invite only; the claim, the master account and invites proven in a browser locally; no
customer space yet served there with a public certificate; its bare IP refusing TLS; mail not
configured there. What remains before the operator claims it is [the POA&M](../.ai/poam.md)'s
milestone M1.

## The editions

1. **The self-hosted edition (solo / founder)**, released on GitHub: one owner and the people they
   add, on their own server, with Postgres (ClickHouse optional). One environment is not one
   account (2026-11-20): local users belong to it; other customers' tenancy does not.
2. **Managed deployments**: the same release, run by us for a client on our servers or theirs,
   tagged and kept from Cloud Admin (ADR 0032).
3. **The hosted service, devagotchi.com**: every customer a tenant, free and paid tiers, the premium
   ones with a name the customer picks and self-branding; a dedicated place as a paid option once a
   customer outgrows the shared one, the address unchanged (ADR 0003, ADR 0029). Powered by Shippin
   and built by wiredFRONT LLC and AngryVibes LLC; its own code is in the commercial repository
   (ADR 0007).
4. **Enterprise white label**, later: ordered on devagotchi.com and set up on the client's
   infrastructure under their brand.

The line between core and the hosted edition's code is [editions](../.ai/commercial/plans/editions.md).

## Where it runs

| Part | Platforms |
|---|---|
| The hub | Linux only, x86_64 and arm64 |
| Machines (the broker and its link to the hub) | Windows, Linux and macOS, x86_64 and arm64 |
| The phone | Android now; iPhone later, installed from the Home Screen (the operator, 2026-12-22: "android for now") |

## Repositories

| Repository | What it holds |
|---|---|
| `devagotchi/devagotchi` (this one, public) | The hub, the broker, the link, the local MCP adapter, the app and the phone app, the plugins, the documents |
| `devagotchi/agenthub` | AgenticFF, as the `agenticff` submodule, with its own migration history |
| `devagotchi/devagotchi-cloud` (private) | The hosted edition: the control plane, the fleet, placement and provisioning, billing, its image; it carries this repository as its core |

## Licence and stage

- **Licence:** FSL-1.1-ALv2 ([LICENSE](../LICENSE)). Each version becomes Apache-2.0 on the second
  anniversary of its release.
- **Stage:** alpha, which means pre-release ([.ai/README.md](../.ai/README.md)).

## Every feature, by category

Each row: what it is in plain words; its status (**built**: a test or a CI job proves it, named;
**partly**: what exists, with its proof, and what is missing; **not built**: no code); the decision
it follows (ADR numbers, [all of them](../.ai/README.md)); and its [POA&M](../.ai/poam.md) rows. CI
runs `core` and `hub (postgres)` on every pull request and push to `main`; `e2e`, `hub (compose)`,
`hub (deploy scripts)` and `host-install` run nightly and by hand; `ui` on every push that touches
`ui/`. Test names are `file::function`, hub paths from `engine/hub/src/`. The categories are those of
[the taxonomy](../.ai/taxonomy.toml): each category's card in `.ai/<category>/README.md` lists its
plans and decisions.

### Product

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| devagotchi.com as the base camp | The one official place: the site, the operator's panel (Cloud Admin) where staff manage the service and see user stats, and each customer's own space | partly: the site, Cloud Admin and customer spaces run from one hub (`tests/m1_journey_browser.py` walks claim, own space, AI connect, invite, second person: PASS locally on a bare hub over plain HTTP, audit V4; through the stack's Caddy in CI `hub (compose)` only with Caddy's own local CA, 10 commits before f7f77d75); devagotchi.com is live but unclaimed, its claim open, invite only, its build two commits behind main (audit V1); no customer space has been served there with a public certificate (audit V4) | 0007, 0010, 0011, 0020 | 05, 57, 79, 87, 193, 197, 152, 183 |
| One core, two releases | The same code builds the self-hosted release and the hosted service | built: the commercial image builds from core's image (`.github/workflows/image.yml`, its hosted job; the commercial repository follows each core release) | 0007 | none |
| Self-hosted edition (solo / founder) | One owner and the people they add, on their own server, from the GitHub release | partly: install line and claim proven (`tests/first_connect.py`, CI e2e "The solo journey", nightly; `tests/deploy_scripts.sh`); no release tag yet (the operator, 2026-12-07: not "until we have a true baseline"); ClickHouse always installed (66) | 0007 | 03, 22, 23, 66 |
| "We take on the technical challenges" for the customer | Every step a person needs is a screen with plain words and clear steps, never a shell | partly: the setup guide on Cloud Admin › Overview › Setup ("4 of 7 ready"), DNS fixes streamed step by step (`dns/tests/fix.rs::a_fix_sets_only_the_service_s_hosts_and_says_what_a_failure_left`); most settings still have no screen (08) and the guide's steps are not checked by the hub (06, 78) | 0027 | 06, 08, 78 |
| Managed deployments | The same release run by us for a client, on our servers or theirs | not built: set up by hand | 0003, 0032 | 60, 176, 177 |
| Enterprise white label | An enterprise orders a hub set up on its own infrastructure, under its own brand | not built | 0007 | 90, 92, 45 |
| Talk to an expert / manage my instance | A solo founder asks devagotchi.com for help or hands their hub to a managed service from their own app | not built | none | 59 |
| Stats from self-hosted installs | Each self-hosted install sends one anonymous report a day, and devagotchi.com shows installs, versions and activity | partly: sending, receiving and the screen are built (`ops/telemetry/tests/report.rs`, `receive.rs`, `installs.rs::installs_are_counted_by_their_id_with_their_latest_report`, `install_id.rs::the_id_is_the_same_on_every_report_until_its_owner_replaces_it`; Cloud Admin › Installation › Installs renders, audit V8); but every self-managed install's default report address is `app.devagotchi.com`, which answers "No hub at this address", so no report can arrive at devagotchi.com unless each install overrides it (audit V8) | 0027 | 62, 192 |
| The experience bar | UI-driven, rich and fast, for people who do not code, better than Desktop Commander, easy as admin and safe | partly: checked feature by feature below; no page-load budget (124) | 0012 to 0019 | 68, 69, 124 |
| The chat space | Each customer's people and their AIs, frontier and local, talking in channels | not built (plan proposed: chat-space) | 0026 (not written) | 102 |
| The suite around the service | Lazy provisioning of Vaultix and the suite's other apps on first use, the shippin.ai devspace, free tiers as starters | not built | 0006, 0029 | 214 |
| Honest product claims | The site and every document say only what the product does | partly: the landing marks what is planned (`site/web/tests/landing.rs::what_is_planned_says_it_is_coming`); but the live landing promises sign-up "for free with Google, GitHub or your email" and an account made "the moment it connects", while the live hub is invite only with an email-and-password sign-in, and its illustration shows `app.devagotchi.com`, which answers "No hub at this address" (audit V1) | none | 65 |

### Site

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| Landing page | The public front page of devagotchi.com | built: `site/web/tests/landing.rs::a_claimed_hub_shows_the_whole_product_page`, `::a_hosted_hub_gets_people_started_and_never_offers_a_claim` | 0011 | 65 |
| Landing that tells the truth and looks like the app | Every claim true or marked coming; the app takes the landing's look | partly: see "Honest product claims" (audit V1); the look is not shared | none | 65 |
| The landing's interactive series | The old video turned into steps a visitor clicks through, or that move on by themselves every few seconds | not built (commercial-launch 7.1; the operator, 2026-11-16) | none | 200 |
| Pricing page with the tiers | The plans, free and paid, shown to visitors | not built as its own page (commercial-launch 7.1; cloud-edition decision 6) | none | 200 |
| Blog, guides, how-tos, videos, help, changelog | Posts and articles written and published from Cloud Admin, built for search | built: `content/tests/pages.rs::a_post_is_served_with_its_card_and_its_blog_posting`, `::a_how_to_is_served_with_its_steps_and_each_step_s_part_of_the_video`, `content/tests/feed.rs::the_feed_carries_what_is_served_newest_first_and_no_draft`; Cloud Admin › Content; `/blog`, `/guides`, `/help` and `/changelog` answer on devagotchi.com (audit V1); not yet seen by the operator | none | 99 |
| Search basics | Titles, descriptions, sitemap, robots, llms.txt, structured data | built: `content/tests/feed.rs::the_sitemap_lists_each_section_and_item_served_with_the_day_it_changed`, `site/web/tests/discovery.rs`; Search Console and a page-load budget not done (commercial-launch 7.2) | none | 71, 124 |
| Growth console | Each page's search title, description and share image, the landing's words, and the funnel from visit to first AI app, edited and seen from Cloud Admin | not built | none | 71 |
| First-party visit counts | Visits counted by the hub itself, no outside tracker | built: `ops/analytics/tests.rs::a_visit_keeps_the_page_the_links_utm_the_referring_host_and_the_device_only`, `::opted_out_robots_and_anything_but_a_public_page_are_never_counted`; `tests/analytics_browser.py` (e2e, nightly) | 0027 | none |
| Terms and privacy linked from sign-up | Legal pages published and linked where people sign up | partly: default `terms.md` and `privacy.md` in the site's content; not linked from sign-up; counsel not yet | none | 42 |
| About us | A page that says who runs the service | not built (playback D13) | none | 198 |
| White-label site directory | Another company's site (words, look, legal) served instead of ours | built: `site/tests/directory.rs`, the neutral fixture `tests/fixtures/neutral-site/`, `knowledge/tests/content.rs::the_built_in_entries_name_no_brand_so_a_white_labelled_site_shows_none` | none | 92, 219 |
| The site's network offers | The site offers its network's free offerings, linked to Nomen on a yes | built: `offers/tests.rs::on_by_default_offered_once_and_a_yes_is_kept_in_the_users_own_words`, `::with_provisioning_a_yes_links_the_account_on_nomen_with_no_click` | 0006 | none |
| How-to videos rendered from a guide | A how-to's steps turned into a video | partly: `apps/turnkey-video/render-how-to.sh` and its `HowTo` composition; no test found | none | 99 |
| Help centre and support tickets | A help centre, a contact form that opens a ticket on the operator's board, the dock answering from the docs | partly: help articles are content items (`content/tests/pages.rs::a_video_a_changelog_entry_and_a_help_article_carry_their_own_data`); no contact form, no tickets (commercial-launch 9.6) | none | 205 |
| Status page | A status page with each service's health and its incidents | not built | none | 38 |

### Deployment

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| Install by an AI from the runbook | Any AI given the repository asks the operator for each input and installs the server, showing each command first | partly: `deploy/SETUP.md`, `deploy/setup.json`; `tests/deploy_scripts.sh` (CI `hub (deploy scripts)`, nightly); needs `--domain` | none | 02, 03 |
| One install line with a domain | `install.sh` brings up the hub, Postgres, Caddy, the update timer and backups | built: `tests/deploy_scripts.sh`; CI `hub (compose)` "Bring the stack up" and "Check it as a user would" (`deploy/compose/check.sh`), nightly | none | none |
| Install with no domain, on the IP | The server answers on its IP with a certificate before it has a name | partly: every part answers under its path on the IP (`hosts/tests/paths.rs::any_name_with_any_ending_or_an_address_is_a_name_on_the_list`); on the live server the bare IP fails the TLS handshake because the hub's own `/tls/ask` answers no for it, so its address is not on the server's list of names (audit V2: FAIL); `install.sh` still refuses without `--domain` | 0011 | 03, 108 |
| The product's own server command | `devagotchi server status`, `logs`, `update`, `backup`, `claim-link`, `owner` on the host | not built: no `server` verbs in `runtime/devagotchi` or `engine/hub/src/cli` | none | 02 |
| VM made from cloud-init | The provider's user data installs the hub and leaves the setup link | not built: no `deploy/cloud-init.yaml` | none | 19 |
| Hardened at install | Only 22, 80 and 443 open, security updates on, a warning when SSH takes passwords | not built | none | 20 |
| Backups off the server and a restore done | Nightly backups copied away, and a timed restore | partly: `deploy/compose/backup.sh` on a timer; no copy off the server, no restore ever done | none | 21 |
| Uninstall | Remove what was installed, keep the data unless told | not built | none | 22 |
| Postgres 18 to 19 upgrade | An older install moves to the one Postgres version | not built for installed stacks (tests and CI are on 19) | none | 23 |
| Commercial image on arm64 | The hosted image for arm64 servers too | not built (x86_64 only) | none | 24 |
| ClickHouse optional | A self-hosted install without ClickHouse | not built: always installed | 0001 | 66 |
| Release channels and updates by themselves | Every hub follows release, main or a pinned version and updates by digest; machines follow their hub | built: `deploy/compose/update.sh`, `install.sh --channel/--tag/--track` (`tests/deploy_scripts.sh`); `tests/machine_update_probe.py` (e2e, nightly) | 0010 | none |
| Updates steered from Cloud Admin | Channel, pause, update now, roll back, back up, history, a rollback alert | partly: Settings › Updates; `updates/tests/answer.rs::a_full_report_shows_the_channel_what_runs_what_is_newer_and_the_history`, `updates/tests/changes.rs::the_channel_and_each_act_are_merged_into_the_wish_and_audited`, `updates/tests/alerts.rs::a_rollback_is_raised_once_to_the_people_who_run_the_hub_and_not_again_after_a_restart`; the live report waits on the claim; no restore proven | 0010 | 93 |
| Every push on the server within 30 minutes | A merge to core reaches devagotchi.com by itself | partly: the release, the commercial repository following it, its image and the server's pull are built; the live build was two commits behind main while f7f77d75's release still built its macOS archives (audit V1); the image waits for the macOS builds (being built on `image-without-mac`); the commercial repository's follow job is throttled until its token is saved | 0010 | 04, 05 |
| Staging copy | A copy of the hosted service that gets each build first | not built | 0010 | 40 |
| Every part on every name and the IP | Site, app, sign-in, AI address, API and Cloud Admin each under its path on any name the server answers to | built: `hosts/tests/paths.rs::every_part_has_its_path_on_every_name`, `hosts/tests/proof.rs::cloud_admin_is_sent_to_its_own_name_only_once_that_name_is_proven` | 0011 | 55, 56 |
| Hosts answer their own part at `/` | `app.` the customer's Home, `auth.` sign-in, `mcp.` and `api.` a page saying what they are | partly: `hosts/tests/paths.rs::a_name_given_a_part_serves_it_at_its_root`; not seen live | 0011 | 56 |
| The service's DNS through its provider | The hub reads and sets the service's own records at Cloudflare (or seven others) | partly: `dns/tests/conformance.rs::each_adapter_creates_what_is_missing_updates_in_place_and_leaves_replacements` (eight adapters, stand-ins only); Settings › DNS; never run against a real vendor; devagotchi.com's records not set through it | 0011 | 96, 101 |
| Each customer's space at its own name | `<name>.hub.<domain>` answers over TLS, and an AI connects there | partly: `tenancy/hosts/tests/routing.rs::a_tenant_has_an_address_and_only_its_own_credentials_work_there`, `dns/tests/spaces.rs::every_adapter_sets_and_reads_the_wildcard_under_a_suffix`, `tests/m1_journey_browser.py` step 3b through Caddy with its own local CA on `*.hub.localhost` (CI `hub (compose)`, nightly, last at 9b1995ca); on the live server `hub.devagotchi.com` and a space's name fail the TLS handshake; never served with a public certificate (audit V4) | 0011 | 193 |
| Accounts provisioned onto assigned servers by region | The operator enters regions and servers; each customer's account is placed in a region and made on an assigned server, by a job that can resume, with nothing running until it is used and the address kept when it moves | not built (the operator, 2026-12-23: "our commercial build needs to actually provision accounts and be able to have them get made on assigned servers based on region") | 0028, 0029, 0031, 0003 | 152, 153, 155, 158, 159, 169, 170, 171, 173, 63, 67 |
| One front door for every address | The edge sends each customer's address to the server that holds it; a move changes no address | not built | 0030, 0011 | 163, 164, 165, 166, 167, 168 |
| The fleet in Cloud Admin | Every server and customer hub listed with its health, version and claim, each screen gated by role, flag and plan | not built | 0033, 0028, 0027 | 183, 184, 186, 187, 189, 154 |
| A client's own hub, made and kept from Cloud Admin | A client's hub made by the same job and runbook, tagged, listed, updated from Cloud Admin | not built: nothing in core or in the commercial repository provisions, lists, tags or manages a client's hub; standing one up is a person running `install.sh` or `hub-up.sh` by hand (audit V12: FAIL) | 0032 | 176, 177, 178, 179, 180, 181, 182, 60, 90 |
| Deployment tags | Every deployment tagged: edition, where it runs, customer, channel, placement | not built (playback D11 proposes the tags) | 0032 | 176 |
| The home base VM | devagotchi.com on a dedicated, sized VM, its setup kept in a repository | not built (playback D3; commercial-launch 8.4: the commercial server's setup is undocumented) | none | 197, 19 |
| Other installers | Linux machine and hub installer, Proxmox container, Windows and macOS machine installers | built: CI `host-install` (nightly, its "macOS installer" step), CI e2e "Windows installer (PowerShell 7 / 5.1)" (nightly), `tests/proxmox_hub_up.py` | none | none |
| The devspace | One Linux tenant that holds a project, reachable from any device | partly: `deploy/devspace/README.md`; no test found | none | 74 |

### Ops

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| Cloud Admin, the operations panel | The operator's and staff's screens for running the service, at `/ops` on every name | built: `tenancy/console/tests/endpoints.rs::the_operator_runs_the_service_from_the_console_and_staff_only_see_it`, `hosts/tests/sessions.rs::the_panel_reads_its_own_session_and_never_the_customer_one`, `tests/operator_browser.py` (e2e, nightly) | 0011, 0027 | 55 |
| The setup guide after the claim | Cloud Admin opens on steps: name and brand, domain, mail, sign-in methods, staff, plans, legal, sign-ups | partly: Overview › Setup; its steps are not checked by the hub | 0020 | 06, 78, 87 |
| Service health | The hub, Postgres, machines online, the running build, the last release | partly: Overview › Service; `tests/live_check.py` checks the live hub hourly from outside (`.github/workflows/live.yml`); latency, errors and traces in Cloud Admin being built (`ops-measure`) | 0027 | 38 |
| Measurements and debugging in Cloud Admin | Health, latency, errors, tool calls, queries, one request's trace and its logs, diagnostic levels and flags, each screen gated by roles and flags (the operator, 2026-12-23: "clear RBAC/feature flag enforced UI for measurements, debugging, so we can optimize and make sure this is all faithfully getting built") | partly: Ops › Calls (each call's hops) and Ops › Tokens (`ops/tests/tokens_http.rs::a_signed_in_person_sees_what_their_own_calls_cost_and_never_anothers`); the measurement envelope (`ops/observe/tests/envelope.rs::every_emitted_record_carries_the_envelope_and_validates_against_its_schemas`); traces, errors, levels, per-minute measurements and export being built on `ops-measure`; not on main | 0027 | 36, 37, 110, 190, 191 |
| Diagnostics export | One step exports a person's calls with their hops, secrets redacted | built: `ops/diagnostics/tests.rs::an_export_holds_the_person_s_calls_with_their_hops_and_redacts_a_planted_secret` | none | none |
| Diagnostic levels per account, for a time | Advanced logging switched on for one account until a time | partly: being built on `ops-measure` | 0027 | 39 |
| Database queries measured | Slow and frequent queries shown in Cloud Admin | not built on main | 0027 | 190 |
| Logs found by their request | A request's log lines found from its trace | not built on main: the hub's log lines are JSON with a request id and nothing secret in them, but a whole drive (claim, four sign-ups, invites, rule and flag changes) wrote only nine lines, none for sign-ups, invites or changes (audit V8); identity and tenancy still print raw lines (149) | 0027 | 191, 194, 149 |
| Feature flags | Whether something is on, per account, plan or edition, audited | built: `flags/tests/evaluate.rs::each_flag_turned_on_for_one_account_is_on_for_that_account_alone`, `flags/tests/store.rs::a_change_is_in_force_at_once_on_the_chain_and_heard_by_every_hub_process`, `authz/tests/proof.rs::with_its_flag_off_a_flagged_endpoint_refuses_whoever_may_call_it_and_only_them`; five flags; turning `analytics.dashboards` off refused its endpoint and took Activity out of Cloud Admin's menu (audit V7); the live build predates the session's `flags` field, so the live UI hides nothing by flag yet (audit V7) | 0027 | 39 |
| Settings › Flags screen | Staff see and change flags from Cloud Admin | partly: no screen on main lists or changes a flag (audit V7); being built on `flags-activity`; `flags/tests/api.rs::staff_read_the_flags_and_only_settings_manage_changes_one` on main | 0027 | 39 |
| User stats (Insights) | Sign-ups, visits, active people, usage per plan, AI apps, shown to staff | partly: Insights › Overview, `tests/analytics_browser.py` (nightly), `tenancy/operator/tests/usage.rs::the_answer_sums_by_group_tenant_and_tool_over_the_range`; no previous-period values or per-day series; an Activity view being built on `flags-activity` | 0027 | 110 |
| Measurements gated by permission | Each measurement screen and its endpoint checks a permission, in Rust and in Postgres | partly: in Rust (`tenancy/console/tests/permissions.rs::billing_sees_and_changes_what_its_permissions_allow_and_nothing_else`); a customer is refused Cloud Admin and its endpoints (audit V6: PASS); not in row-level security, and the compiler reports `authz::store::can_in_postgres` as never used (audit V6) | 0027 | 31, 64 |
| Audit log | Every act on a hash chain; an audit view to filter and export | partly: the chain (`ops/audit/details/tests.rs`); no audit screen | none | 77 |
| Providers | The service's own accounts at DNS, mail, SMS, sign-in, payments and telemetry, connected and checked | partly: `providers/tests/accounts.rs::a_provider_s_account_is_kept_only_when_it_accepts_the_credentials`; Settings › Providers; only DNS uses its provider (mail's half on a branch) | none | 07, 101 |
| Every setting on a screen | Sign-in providers, mail, ClickHouse, Vaultix, signal sinks and the rest in Cloud Admin, with a count that only falls | partly: 12 live settings on Settings › Service (`settings/tests/api.rs::the_app_reads_and_saves_the_hubs_settings_by_the_same_rules_as_its_admin_page`); the rest on `/admin` or nowhere | 0022 | 08, 53 |
| Mail that arrives | SPF, DKIM and DMARC shown and checked; a mail-tester score | partly: a mail server saved and proven (`settings/web/tests/mail.rs::a_mail_server_saved_on_the_page_is_checked_sealed_and_sends_at_once`); no SPF, DKIM, DMARC | none | 10 |
| Feedback | A person tells the hub's owner what went wrong, from a page or their AI | built: `feedback/tests.rs::the_page_and_the_tool_give_a_person_their_own_draft_and_send_nothing` | none | none |
| Traces and metrics to a backend | OpenTelemetry from the hub to the backend the operator connects | partly: being built on `ops-measure` (in the hub's own Postgres first) | none | 36 |
| Errors collected | Errors grouped with their traces, browser errors too | partly: being built on `ops-measure` | none | 37 |
| Alerts to the operator's phone | A test outage reaches the phone | partly: a rollback alert is raised to the people who run the hub (`updates/tests/alerts.rs`); no outage alerts, no service level objectives | none | 38 |
| Real people's speed | Web vitals from real visits, by page | not built | 0018 | 70 |
| Controls counted | Each control a person uses counted, first-party | not built | 0027 | 150 |
| Agents' sessions and instruction files measured | Ops › Agents (a session of parallel agents) and Ops › Instructions (every instruction file, measured) | not built | 0025 | 89 |
| The operator's AI reads usage | An MCP tool for the service's usage | not built | none | 91 |
| Postgres in Cloud Admin (DataMaestro) | The database's version, size, health and backups from a screen, keys never sent to the browser | not built (rec-f; commercial-launch 2.3) | 0023 | 211 |
| Support consent into a space | Staff see a customer's space only with consent, for a time, audited | not built | 0027 | 33 |

### Identity

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| The claim link | A one-hour, single-use link the installing AI pastes to the owner | built: `identity/accounts/claim/tests.rs::the_code_lives_one_hour_and_claims_the_hub_once`, `::only_the_newest_unexpired_code_works`, `tests/claim_browser.py` (e2e, nightly; PASS locally, 11 checks, audit V3); not yet used to claim devagotchi.com, whose claim is open (audit V1) | 0020 | 86, 109 |
| A fresh claim link by email | An owner whose link lapsed gets a new one by email, never a shell | partly: being built on `claim-by-email` (ADR 0020 amended 2026-12-23) | 0020 | 87 |
| The built-in account | The claim sets the built-in account's password; it is reset only from the server | built: `identity/accounts/builtin/tests.rs::the_claim_makes_the_built_in_account_once_and_spends_the_code`, `::its_password_is_reset_from_the_server_and_its_sessions_end` | 0020 | 87 |
| The master account | Username and email (either signs in), first and last name, an age attestation | built: `identity/onboarding/tests/claim.rs::the_claim_sets_the_built_in_password_then_the_master_account_signs_in_both_ways`, `identity/onboarding/tests/sign_up.rs::a_person_signs_up_with_every_field_and_the_age_their_plan_asks`; the age kept as an attestation, its threshold and when, with no date of birth anywhere in the schema (audit V3: PASS locally) | 0020 | 87 |
| Who may sign up | Nobody, invite only, a waiting list or open: one rule every page reads | partly: `identity/onboarding/tests/admission.rs::every_page_offers_a_sign_up_only_as_the_engine_takes_it`, `::a_hub_that_takes_no_strangers_offers_no_sign_up_anywhere`; Cloud Admin changes three of the four rules and the pages follow each, but "Nobody" is not in the screen, and set through the API it shows a raw `none` badge with no choice selected (audit V5) | 0020, 0027 | 77, 87 |
| Invite codes | Codes the operator makes in Cloud Admin, single or multi use, with an expiry | built: `identity/onboarding/tests/sign_up.rs::an_invite_from_cloud_admin_lets_one_person_in_while_sign_ups_are_closed`; single and multi-use invites with a plan and an early-adopter grant made in the screen and used, a reused single one refused (audit V5); "multi use" is unlimited until expiry, no number of uses | 0020 | 87 |
| Waiting list | New people wait until let in | partly: `tenancy/access/tests/waiting.rs::a_new_tenant_waits_in_early_access_and_is_let_in_when_sign_up_opens`; a stranger asks, waits and is let in from Sign-ups › Waiting, but the list and the customers list show only a space id, never the person's name or email (audit V5) | 0020 | 77 |
| Sign-ups managed end to end | Admit, decline, invite, and where each came from | partly: invites and the waiting list (audit V5); decline, the source and who each person is not shown | 0020 | 77 |
| Email verification at sign-up | A new account proves its email | not built | 0020 | 87 |
| Password reset by email | A single-use link for 30 minutes; every session ended | built: `identity/onboarding/tests/reset.rs::a_link_mailed_to_the_address_sets_a_new_password_once_and_ends_every_session`; it cannot work on devagotchi.com today: its `/healthz` says mail is not configured (audit V1) | 0020 | 07, 10 |
| Passkeys | Sign in with a passkey, added from the account page | built: `tests/passkey_browser.py` (e2e, nightly); the identity passkey tests | 0011 | none |
| Sign-in providers | Google, GitHub, any OIDC provider and Shippin (Nomen) as buttons | partly: tested against stand-ins (`identity/tests/providers.rs` with a GitHub stand-in; `identity/web/tests/shippin.rs`; `tests/nomen_probe.py` against a fake Nomen); the live sign-in page offers only email and password (audit V1) | 0006 | 07 |
| Linking a sign-in method later | Someone who signed up with a password and later uses Google is offered to link the two | not built (the operator, 2026-12-22: "if they choose username and password first and then google auth later it just offers to link them") | 0006 | 199 |
| The same login on the suite's other apps | After setup, the app offers to make the same login on Shippin's other products | partly: the offer and its answer are kept (`identity/onboarding/tests/propagation.rs::with_an_issuer_a_complete_account_is_offered_once_and_its_yes_is_kept`); nothing sent to Nomen | 0006 | 87 |
| The hub's OAuth server for AI apps | AI apps register, the person consents in the browser, the app gets tokens | built: `tests/clients_oauth.py` (e2e "AI clients connect (MCP SDK, Codex)", nightly), `tests/m1_journey_browser.py` step 3 | 0011, 0024 | none |
| Sign-in from the command line | `devagotchi login` shows a code and waits for the browser | built: `login/tests/mod.rs::login_shows_the_code_waits_and_lands_the_account_owner_only`, `tests/device_login_browser.py` (e2e, nightly) | none | none |
| Sessions and the security page | Where a person is signed in, ending any of it, changing the password | partly: `identity/security/tests.rs::the_person_sees_where_they_are_signed_in_and_ends_any_of_it`, `::a_password_change_asks_for_the_current_one_unless_just_signed_in_and_ends_the_rest`; no screen in the app | none | 52 |
| One session per name | A session works only on the name it was opened on | built: `hosts/tests/sessions.rs::a_session_is_good_on_the_name_it_was_opened_on_alone` | 0011 | none |
| Roles and permissions | Five built-in roles and the service's own, every endpoint's decision a reviewed row, checked in Rust and Postgres | partly: `authz/tests/proof.rs::the_hub_answers_every_endpoint_as_the_matrix_says_for_every_caller`, `::postgres_answers_as_the_matrix_for_every_caller_and_permission` (pass in CI, audit V6); the matrix covers the 114 typed endpoints only, while about 234 more route paths (server-drawn pages, the older JSON API, sign-in) decide access in their own handlers (audit V6); row-level security by permission on the measurement tables not built | 0027 | 31 |
| Staff and Roles screens | Make, change and delete roles; give a role until a day | built: `authz/tests/screens.rs::a_role_of_the_services_own_is_made_used_kept_while_held_changed_and_deleted`, `::nobody_gives_takes_or_makes_a_role_past_their_own_permissions`; not yet looked at by the operator | 0027 | 76 |
| Staff are customers too | Every staff member has a space of their own, and Cloud Admin is a link their role shows | built: `authz/tests/screens.rs::a_role_given_until_a_time_stops_then_and_a_staff_member_keeps_their_own_space`; `tests/m1_journey_browser.py` step 2 | 0027 | 79 |
| A fresh passkey for privileged acts | Step-up before root steps, unsandboxed grants and operator acts | not built | none | 32 |
| Authenticator app and recovery codes | A second factor other than a passkey | not built | none | 34 |
| Staff on hardware passkeys | Staff accounts require hardware-bound passkeys | not built | none | 35 |
| Single sign-on and directory sync | An organisation brings its own sign-in (OIDC, SAML) and directory (SCIM) | not built | none | 48 |
| API keys | Keys with scopes for a program, after the OAuth handshake | built: the archived plan api-keys done 2026-12-04; tests not traced by name here | none | none |
| A guest account moved into yours | An AI-made guest account folded into the person's own | built: the archived plan connect-scopes-and-guest-merge done 2026-12-03; the `/account/move-guest` page; tests not traced by name here | none | none |

### Commercial

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| Customers kept apart | Each customer a tenant in the shared Postgres, their rows kept apart by row-level security | built: `tenancy/tests/schema.rs`, `tenancy/access/tests/plans.rs::on_postgres_a_tenants_access_is_its_own_and_the_operators_list_names_tenants_only`, `events/tests/stream.rs::each_account_reads_its_own_events_as_facts_with_who_acted_and_never_anothers` | 0003, 0023 | none |
| Plans and limits | Plans with limits checked by key, edited in Revenue › Plans | built: `tenancy/access/tests/plans.rs::a_plan_holds_a_tenant_to_its_ai_apps_and_a_lost_plan_reads_as_the_default`; Revenue › Plans | 0027 | none |
| Friends and family on a paid plan | Comped plans with their usage tracked | built: the archived plan comped-plans-and-usage done 2026-12-09; `tenancy/operator/tests/usage.rs` | none | none |
| A free random address | Each free space gets a friendly random name | built: `tenancy/hosts/tests/routing.rs::a_label_is_one_namespace_and_tenants_without_an_address_get_one`, `tenancy/hosts/tests/usernames.rs::a_random_name_never_holds_a_blocked_word` | 0011 | none |
| Premium tiers: a chosen name and self-branding | A paying customer picks `<name>.hub.<domain>` and brands their hub | partly: chosen names behind the plan limit `usernames` (`tenancy/hosts/tests/usernames.rs::the_address_page_takes_a_username_where_the_plan_gives_one`); the suffix on devagotchi.com, its Public Suffix List entry and branding not built (rec-a) | 0027 | 202 |
| A customer's own domain | A paid customer puts their own domain, on their own Cloudflare, on their space | partly: `tenancy/address/tests/domains.rs::a_domain_goes_live_only_when_both_records_check_out`, `tenancy/address/tests/provider.rs`, stand-ins only; no real domain, Cloudflare or certificate | 0011 | 44, 97 |
| Payments | Checkout, subscriptions and invoices through the payment provider | not built: payment providers connect and check only | none | 41 |
| Credits | A pack of credits bought once, spent by use, the same balance for the customer and staff | not built (commercial-launch 4.6) | none | 41 |
| Specials and early-adopter plans | Coupons, time-boxed offers, an early-adopter grant that becomes a subscription without a migration | partly: early-access admission (`tenancy/access/tests/waiting.rs`); no coupon, special or grant-to-subscription | 0027 | 98 |
| Limits a customer can see | Each plan's limits, usage against them, a clear message and an upgrade at the limit | not built (commercial-launch 9.13) | 0027 | 201 |
| Billing for real | Trials, upgrades, downgrades, refunds, failed-payment retries, tax, invoices to download | not built (commercial-launch 9.4) | none | 41, 98 |
| Teams | Organisations, invites, roles within a team, a seat per member | partly: organisations (`tenancy/orgs/tests.rs`, `tests/orgs_browser.py`, nightly); no seats (commercial-launch 9.5) | none | 204 |
| Settings by scope | Which settings apply to the service, to a tier, or to one customer's space | not built | 0027 | 88 |
| Tenants measured against thresholds | Each tenant's machines, calls, storage and load measured daily, with who is near the point of leaving the shared database | not built | 0003, 0029 | 63, 162 |
| Moving a customer to a dedicated place | Export a tenant and import it into its own place, address unchanged | not built | 0003, 0029 | 67, 160, 161 |
| Export and delete my data | A person exports everything and deletes their account | not built | none | 43 |
| Reseller plans and an edition key | A reseller brings its own plans and legal pages | not built | 0007 | 45 |
| Tenancy in the commercial repository | Multi-tenancy, billing and the panel moved out of core (ADR 0007's M2) | partly: the tenancy-to-cloud plan's slices; `tenancy/` still in core | 0007 | 222 |

### Machines

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| Every Desktop Commander tool through the hub | Commands, files, processes and search on the person's machines, through their own hub | partly: `tests/e2e.py` with `tests/hub_probe.py` in CI e2e (nightly) on Linux x64 and Arm64, Windows x64 and Arm64, macOS; on Windows the whole e2e PASS locally (389 checks, audit V9); the last nightly's `e2e (ubuntu-24.04)` was red (audit V14); proven live through the hosted AI address only on Windows (`docs/parity/desktop-commander.md`, 2026-12-12) | none | 61 |
| macOS machines | A Mac installs, joins and works as Linux and Windows do | partly: the join lines handle macOS (`machines/join/join.sh`, `add.sh`), Apple targets in `dist-workspace.toml`; in the last nightly only `e2e (macos-15-intel)` ran and passed, the Apple-silicon jobs got no runner, so nothing on Apple silicon is proven since 2026-12-21 (audit V9, V14); never proven live | none | 01, 61 |
| Join a machine with one line | The AI hands over one line; the machine asks to join; the person approves with the code it shows | built: `workflows/tests.rs::get_my_command_issues_the_line_and_the_step_ticks_once_online`, `tests/compose_join.py`, `tests/first_connect.py` (e2e, nightly) | none | none |
| Docker machine join | A container joins as a machine | built: `machines/link/tests/container.rs`; `tests/compose_join.py --docker` in `.github/workflows/image.yml` | none | none |
| Machines follow their hub's build | Machines update themselves, and an AI can update one now | built: `tests/machine_update_probe.py` (e2e, nightly) | none | none |
| Reachable from anywhere, no port opened | Machines dial out to the hub | built: the link (`runtime/link`, the `machines/link` tests) | none | none |
| Documents | Read and write PDF, Word and Excel on a machine | built: `tests/adapter_documents_probe.py`; `agenticff/http/tests/access_documents.rs::the_pdf_tools_and_search_sessions_work_through_an_account_hub`, `access_documents_docx.rs`, `access_documents_xlsx.rs` | none | none |
| Terminal sessions | Interactive shells: typing, Ctrl-C and resize | built, with a Windows test that fails under load (107): the broker's `interactive` tests | none | 107 |
| Root steps | The AI asks; the person approves with a passkey; it runs once as root | built: the archived plan root-steps done 2026-12-06; `runtime/root-helper` | none | none |
| Grants for machine access | What an AI may do on a machine, with scopes that end | partly: grants (`machines/access/grant_tests.rs`); scoped approvals and timed full access not built | none | 12, 13 |
| Concurrent file changes kept safe | Two changes to one file at once are settled by the broker's gate | built, failing under load: `tests/file_mutation_concurrency.py` (e2e, nightly; an `ipc_timeout` broke "exactly one winner" in the last nightly, audit V14) | none | 94, 106 |
| The Desktop Commander users' requests met | Each theme of the users' reports with the test that proves it | not built as tracking (the user evidence is proposals) | none | 80 |
| A non-technical walkthrough | Commands, files and PDF asked in plain words, recorded with every rough edge | not built (commercial-launch 6.2) | none | 61 |
| Devspaces from a joined machine | The hub makes a VM or container from a machine and joins it | not built | none | 74 |
| The desktop inspector | A native window showing the broker's command history and output | partly: `apps/desktop` (Tauri), `tests/native_ui_smoke.py`; not in the release | none | 223 |

### Clients

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| The hub's MCP for AI apps | Every tool an AI calls, at `/mcp` | built: `mcp/tests/tools.rs`, `tests/mcp_protocol.py`, `tests/mcp_smoke.py` | 0024 | none |
| The local MCP adapter | An AI on the same machine talks to the broker directly | built: `tests/adapter_probe.py` (e2e, nightly) | none | none |
| Connect steps for each AI client | Each client's steps, with this hub's address filled in | built: `client_catalog/tests/connectors_list.rs::it_gives_every_client_this_hubs_address_with_nothing_left_to_fill`; the Connect page | none | none |
| Claude Code and Codex plugins | Installed from the marketplace, connected to the hub, signed in | partly: `tests/plugins_connect.py` (e2e "The plugins install and connect", nightly) PASS locally with the real Claude Code and Codex CLIs, four address forms of a commercial hub and a self-hosted hub, 294 checks, but with a stand-in for Claude's model and over localhost (audit V10); `mcp/tests/plugins.rs::no_manifest_names_a_hub_until_the_person_gives_one_and_claude_names_its_seat`; not proven against devagotchi.com | none | 100, 18 |
| ChatGPT, Claude Desktop's package, Grok Build, VS Code | The other clients, each signed in | partly: connect steps only; no ChatGPT plugin, no Desktop package, no VS Code extension | none | 18 |
| Cards inside the chat | Machines, usage and asks drawn as cards in the AI's chat (MCP Apps) | built: `mcp/apps/tests.rs::every_card_is_a_listed_mcp_app_whose_page_is_whole` | 0017 | none |
| The update notice through the plugin | The person's AI tells them an update is out | not built | none | 17 |
| The person's running AI told at once | An answered approval or a note reaches the AI session without a tool call | partly: notes reach an AI at its next tool call (AgenticFF's inbox); no live delivery | 0008 | 58 |
| A local copy on the person's machine | The plugin keeps a SQLite copy synced with the hosted space | not built | 0002 | 72 |
| Views on the person's machine | Devagotchi's views inside AI desktop clients and on the machine | not built | none | 47 |
| Local signals that teach | A test run or another local signal raises a factoid or a lesson | not built (plugins G13; the operator, 2026-11-18) | none | 207 |
| The person's AIs talking across machines | Addressed messages between AI sessions on different machines | not built | 0008 | 75 |
| Web push to the phone | An approval buzzes the person's phone | partly: `notify/tests/http.rs::the_app_turns_on_a_phones_notifications_and_proves_them_with_a_test` against a fake push service; no real phone | 0019 | 14 |
| Approval email | An approval mailed to the person, opening the browser | not built: the hub's mail sends sign-in links, the test message and early-access notices | none | 206 |
| What reaches the person | Per kind and per project: push, in-app or off, and quiet hours | not built | none | 11 |
| Approvals with a scope | Once, this task, always in this project, never; taken back in one tap | not built | none | 12 |
| A reminder to install the phone app | Home and the person's AI suggest the phone app | partly: Home's steps lead to Notifications; the AI's half not built | none | 73 |
| The signals contract | One stream of what happens on a hub, for whatever listens | built: `notify/signals/tests.rs`, `tests/signals_probe.py`; `docs/signals.md` | 0008 | none |

### Connections

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| Outside services through the hub | A customer's agents call 27 services (GitHub, Slack, Linear and more) without seeing the key | built against stand-ins: `connections/tests/agents.rs::a_connection_is_called_through_the_hub_and_its_key_never_leaves_it`; no call has reached a real service | none | none |
| The key typed on the hub's own page | An AI asks to add a connection; the person types the key on the hub's page | built: `input/tests/page.rs::only_the_account_it_was_made_for_answers_a_request_on_this_hubs_page`, `connections/tests/ask.rs` | none | none |
| Apps call connections with an API key | A customer's own server code calls their connections | built: `connections/apps/tests.rs` | none | none |
| Keys kept in Vaultix | A connection reads its secret from the person's Vaultix at each call | built against a stand-in: `connections/vaultix/tests.rs::a_connection_reads_its_secret_from_vaultix_at_each_call_and_keeps_none` | none | none |
| OAuth connections | Connecting a service by signing in to it, where the service offers it | not built (connections X7b) | none | 208 |
| Vaultix offered from Devagotchi | "Would you like to activate your free tier of Vaultix?" when a person has secrets | not built (rec-e; connections X12) | none | 209 |
| Porta, the AI gateway | One place routing model calls across a person's subscriptions and keys, Bifrost first | not built (rec-d; connections X11) | none | 210 |
| A customer's own DNS provider | A customer connects their own Cloudflare in their own settings, apart from the service's providers | partly: `tenancy/address/tests/provider.rs` against a stand-in Cloudflare | 0011 | 97 |
| Boards started from a project's files | Tickets offered from a project's README and TODOs | not built (connections X8 c) | none | 213 |

### UI

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| ColdLight, one design system | Every colour, size and font from one set of tokens, made by Style Dictionary | built: CI `ui` "Lint (tokens only ...)" and "The catalog matches the sources" (`.github/workflows/ui.yml`) | 0012, 0013 | 114 |
| Every story checked in CI | Every component state renders, plays, passes axe and lays out at 390 and 1280 px, light and dark | partly: CI `ui` step "Every story renders, plays, passes axe and lays out at 390 and 1280 px, light and dark"; 591 stories build, 2,364 story tests pass (audit V11); no screenshot comparison; the real pages have defects the stories do not catch: every page logs Content-Security-Policy errors (two inlined fonts and an inline style blocked), "Add a passkey" is a default browser-blue link, the side rail's background stops partway down at 1280 px, `/account/address` shows no app shell (audit V11) | 0018 | 27, 28, 129, 195 |
| The original ColdLight's looks (batch A) | Six visual families, backdrops, depth and glass as tokens | partly: on main (473c24d0, 4f20dc07); the six families render, each distinct, though the Families page itself shows four (audit V11); applied to Button, Card, Badge, Field and the shell; the SVG filters and surfaces and the operator's look still to come | 0012, 0014, 0015 | 115 |
| The original's behaviours and missing components (batch B) | About 75 component kinds and their behaviours | not built | 0012 | 116 |
| The chat overlay (batch C) | The assistant dock from the operator's own overlay, the orb and presence | not built | 0012, 0019 | 117 |
| Knowledge games and presence (batch D) | Game-like learning while a person waits | not built | 0012, 0016 | 118 |
| Families, backdrops and hues by section | One section retro, the next glass, contrast checked in each | not built as generated schemes | 0014 | 121 |
| Depth, motion and effects budgets | Depth, springs and effects as tokens, held to a budget per page | partly: batch A's tokens; no effects tier budget | 0015 | 122, 123, 124 |
| Every control answers a hand | Cards, rows, tabs and links lift and press, not only buttons | not built | 0016 | 125 |
| Quests and milestones | The setup guide and first run as a quest with one rationed celebration | not built | 0016 | 126 |
| One live channel, no polling | Pages read the account's events instead of polling | not built: seven pages poll | 0017, 0024 | 127 |
| One refusal block | Every refusal shown one way, with what to do next | not built | 0017, 0024 | 128 |
| One page shape and a structure check | Every domain's route folder, overview and page files the same, checked in CI | not built: no structure test in `ui/` | 0013 | 50, 119 |
| Drill-down: overview, list, detail | Every overview number opens its rows; machines and customers have list and detail pages | not built: machines has only Add | 0013 | 51, 52 |
| One Settings area | Settings for a person and for the operator in one place, by domain | not built: three places | 0022 | 53 |
| Cards, table and timeline views | Each list in three views, kept in the address | not built | none | 54 |
| Quality of life | Command menu, shortcuts, undo, skeletons, remembered views, kept drafts | not built | 0016 | 68 |
| Speed and keyboard checked on every page | Each page within its speed budget and reachable by keyboard, in CI | not built | 0015, 0018 | 69 |
| Server-drawn pages converted | The pages the hub draws in Rust move into the app | partly: about 37 app pages exist; the Rust pages remain | 0013 | 26 |
| ColdLight as its own package | The design system taken into other projects | partly: it imports nothing from outside its folder (`ui/src/coldlight/testing/boundary.test.ts`); not a package of its own | 0012 | 103 |
| Storybook for the operator | Storybook published with every push at a staff-only address | not built | 0018 | 130 |
| The app names the site, not the product | The shell, Home and Cloud Admin take the site's name, so a white-label site shows its own | not built | none | 92 |
| The phone app | The installed web app on Android, then the iPhone | partly: installable on emulated phones (`tests/android_browser.py` Pixel 7, `tests/app_browser.py` iPhone 13, e2e nightly); never on a real phone | 0019 | 14, 82 |
| One phone shell and the portal Home | One shell for the phone, Home as live tiles opening full screen | not built: two phone shells | 0019 | 131, 132 |
| Two phone apps: customers and staff | Each its own install and address, on one API | not built | 0019 | 81 |
| Gestures | Tap to full screen, swipe back, pull up and down | partly: on the server-drawn pages only | 0019 | 82 |
| Offline reads and queued writes | Pages show their last data offline; writes made offline are queued | partly: the offline page (2026-12-18); cached reads and queued writes not built | 0002 | 15, 30 |
| Knowledge beside the screens | Terms and short explanations next to the product | built: `knowledge/tests/content.rs::the_built_in_knowledge_checks_out_and_covers_each_kind`; seen-once and every screen's words not built | none | 29 |
| Home | The person's dashboard with its steps | partly: Home; `tests/first_run.py`; Home's overlap at 390 px seen (129) | 0013 | 129 |

### AgenticFF

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| The shared board | Tickets that AI agents claim, annotate and hand off, with approvals that wait for a person | built: `agenticff/src/tests/hosted.rs::native_board_graph_filters_versions_handoff_and_approval_rules`, `agenticff/src/tests/approvals.rs::an_approval_waits_for_a_person_and_records_the_verdict`, `tests/board_probe.py` (e2e, nightly) | 0001, 0005 | none |
| Boards on Postgres everywhere | A board in Postgres, as a library, a binary or a container | built: the SQLite board deleted (increment 197) and AgenticFF's tests on Postgres | 0005 | none |
| Board settings and workflow forms | Owners edit lease defaults, states, stages and moves | built: PR277 (the archived plan october-board-configuration, done) | none | none |
| The board in the app | Projects, tickets and approvals in the app and on the phone | partly: the app's `agenticff/board`, `ticket` and `approvals` pages with `BoardView.test.ts` and `tests/app_board_live_browser.py`; the server-drawn pages still hold most of it; nothing on the phone's own screens | 0013 | 46 |
| The factory flow | Plan before build, checks, reviews, proof of work, the visual factory floor | partly: one set of actions with one audit line per action (factory flow F2, F3), the secret page (F4); most of F1 to F23 not built | none | 46 |
| Another AI after three failures | A step that fails three times goes to another AI, then to the person | not built | none | 83 |
| Notes that reach the right AI | A note left for another AI reaches it at its next call | built: `agenticff/src/inbox.rs`; the archived plan notes-that-reach-them done | none | 58 |
| Tickets tied to their machine, project and session | Each ticket names its machine, project and repository, environment, agent and session | partly: `agenticff/src/anchors.rs`; not traced to a test here | none | 224 |
| The Go AgentHub's features carried in | The browser claim, Overview checklist, five-tab Settings, grouped sidebar, live UI settings, visual builders, the AI gateway's control plane and Studio | not built; the operator's local clone of the Go AgentHub is on no remote (playback D10) | none | 84, 216 |
| Board events in the envelope | Board events exported to ClickHouse carry the install, edition, build and channel | not built | 0027 | 151 |
| The basic flow in the self-hosted release | The self-hosted release gets a more limited AgenticFF | not decided: which parts stay out is the operator's (editions) | 0007 | 225 |
| The benchmark harness | Comparative runs with visuals good enough for the alpha's announcement, built last | not built (rec-g; commercial-launch 6.3) | none | 212 |

### Engine

| Feature | What it is, in plain words | Status | ADR | POA&M |
|---|---|---|---|---|
| The typed API and its generated client | Every endpoint typed in Rust, the UI's client generated from it, one way in | built: `devtool/api-codegen`, the rules `shape.typed-api` and `shape.typed-api-listed` | 0024 | none |
| One refusal shape | `{code, message, next}` on HTTP, MCP and the command line | partly: on HTTP; several shapes elsewhere | 0024 | 143 |
| Bounds from the engine | The UI never writes its own limits | not built | 0024 | 142 |
| One name per act | Each endpoint and its tool share one name | not built | 0024 | 144 |
| One event stream per account | One stream of what happened, every surface a view of it | built: `events/tests/stream.rs::an_accounts_appends_commit_in_the_order_of_their_seq` | 0008 | 127 |
| Layers and domains checked | Which layer may use which, one concept in one domain | partly, far from the ADRs: `bebop check --all` passes (15 rules, 11 warnings) on 354 baselined exceptions, and 17 rules the ADRs name do not exist; 35 Rust files over 500 lines, SQL in 145 non-test files outside `store.rs`, 16 of 28 hub domain folders without a card, 144 of 328 front doors over 200 lines, 5 role-named folders (audit V13: FAIL) | 0021, 0022, 0023, 0025 | 111, 133, 134, 135 |
| Configuration in its domain | Each domain owns its section and registers its live settings; `config/` only loads | not built | 0022 | 136, 137 |
| One vault for secrets | Every run-time secret a person types sealed in one place | not built: six tables | 0022 | 138 |
| SQL only in `store.rs` | Every query in its domain's store | not built: 99 files hold SQL elsewhere | 0023 | 139 |
| Row-level security checked as a whole | A test of row-level security, grants and locks on every table | not built | 0023 | 140 |
| Queries through SeaQuery | New queries built with SeaQuery, old ones converted | partly | 0023 | 49 |
| Off sqlx's Any pool | The store on a Postgres pool with Postgres's own types | not built (only on the operator's order) | 0023 | 141 |
| An optional cache | A Redis-protocol cache (Dragonfly), off unless configured | not built: no cache setting found in the hub | 0004 | 215 |
| The lexicon and dictionary | One glossary for the product's words, served to AIs | built: `kernel/tests/handoff.rs`, `runtime/devagotchi/tests/ai_lexicon.rs` | none | 29 |
| Context that does not rot | Plans, decisions and agent context in `.ai/` by category, generated cards, checked by bebop | partly: ADR 0009's rules enforced (the `docs.*` rules); routers per boundary, `docs/` reference-only and the stale-plan warning not built | 0009, 0025 | 145, 146, 147, 148, 217, 218, 220, 221 |
| Timing tests that hold under load | Tests wait for events, not wall time | partly: 105 fixed on main (db0272b5); 104, 106 and 107 open | none | 85, 104, 105, 106, 107 |
| The nightly full matrix green | Every OS and every end-to-end script passes every night | not built: the last nightly had `hub (postgres)` red (one test bound a fixed port: `tenancy::address::tests::domains::a_domain_goes_live_only_when_both_records_check_out`, `AddrInUse`) and `e2e (ubuntu-24.04)` red (`file_mutation_concurrency.py`; the browser step's operator, analytics, workflow and app scripts; the first-connect journey's approval screen), the Apple-silicon jobs got no runner, and the last fully green full run was on 2026-12-21 (audit V14: FAIL) | none | 01, 95, 196 |

### The count, 2026-12-23

| Category | Built | Partly | Not built | Not decided |
|---|---:|---:|---:|---:|
| product | 1 | 6 | 5 | 0 |
| site | 6 | 4 | 5 | 0 |
| deployment | 4 | 9 | 14 | 0 |
| ops | 3 | 14 | 8 | 0 |
| identity | 13 | 8 | 6 | 0 |
| commercial | 4 | 5 | 9 | 0 |
| machines | 8 | 4 | 3 | 0 |
| clients | 5 | 5 | 8 | 0 |
| connections | 4 | 1 | 4 | 0 |
| ui | 2 | 9 | 18 | 0 |
| agenticff | 4 | 3 | 4 | 1 |
| engine | 3 | 5 | 9 | 0 |
| **All** | **57** | **73** | **93** | **1** |

Every feature that is partly built, not built or not decided has its POA&M row; a script checked it
when this page was written.

## Where things are documented

| Subject | Where |
|---|---|
| What is being built (this page) | `docs/product.md` |
| Every module in the industry's words, with its screen | [docs/platform.md](platform.md) |
| The work order: its milestones and rows | [.ai/poam.md](../.ai/poam.md) |
| Every decision, by number, and the categories' cards | [.ai/README.md](../.ai/README.md) |
| Every document, its status and its home (2026-12-23) | [.ai/inventory.md](../.ai/inventory.md) |
| The milestones' demos, the people and their journeys | [the vision playback](../.ai/product/plans/vision-playback.md) |
| Core and the hosted edition's code | [editions](../.ai/commercial/plans/editions.md) |
| The hosted edition's plan | [cloud edition](../.ai/commercial/plans/cloud-edition.md) |
| How every agent works in alpha | [.ai/README.md](../.ai/README.md), [AGENTS.md](../AGENTS.md), [the operator rules](../.ai/operator-rules.md) |
| How code is written | [the shared rules](../.ai/engine/patterns/shared-rules.md) and each category's `patterns/` |
| Security | [security-baseline.md](security-baseline.md) |
| Running a hub | [deploy/SETUP.md](../deploy/SETUP.md), [deploy/compose/README.md](../deploy/compose/README.md) |
| What changed | [CHANGELOG.md](../CHANGELOG.md) |
