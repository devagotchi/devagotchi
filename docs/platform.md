# The platform, module by module

Every part of Devagotchi named in the words the industry uses, with where it lives, the screen
that manages it, and whether it stands. Read against the code at `main` 2fc1b757 and the plans
on 2026-12-18. **Built** means it works and a test proves it; **partial** says what is missing;
**missing** means nothing exists yet. The last column names the plan row that finishes it. The
words are defined once in [.ai/lexicon.yaml](../.ai/lexicon.yaml); what works today in detail is
[product.md](product.md); the commercial order is
[commercial-launch.md](../.ai/product/plans/commercial-launch.md).

**Statuses.** The Stands column below was read on 2026-12-18. The statuses of 2026-12-23, each from
a test, a CI job or the audit of that day, are [the product's features](product.md#every-feature-by-category);
where the two differ, those hold (feature flags, for one, are built: `apps/hub/src/ops/flags/`).

## One core, two editions

- **The core** (`devagotchi/devagotchi`, public): one binary that runs the hub, the broker, the
  link and AgenticFF. Installed by itself, it is the **self-hosted edition** (solo): one owner's
  hub on their own server.
- **The commercial edition** (`devagotchi/devagotchi-cloud`, private): the managed service at
  devagotchi.com. It pins the core as a submodule and adds the commercial control plane. Its
  server (the VM on the operator's bare-metal server) runs its image.
- **The same release reaches both**: a push to the core's `main` builds the release; the
  commercial repository follows it; every installed hub updates itself from the channel it
  follows (B below).

## How it is packaged: one binary, its services beside it, one command

The operator, 2026-12-19: "what about having all of it wrapped in one clean binary to manage or is
that not capable for a saas of this size". The answer, as the industry does it:

- **The product is one binary.** `devagotchi` starts and supervises the hub, the broker, the link and
  AgenticFF (AGENTS.md, operator rules). It is what runs in the hub's container. This stays.
- **Its backing services run beside it, not inside it:** Postgres, ClickHouse and the edge (Caddy)
  each in their own container, each upgraded, backed up and moved on its own. The twelve-factor app
  calls them attached resources. Coder ships a built-in Postgres but recommends an external one for
  production, for backups and upgrades (coder.com/docs, "Using Coder with an external database");
  GitLab's package bundles Postgres on one server, and its reference architectures move it to servers
  of its own or a managed service as an install grows (docs.gitlab.com, "Reference architectures";
  "Configure GitLab using an external PostgreSQL service").
- **One command manages all of it**, as `gitlab-ctl` does for GitLab's bundled services: `devagotchi
  server status`, `logs`, `update`, `backup`, `restore`, `claim-link`, `owner`, `uninstall` (POA&M 02),
  and the operations panel for everything else.
- **It scales by running the same binary many times** (ADR 0003): shared cells (the binary and a
  Postgres, many customers each) and dedicated cells or VMs for the customers whose tier pays for
  one. A Postgres inside the binary could not move a customer to a machine of its own.
- **A solo founder's small install** may later have a bundled Postgres as a convenience, as Coder's
  built-in one is; devagotchi.com never does.

## The addresses: who goes where

The operator, 2026-12-17 and 19: an operations panel of its own, apart from each customer's hosted
space, as hosting products split them (cPanel: the administrator's WHM beside each customer's cPanel,
docs.cpanel.net "How to log in to your server or account"; cPanel also serves both on service
subdomains, `whm.` and `cpanel.`). The panel is on a name, not the server's bare IP and an unusual
port, because (corrected 2026-12-19, with the operator's leave to correct):

- a browser makes no passkey for an IP address (WebAuthn's relying party is a domain), so the most
  privileged screen would be held to passwords, where administrators need phishing-resistant sign-in
  (NIST SP 800-63B AAL3; CISA's phishing-resistant MFA guidance);
- an IP has only a six-day Let's Encrypt certificate or a self-signed one, and self-signed warnings
  teach people to click through them;
- a port nobody expects hides nothing: scanners find every open port within hours;
- a session cookie shared by every host (`.devagotchi.com`) lets a fault on any customer page reach
  the panel; a host-only `__Host-` cookie (RFC 6265bis) on the panel's own name does not.

Read on devagotchi.com on 2026-12-19.

**Superseded where it says the panel lives on a host, 2026-12-21, by
[ADR 0011](../.ai/deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md)** (the operator: "this
should work via IP and /boundaries"): every part answers under its path on every name the server
answers to, its IP address included (the site `/`, the app `/app`, sign-in `/auth`, the AI address
`/mcp`, the API `/api`, Cloud Admin `/ops`). The names below are aliases on one list (Cloud Admin ›
Settings › Domains), any ending; each serves its part at its root, and the hub sends a part's
requests to its name only once that name is proven (its certificate trusted). The points above are
kept as mitigations: sessions are each name's own (`__Host-`), staff have the panel's own session in
a cookie of its own, and passkeys work on the relying party's names, the password elsewhere.

| Address | What it is | Who uses it | Today |
|---|---|---|---|
| `ops.devagotchi.com` | **The operations panel**: Cloud Admin (customers, staff, plans, insights, providers, the service's settings) at its root; `/ops` on every name opens the same, and requests for it are sent here once this name is proven. Staff have the panel's own session (`__Host-dg_staff`, `SameSite=Strict`, 12 hours), never the customer one | the operator and staff | **built** (ADR 0011, branch `paths-and-names`, not pushed) |
| `https://<public IP>` | every part under its path: the claim, sign-in by password, Cloud Admin at `/ops`; Let's Encrypt's short-lived IP certificate, else Caddy's own | the person installing, and anyone without a name yet | **built** (ADR 0011, not pushed); the install without `--domain` is POA&M 03 |
| `devagotchi.com` | the public site: landing, pricing, docs, legal | everyone | built |
| `app.devagotchi.com` | **a customer's hosted space**: their Home, machines, AI apps, approvals, board, their own settings; only their own data (row-level security) | each signed-in customer | **partial**: the space exists, but `/` shows the marketing page and Cloud Admin is here too (POA&M 55, 56) |
| `auth.devagotchi.com` | sign in, sign up, the AI-app approval screen, account security | anyone signing in | **partial**: `/` shows the marketing page instead of sending to sign-in (POA&M 56) |
| `mcp.devagotchi.com` | where AI apps connect (`/mcp`) | AI apps | **partial**: `/mcp` built; `/` shows the marketing page (POA&M 56) |
| `api.devagotchi.com` | the typed API, for a customer's own code | programs | **partial**: `/` shows the marketing page (POA&M 56) |
| `<name>.hub.devagotchi.com` (recommended; the operator said `<name>.devagotchi.com`, his choice to make), later `<name>.shippin.to`, or the customer's own domain | a customer's own hub address: a generated name free, a name they pick on a premium tier, their own domain paid ([cloud-edition](../.ai/commercial/plans/cloud-edition.md) decisions 3 and 6, corrected 2026-12-22) | that customer | **partial**: generated names and chosen names built in core (cloud-edition C12, C13); own domains built on main against stand-ins only (C15, POA&M 44 and 97); no suffix set on devagotchi.com yet |

## A. Running the service: the control plane

| Module (industry term) | In Devagotchi | Code | Its screen | Stands | Finishes it |
|---|---|---|---|---|---|
| **Bootstrap: first run and claim** | The installer prints a one-hour, single-use claim link on the hub's proven sign-in name (else its IP), and says plainly that the installing AI pastes it to the person now (ADR 0020). On it the person sets the built-in account's password (username `admin`, strength checked, reset only from the server), then makes their own master account, which owns the hub. A commercial install starts with sign-ups closed | `deploy/compose/install.sh`, `identity/accounts/{claim,builtin,signup}`, `identity/onboarding` | the claim page (`/claim`, in the app) | **Partial.** The claim, the built-in account and the master account are built and tested on Postgres and in a browser (branch `onboarding`, not pushed). The installer refuses to run without `--domain` (POA&M 03), and the setup guide after the claim is POA&M 06 | ADR 0020; POA&M 86, 87, 109 |
| **Operations console** (admin panel, back office) | **Cloud Admin**: the operator's and staff's screens for running the service | `apps/web/src/routes/(cloud)/cloud/` | `/ops` on every name the hub answers (ADR 0011), which opens `/cloud` | **Partial.** Overview, Customers (accounts; a customer's page: plan history, use against the plan, machines, AI apps, staff notes, suspend and resume, the welcome again, 2026-12-25, not committed; staff), Insights, Revenue (plans), Site (each public page's search title, description, share picture and indexing; the sitemap, robots rules, search engines' verification codes and structured data as served; POA&M 71 slice 1, 2026-12-25, not committed), Settings (Providers). The rest of the operator's work is still on the server-drawn `/admin` and `/operator` pages | commercial-launch 4.1 to 4.5 |
| **Configuration management** | Runtime settings kept in Postgres and changed without a restart (`config::live`, `hub_settings`), against bootstrap settings that must exist before the hub starts (listen address, database, public address) | `apps/hub/src/engine/config/`, `settings/` | Cloud Admin → Settings | **Partial.** Of 118 settings (inventory of 2026-12-16), the 12 live ones are on Cloud Admin → Settings → Service since 2026-12-18; sign-in providers, email, ClickHouse, Vaultix and signal sinks are still only on the old `/admin` page; 84 have no screen | commercial-launch 4.5 |
| **Identity (authentication)** | Every account says who its person is: which fields each kind of account is asked (every customer, the customers of each plan, staff), each required, asked (optional) or not asked, is the operator's setting in Cloud Admin › Settings › Sign-up fields, a declarative account profile (POA&M 325); its default is today's rule, the customer's: a username and an email, both signing in with the password; a first and a last name; a customer's age attestation (18 or older, 16 on the free tier; never a date of birth), asked of an older account at its next sign-in; the email and the username are locked as required, and the hub's owner and staff attest no age, and the claim lands them in Cloud Admin (ADR 0020, amended 2026-12-25). Password reset by email (a single-use link for 30 minutes, every session ended; the built-in account only from the server); email link, passkeys, sign-in providers (Google, GitHub, any OIDC provider, Shippin); the built-in account beside the person's own (ADR 0020); sign-up by the rule (open, early access, closed) or an invite code, or a customer added by staff directly, their account and space made at once and a one-time welcome link (1, 7 or 30 days) to choose their password (POA&M 325); the offer to make the same login on the suite's other apps. One session per name (ADR 0011) | `apps/hub/src/identity/`, `tenancy/invites` | the claim, sign-up, welcome (`/join`) and finish-your-account pages (in the app); sign-in and account pages (server-drawn); Cloud Admin › Sign-ups › Invites, › Customers › Add a customer and › Settings › Sign-up fields | **Built** for the first accounts (branch `onboarding`, not pushed); no provider proven on the commercial server yet; an authenticator app (POA&M 34) and sending the propagated login to Nomen are not built | 1.6, components C3; ADR 0020 |
| **Authorization (RBAC)** | 17 permissions by domain and action (`support:act-as` held by no role until R5), 5 built-in roles (admin, billing, support, operations, read-only) and the service's own, checked in Rust and in Postgres; who may call each endpoint is a reviewed matrix ([roles-and-permissions.md](roles-and-permissions.md)) | `apps/hub/src/identity/authz/` | Cloud Admin › Customers › Staff, › Roles | **Partial.** Every endpoint's decision is proven over HTTP for every built-in role, a customer, the owner and signed out, and in Postgres; roles made, changed, deleted and given until a day from the screens, each change audited (2026-12-22, branch `rbac-proven`). Open: Postgres row-level security does not check permissions on the measurement tables and plans yet | platform-foundations R3, R4; 3.2 |
| **Privileged access (PAM, step-up)** | A fresh passkey check for root steps, unsandboxed grants and operator actions, audited and listed | `apps/hub/src/machines/root_steps/`, `services/machines/root-helper/` | the root step's page, `/machines/root-steps/{id}` | **Partial.** Root steps are built: asked by an AI, approved with a fresh single-use passkey, run once by the root helper, each step on the chain (`machines/root_steps/tests/flow.rs::a_root_step_is_asked_approved_with_a_passkey_and_run_once`); never run on a real machine yet (POA&M 280). Unsandboxed grants and operator actions ask no passkey | 3.3; POA&M 32, 280 |
| **Multi-tenancy** | Each customer a tenant, their rows kept apart by Postgres row-level security | `apps/hub/src/commercial/tenancy/`, migrations | Cloud Admin → Customers | **Built** | |
| **Billing and entitlements** | Plans with limits checked by key; credits, payments and invoices | `tenancy_plans`, `site::LIMIT_KEYS` | Cloud Admin → Revenue → Plans | **Partial.** Plans and limits only; no payments, credits or invoices | 4.3, 4.6, 9.4 |
| **Platform integrations** (the operator's third-party services) | **Providers**: DNS, email, SMS, sign-in, payments, telemetry; 57 entries in a catalog of data (18 of them email) | `services/ops/providers/`, `apps/hub/src/ops/providers/` | Cloud Admin → Settings → Providers | **Partial.** Connecting and checking an account is built. DNS uses it: the service's own records are read and set at the DNS provider in use (Cloud Admin → Settings → DNS), through an adapter for each DNS entry, each passing one conformance suite against a stand-in of its vendor's documented answers, none yet run against a real account (each released by its proof record, `devagotchi hub dns prove`); a domain is understood (its DNS host from its nameservers, its registrar from RDAP and the registrar catalog, the next step with its pages; branch `domain-understood`) ([integration pattern](../.ai/ops/patterns/integration.md)); mail sends through the email provider in use (branch `mail-native`: SMTP through lettre for 7 mailbox presets and any server, an adapter for each of 10 API entries through one conformance suite, none yet run against a real account; Cloud Admin → Settings → Email); sign-in still reads its own settings | platform-foundations P5, POA&M 101, 241 to 245, 256 to 258 |
| **Observability** | The audit log (a hash chain), first-party product analytics, dev stats and each call's hops; metrics and traces | `ops/`, `platform/diagnostics/` | Ops → Calls; Cloud Admin → Insights | **Partial.** Audit and analytics built; no OpenTelemetry, no per-route latency, no error tracking | platform-foundations T1 to T4, F1 to F4 ([measurement](../.ai/ops/patterns/measurement.md)) |
| **Feature flags** | Switches per account, role, plan, channel or edition, audited | `apps/hub/src/ops/flags/` | Cloud Admin → Settings → Flags | **Built**: release flags (for example `observe.screens`) and rules by role, plan, channel or edition (ADR 0027); entitlements per plan (0027-e) are not built | platform-foundations F1 to F3 |
| **Notifications** | Web push to the phone; email through one sender, `notify/mail` (sign-in links, password resets, the claim link, asks, early-access notices, tests, the connections' `email_send`), each send logged | `notify/` | Cloud Admin → Settings → Email (branch `mail-native`) | **Partial.** Push tested only against a fake push service; mail tested only against stand-ins of a mail server and each sender; no approval email | 5.3, 9.3, 241 to 245 |
| **Edge and hosts** | TLS at the edge (Caddy), the site and app, auth, mcp and api each on its own host | `deploy/compose/`, `config/hosts/` | none | **Built**; on the commercial server since 2026-12-18 | |
| **Backups and restore** | Nightly backups by a timer | `deploy/compose/backup.sh` | none | **Partial.** No restore proven; nothing in the UI | 2.3, 9.10 |

## B. Shipping it: release management

| Module (industry term) | In Devagotchi | Code | Its screen | Stands | Finishes it |
|---|---|---|---|---|---|
| **CI/CD pipeline** | `ci` and `ui` on every push; `Release` builds six targets and a multi-arch image with signed provenance | `.github/workflows/` | GitHub | **Built** | 8.3 (the image without waiting for macOS) |
| **Release channels** | `release` (the image `:latest`, moved only by a stable tag), `main` (`:main`, every merge), a pinned tag, or any image named | `install.sh --channel/--tag/--track` | none | **Built** | |
| **Over-the-air updates** | Every installed hub checks its channel on a timer and moves to the new image by digest; machines follow their hub's build | `deploy/compose/update.sh`; `machines/link` | none | **Built** | |
| **Continuous deployment to the commercial server** | A release tells the commercial repository (GitHub App), which builds its image; the server pulls it within five minutes | `image.yml`, devagotchi-cloud `follow-core.yml` | none | **Built**; the GitHub App's secrets were set on 2026-12-18 | |
| **Update notice** | A hub that knows a newer release exists says so: in the app, and through the plugin to the person's AI, which tells them | none | none | **Missing**: no release check, no notice in the app, none through the plugin | increments 240, 241, 270; 9.12 |
| **Staging** | A copy of the commercial service that gets each build first | none | none | **Missing** | 9.11 |

## C. Reaching it: clients

| Module (industry term) | In Devagotchi | Code | Its screen | Stands | Finishes it |
|---|---|---|---|---|---|
| **MCP server and OAuth 2.1 authorization server** | The tools every AI calls at `mcp.<domain>/mcp`; sign-in, consent and tokens at `auth.<domain>` | `apps/hub/src/clients/mcp/`, `identity/web/oauth.rs` | the approval screen (in the app) | **Built** | |
| **AI client catalog** | Each AI client as data: how it connects, its steps with this hub's address filled in | `services/clients/connectors/` (18 clients) | Connect (`/connect`) | **Built** | |
| **AI plugins** (client extensions, like Desktop Commander's) | **The Devagotchi plugin**, installed in the person's AI client: the connector, skills, and the board's hooks; from this repository's marketplace | `services/clients/plugins/` | Connect shows each client's steps | **Partial.** Claude Code, Codex and Grok Build install and pass their validators; no signed-in session recorded per client; no update notice; no local UI | plugins G7, G12; 270 |
| **Local companion UI** | Views the plugin shows on the person's own machine and inside AI desktop clients (MCP Apps, `ui://`), drawn from local state and the hub | none | none | **Partly**: the setup run's view (`devagotchi mcp --deploy`, `ui://devagotchi/deploy` and a page on 127.0.0.1), on main since 598470c7, seen in no real client yet | plugins G3, G12; POA&M 253, 255 |
| **Mobile app (PWA)** | The installed web app: offline, push, then cached reads and queued writes | `apps/web/src/service-worker/`, `site/pwa.rs` | the app | **Partial.** Installable; push to a fake service only; offline built 2026-12-18; cached reads, queued writes, real phones missing | mobile-experience O2 to O6 |
| **Account integrations** (a customer's third-party services) | **Connections**: services a customer's agents call through the hub without seeing the key (GitHub, GitLab, Slack, Linear, Notion, PagerDuty, Resend, Postmark, Anthropic, Gemini) | `apps/hub/src/connections/` | Connections (`/connections`) | **Built**, tested against stand-ins; its catalog is code, not data like the other two | |

## D. The work itself: the data plane

| Module (industry term) | In Devagotchi | Code | Its screen | Stands | Finishes it |
|---|---|---|---|---|---|
| **Remote machine agent** | The broker (runs commands, files, processes, documents) and the link to the hub; Desktop Commander parity | `services/machines/machine-engine/`, the link (`services/machines/link/`) | Machines | **Built** on Windows and Linux; **partial** on macOS | 6.1 |
| **Agent work orchestration** | **AgenticFF**: the board, tickets, claims, notes, handoffs, approvals; the factory flow (plan, build, check, review) | `services/agenticff/`, `apps/hub/src/agenticff/` | server-drawn board pages; approvals on the phone | **Partial.** The board is built; the factory flow is mostly absent; nothing of it is in the app or the phone app's own screens yet | 5.4, agenticff-factory-flow |

## The words, so they stop drifting

- **Plugin** means only the Devagotchi plugin a person installs in an AI client. Its catalog of
  clients is `services/clients/connectors` ("connector" is the code's name for a client's entry).
- **Integration** is any outside service: a **provider** when the operator connects it for the
  whole service, a **connection** when a customer connects it for their agents. A third party
  shipping code that extends Devagotchi itself (an extension API) does not exist and is not
  planned yet.
- **Operations panel** is the server's own address before it has a domain; **Cloud Admin** is the
  same operator's console once it has one.

## What comes first

The operator's order (commercial-launch, 2026-12-17), and where each stands:

1. Deploy, claim and configure the service entirely from its own screens: the installer without
   a domain (1.7), then **every setting in Cloud Admin** (4.5), with providers that the service
   actually uses (P5). Partial.
2. Roles by taxonomy and their screen (3.5, 3.2). Partial.
3. What a customer buys (4.6). Missing.
4. Diagnostics a person can use (8.5). Partial.
5. AgenticFF in the app and on the phone (5.4). Partial.
