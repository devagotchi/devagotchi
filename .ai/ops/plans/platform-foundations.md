---
status: active
category: ops
type: plan
updated: 2026-12-22
---

# Platform foundations: one provider registry, full RBAC on Postgres, true telemetry

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Request: the operator, 2026-12-17: "extend the proper folders and files where we have a provider
  catalog that will get reused cross site and UI, email/sms provider, third party auth provider,
  full RBAC support where we have postgres fully utilized and implemented and any tools we need to
  properly decide on for supporting a product like this commercially, true telemetry". Before it:
  "integrate cloudflare … namecheap or 1and1, godaddy, porkbun … separate provider catalogs
  properly organized and sorted".
- Reconciles: [commercial-launch.md](../../product/plans/commercial-launch.md) 1.5 to 1.8, 3.1 to 3.5, 4.5, 8.5, 9.3,
  9.8; [connections-gateway.md](../../connections/plans/connections-gateway.md); [billing.md](../../commercial/plans/billing.md);
  [telemetry-and-feedback.md](../archive/telemetry-and-feedback.md); [staff-roles.md](../../identity/archive/staff-roles.md);
  [dev-build-and-diagnostics.md](../archive/dev-build-and-diagnostics.md). Each keeps its own rows; this plan
  owns the three foundations they share.

## What exists (two read-only inventories, 2026-12-17)

- **Five provider lists, no registry.** The connections catalog (27 services agents call, no
  kind field, `connections/catalog/model.rs`); sign-in providers (Google, GitHub, OIDC in the
  config and `auth_sign_in_settings`, guides hard-coded in `sign_in_cards.rs`); mail as SMTP
  rows in `hub_settings` with provider names only in help text; the AI clients
  (`services/clients/connectors`, one JSON per client, the pattern to follow); the environment catalog.
  No SMS, no DNS, no registrar, no payments code in core.
- **Secrets** are sealed with AES-256-GCM bound to their name (`identity/sealed.rs`), in six
  tables each of its own; no general place for a provider's keys.
- **No permission model.** Six mechanisms check access: `is_owner` (about 18 sites),
  `is_operator` (10), `is_staff` (5), organisation roles (about 54), AgenticFF policy (22) and
  token scopes (38). Postgres row-level security has one shape, `tenant_only`; no policy looks
  at a role; measurement tables, `auth_roles` and `tenancy_plans` have none.
- **Telemetry** is a daily anonymous report, first-party product analytics, JSON-lines logs with
  request ids and hops, and an in-memory call list. No OpenTelemetry, no metrics, no error
  reporting, no web vitals.

## Decisions

| | Decision | Why |
|---|---|---|
| D1 | **A provider is data.** New crate `services/ops/providers` (`devagotchi-providers`), the connectors pattern ([connectors.md](../../clients/patterns/connectors.md)): one file per provider, `catalog/<kind>/<id>.json`, the folder its kind; schema `devagotchi.provider/v1` generated from the types; compiled in; every fact with the vendor's page and the date it was read, what is unconfirmed in `gaps`. Kinds: `dns`, `email`, `sms`, `sign-in`, `payments`, `telemetry`. A vendor in several kinds has one file in each (Amazon SES and SNS, Twilio and SendGrid). | One source for the hub's API, its MCP tools, Cloud Admin, the public site's integrations and the CLI; a provider is added in one file and reviewed in a pull request |
| D2 | **What differs is a field; what cannot be a field is an adapter.** Credentials, where to get them, the call that proves them, SMTP presets, OIDC issuers and scopes, nameserver patterns, OTLP endpoints and headers are data. Record changes at a DNS provider, sending through an HTTP email or SMS API and payment checkouts differ too much: one adapter per provider behind one trait per kind, as billing.md does for payments. | The data never grows a little language; an adapter is plain, tested code |
| D3 | **A connected provider is a row.** Hub domain `apps/hub/src/ops/providers`, prefix `providers_`: `providers_accounts` (kind, provider, label, settings JSON without secrets, each secret sealed under `provider:<account>:<field>` with its hint, when it was last checked and what the check said, which one is in use for its kind) with every connect, check, use and disconnect on the audit chain. Keys go in and never come back. | One vault for every kind instead of a seventh table |
| D4 | **Permissions are `domain:action`, roles are sets of them, and Postgres enforces them too.** Domain `apps/hub/src/identity/authz`, prefix `authz_`: the permissions as data in Rust (a typed `Permission`), `authz_roles` (built-in and custom, hub or tenant scope), `authz_role_permissions`, `authz_grants` (account, role, tenant, who, when, until). One check in Rust (`Authz::can`, from memory, as roles are now) and one in Postgres (`devagotchi.authz_can(permission)`, SECURITY DEFINER, reading `devagotchi.account` set per transaction beside `devagotchi.tenant`), used by row-level security on every staff-read table. `auth_roles` moves into it (operator to Admin, staff to Read-only) and goes. | Checked where the code runs and where the data is; a missed check in Rust still cannot read another tenant's or the service's rows |
| D5 | **Built-in roles, custom roles later the same way.** Hub: Owner (implicit, everything), Admin, Billing, Support, Operations, Read-only. Tenant: Owner, Admin, Member, Billing, Viewer, mapped onto the organisation roles that exist. References: Stripe's dashboard roles, GitHub's organisation and custom roles, AWS IAM's action names. An authorization engine (Cedar, OpenFGA, SpiceDB) is not taken now: role sets fit; relationship-based sharing is reconsidered if sharing between tenants grows. | Industry-standard shape with no new service to run |
| D6 | **OpenTelemetry is the one telemetry standard.** Traces, metrics and logs over OTLP (`opentelemetry`, `opentelemetry-otlp`, `tracing-opentelemetry`), off unless an endpoint is set (`OTEL_EXPORTER_OTLP_ENDPOINT`, or a connected `telemetry` provider); the request id becomes the trace id and each hop a span. RED metrics per route and tool, pool and queue gauges, business counters. The browser reports web vitals and errors first-party, honouring DNT, GPC and the analytics switch. The backend is the operator's choice in the catalog (Grafana Cloud, Honeycomb, Datadog, SigNoz, Sentry, any OTLP collector); the commercial server's own is an OpenTelemetry Collector into Grafana's stack. | One instrumentation, any backend; the daily anonymous report and product analytics stay as they are |
| D7 | **New queries go through SeaQuery** (commercial-launch 2.2) in the new domains from their first line; migrations and policies stay SQL. | The new code adds nothing to the conversion |
| D9 | **Nobody gives what they do not hold** (2026-12-22, R4): a role is made, changed, deleted, given or taken only by someone who holds every permission it holds; the owner holds them all. `support:act-as` is defined for R5 and held by no built-in role, and a custom role may not hold it until R5 builds what it opens. Which endpoint needs which permission is a reviewed table (`authz/matrix/model.rs`), proven over HTTP and in Postgres and written to `docs/roles-and-permissions.md`; a new endpoint fails the proof until it has a row | A staff member who may manage staff cannot raise themself; a permission with nothing behind it cannot wake in an old role later; no endpoint ships without a decision |
| D8 | **The tools a commercial service runs on, chosen:** email Postmark (transactional) with Amazon SES for volume and any SMTP; SMS Twilio (US numbers need 10DLC or toll-free registration first) with Vonage, Telnyx and Amazon SNS; sign-in Google, GitHub, Microsoft, Apple, GitLab and any OpenID Connect; DNS Cloudflare, with Porkbun, Namecheap, GoDaddy, IONOS, Route 53, DigitalOcean and Hetzner; payments Stripe and PayPal (billing.md); telemetry as D6. Each is a catalog entry, recommended first. | Decided once, written where the product reads it |
| D10 | **Proposed, the operator's words of 2026-12-20 (recovered 2026-12-22):** "once they integrate with their respected host provider/domain provider and we will recommend cloudflare and setup an affiliate link for them to ride off". A catalog entry may carry the service's referral link beside its sign-up page. Cloudflare's DNS entry is the first, and it is the recommended entry for its kind. Where a person is sent to get an account (a customer's own domain, [cloud-edition](../../commercial/plans/cloud-edition.md) C15; a self-hoster's setup guide), the link says plainly that it is a referral. The link is a setting of the site, never a default in code, so a white-label site shows its own or none. Not built; the affiliate account is the operator's to open | A recommendation a person follows anyway earns the service something, said openly |

## Milestones

| Id | Milestone | Done when |
|---|---|---|
| P1 | The catalog crate: types, schema, the renderer the API uses, validation tests (folder is kind, file is id, one recommended per kind, every credential a check uses exists, sources dated) | `cargo test -p devagotchi-providers` passes with the schema current |
| P2 | The catalog's entries, each from the vendor's own pages: DNS, email, SMS, sign-in, payments, telemetry (D8) | every entry `docs`-verified or its gaps written |
| P3 | Connected providers: `providers_accounts` under the vault, connect, check (the entry's call), use, disconnect; one typed endpoint and one MCP tool each (U15); audit | tests on Postgres: a key never answered, a wrong key refused by its check, each action on the chain |
| P4 | Cloud Admin → Providers: a tab per kind, recommended first then by name, the connect form drawn from the entry, check and status | looked at by the operator in the local loop |
| P5 | Consumers: mail through the email provider in use (SMTP presets first, then HTTP adapters), sign-in providers from the catalog (replacing the hard-coded guides), SMS for alerts and codes, DNS for 1.8, telemetry for T1 | each consumer's tests pass; the old lists are gone |
| R1 | Permissions and built-in roles as data; `authz_*` tables; `auth_roles` and role links moved in | migration tests: today's operators are Admins, staff Read-only |
| R2 | `Authz::can` and `devagotchi.authz_can`; `devagotchi.account` set per transaction | each built-in role has a test of what it may and may not do, in Rust and in Postgres |
| R3 | Every `is_operator`, `is_staff` and staff wrapper becomes a permission check; measurement tables and plans under row-level security by permission (commercial-launch 3.1) | no call site left; a non-staff account refused at the endpoint and in the database |
| R4 | Cloud Admin → Staff and roles: roles, their permissions, grants with an end date (3.2), custom roles | looked at; a custom role made and used |
| R5 | Tenant roles over the organisation roles; step-up for privileged actions (3.3); support access with consent (3.4) | their own tests |
| T1 | OpenTelemetry in the hub: traces with the request id, RED metrics, logs, OTLP export off by default | a local collector receives a call's trace with its hops as spans |
| T2 | The link, broker and machine engine join the trace | one trace from the AI's call to the machine |
| T3 | The browser's web vitals and errors, first-party | seen in the backend from the local loop |
| T4 | The commercial server's collector and dashboards; alerts to the operator's phone (9.7, 9.8) | a test outage alerts |
| F1 | Feature flags (`.ai/ops/patterns/measurement.md`): `flags_*` in Postgres, the OpenFeature model (key, type, default, rules over an evaluation context, the reason), `Flags::get` from memory, refreshed on change, every change audited; release flags with a remove-by date a repository rule enforces | a flag on for one account changes only that account; each flag tested on and off |
| F2 | Diagnostic levels as ops flags: level 1 for the service, level 2 per account with an end time (replacing the process-wide debug window), level 3 global, audited | an account at level 2 logs at debug alone, and stops at its end time |
| F3 | Cloud Admin → Settings → Flags and the levels | looked at by the operator |
| F4 | The signals of `.ai/ops/patterns/measurement.md` at their owners, and the service's objectives with burn-rate alerts | each signal seen in the backend from the local loop; one alert fired by a test |

Order: P1, P2, P3, R1, R2, P4, T1, F1, F2, R3, P5, R4, F3, F4, T2, T3, R5, T4. Each step is committed with its
tests; nothing a person sees is pushed before the operator has looked at it in the local loop.

## Status

- 2026-12-17: P1 to P4 built (33 entries; `providers_accounts`; Cloud Admin → Settings →
  Providers), R1 and R2 built (`authz_*`, migration 0064; Admin, Billing, Support, Operations,
  Read-only; `Authz::can` and `devagotchi.authz_can` agree for every role and permission in the
  tests; 0056's staff roles moved in). Committed, waiting for the operator's look before main.
  Next: T1, then R3 (the call sites and row-level security by permission).
- 2026-12-21: P5's DNS built (POA&M 96), on branch `dns-records`, not yet on main. The hub's
  `dns` domain reads each of the service's hosts (site, www., app, auth, mcp, api, ops) at the DNS
  provider in use and answers `right`, `missing` or `elsewhere`; `dns_fix` sets them on the
  operator's say (DNS only; a CNAME or proxied record replaced only at a named host; nothing else
  touched; each change on the home tenant's chain). The D2 seam is `dns::zone`, keyed by catalog
  entry and credentials alone, so a customer's own domain (POA&M 97) reuses it; Cloudflare is its
  first adapter, every other DNS entry answers `not_supported` with the records to set by hand.
  The server's address is deploy-time (`DEVAGOTCHI_HUB_PUBLIC_IPV4`, `_IPV6`; `install.sh --ip`);
  `devagotchi hub providers connect` and `devagotchi hub dns status|fix` do the same on the
  server (deploy/SETUP.md steps 5 and 6). Tested on Postgres against a stand-in Cloudflare; not
  yet run against Cloudflare itself, and devagotchi.com's records are not yet set through it. Next:
  the Cloud Admin screen (`/cloud/settings/dns`), then the commercial server's records.
- 2026-12-21: the hub's DNS domain is on main (c6cab96b, acd923b4). The Cloud Admin screen built,
  on branch `dns-screen`, not yet on main: Settings › DNS (`apps/web/src/routes/(cloud)/cloud/settings/dns/`,
  `service:read`, after Updates) says in one line whether every address is right, how many need a
  change, or why the provider was not read with its next step (Providers, or Check again); shows the
  provider, the domain (a pending zone explained: its nameservers do not point there yet) and the
  server's address; lists each host with what it is for in plain words, its state, what it points at
  now and should, and for one pointing elsewhere why and that fixing it moves the address to this
  server. Fix (all, or one host) opens a confirmation that lists every create, update and delete
  exactly, with a box per replacement unticked until chosen; after it, what changed and what the hub
  left with why, over the new answer. Staff with `service:read` alone see it and change nothing. The
  Overview's domain step now reads `dns_get`: ready when the service has its own hosts and every one
  is right, leading to Settings › DNS otherwise. ColdLight gained a Checkbox primitive for the
  replacements. Tested in the UI's unit tests and Storybook (every state, 390 px and 1280 px); not
  yet seen against a hub and Cloudflare. Next: run it on the commercial server and set
  devagotchi.com's records through it.
- 2026-12-21: POA&M 101 built, on branch `integrations`, not pushed. How an integration is built
  is written down ([integration.md](../patterns/integration.md)): the entry is data with the
  vendor's catches in `requirements` and `verification.gaps`; every call goes through one
  `providers::vendor::Vendor` (the entry's origin only, the credentials as the entry carries
  them, SigV4 with AWS's test vectors, throttled calls tried again within bounds, every secret
  scrubbed), which the providers' check now uses too (it had refused every check path with a
  query, so Namecheap's, GoDaddy's and Route 53's checks could not pass); `dns::zone::Adapter` is
  the kind's one trait, opened with the entry and its credentials alone; the act
  (`dns::act`) is apart from whose names they are, so POA&M 97 reuses it with a customer's
  credentials and chain. Every DNS entry has an adapter: Cloudflare, DigitalOcean, GoDaddy
  (Domains v3), Hetzner (Cloud API record sets and actions), IONOS, Namecheap (a whole-domain
  rewrite, refused for a record it cannot carry over), Porkbun and Route 53, each from its
  vendor's own documentation read 2026-12-21 (URLs in each adapter and stand-in). One
  conformance suite runs every adapter against a stand-in of its vendor's documented answers
  (`dns/tests/conformance.rs`, `stand_in/`), and each vendor's catch has its test (`limits.rs`).
  The fix's steps are said in plain words as they happen and streamed to Cloud Admin › Settings
  › DNS over server-sent events on `dns_fix` itself (`Accept: text/event-stream`), where they fill
  a step list while it runs, and are kept in the answer. None of the seven new adapters has been
  run against its vendor, and no catalog entry is `ci`-proven. Next: each against a real account
  (sandbox accounts where the vendor has them: Namecheap's, Porkbun's), then POA&M 97 on the same
  adapters.

- 2026-12-22: R3 (but row-level security) and R4 built, on branch `rbac-proven` over ADR 0011's
  routing (b860300e), not pushed. **The matrix:** every typed endpoint (87) has a decision in
  `authz/tests/matrix.rs` (anyone 4, an account 49, a permission 33, an app's API key 1);
  `authz::tests::proof` calls each one over HTTP as a signed-out caller, a customer, each built-in
  role and the owner, with the panel's own session beside theirs (696 calls) and holds the
  answers to it, checks `devagotchi.authz_can` against it for every caller and permission, and
  keeps `docs/roles-and-permissions.md` current. Its first run found three decisions to correct
  (the consent screen and the site's knowledge answer signed out; `connections_call` takes an API
  key alone). **R3:** the one gate is `authz::http` (`allowed`, `can`, `holds`, `on_staff`; moved
  from `tenancy::console::http`); `HubConfig::is_operator`, `is_staff`, `holds_role` and the role
  cache (`know_role`, `know_roles`), `Hosting::is_operator`, `tenancy::web::roles::is_staff` and
  `Accounts::remove_role` are gone; every caller asks a permission (Cloud Admin's endpoints, DNS,
  updates, settings, the session's `staff`/`operator`/`permissions`, the account page's link, the
  landing, the page bar's staff visit, update alerts, the old `/operator` page's changes, and
  ADR 0011's routing: Settings › Domains (`hosts/http.rs`), the panel's session at sign-in and on
  each request (`HubSignIn::on_staff`, `tenancy::web::roles::runner`)). Who is on the staff is
  one answer, `Authz::on_staff`: on a hosted hub, holding a permission. The edition's
  `HubHandle::operator` now means "holds every permission a role can hold"; editions move to
  `HubHandle::permitted`. Row-level security by permission on the measurement tables and plans
  (the rest of R3) is not built. **R4:** the authz domain's typed endpoints (`authz_roles_get`,
  `authz_role_make`, `authz_role_edit`, `authz_role_delete`, `authz_staff_get`, `authz_grant`,
  `authz_revoke`; `tenancy_role_remove` and the console's staff list are gone into them); Cloud
  Admin › Customers › Staff (each role with who gave it, since and until when, given for good or
  until a day, taken away, one-time links) and › Roles (every role with its permissions in plain
  words by area; a role of the service's own made, changed, deleted once nobody holds it); every
  change on the home tenant's chain (`authz.granted`, `authz.revoked`, `authz.role_made`,
  `authz.role_changed`, `authz.role_deleted`). Tested on Postgres (`authz::tests::screens`: a
  custom role made, used, kept while held, changed, deleted; a grant until a time stopping in the
  hub and in Postgres; no escalation; the staff member's own space kept) and in the UI's tests and
  stories. Not yet looked at by the operator in the local loop.
- R5 adds, on the `support:act-as` seam: a ticket id and a reason required to start; read-only
  unless the customer allows more; a time box that ends by itself; the customer told and shown it
  while it lasts; every step on both chains (the customer's and the home tenant's); and the
  permission offered to a custom role only then.
- 2026-12-22: T1 built and the start of F4, on branch `observability`, not pushed. One logging
  setup (`ops/observe`): every event to the JSON-lines file a day and to standard error, plain
  on a terminal and JSON lines under systemd or Docker (`log.level`/`DEVAGOTCHI_LOG`,
  `log.format`/`DEVAGOTCHI_LOG_FORMAT`), the request id on each line inside a request, and every
  field scrubbed of secrets and email addresses (a test fails if a known secret reaches a line);
  the start-up words as they were, the ready line byte for byte on a terminal; the hub's
  `eprintln!` outside identity, authz and tenancy replaced. Each request has an id (a trusted
  proxy's `x-request-id` or `traceparent`, else the trace's own id), a span with its route
  template, method and status, the id in `x-request-id`, and `http.server.request.duration`; an
  MCP call is a span under its request's. OpenTelemetry traces, metrics and logs go over
  OTLP/HTTP when `otel.endpoint` (`OTEL_EXPORTER_OTLP_ENDPOINT`, keys in
  `OTEL_EXPORTER_OTLP_HEADERS`) is set or a telemetry provider is in use, on the hub's own
  `reqwest` (no new HTTP client in deny.toml's terms); a test with a stand-in collector sees a
  request's trace continue its caller's, the MCP span under it, the RED and tool metrics and the
  call's log line in its trace. F4's signals at their owners: MCP tools and sessions, each query,
  the pool and retries (`platform/store/src/metrics.rs`, from sqlx's own timings), vendor calls,
  errors by code at the audit chain, the process and runtime, the build (measurement.md's table
  says which file). One envelope (`devagotchi_contracts::Envelope`, measurement.md) on signals
  (keys version 1 gained) and on the daily report, now version 2 with the install's random id,
  channel, boards and errors by code; the receiving hub keeps each report's install and Cloud
  Admin › Installation › Installs reads them (`ops_installs_get`, `service:read`; POA&M 62).
  The operator agreed to that pseudonymous id on 2026-12-22 ("anonymous the user itself but
  collect their stats and metadata") with its protections: `/admin/telemetry` shows it in full
  with what it is and is not tied to, and its owner replaces it there behind the page's own
  confirm step or with `ops_telemetry_install_reset` (`settings:manage`, on the audit chain);
  reports already made keep theirs. The 24-hour hold and the off switch are as they were.
  Not yet: F2's levels as flags, T2 (link, broker and machine spans), the connections gateway's
  and sign-ins' outside calls, `devagotchi.ui.interaction`, the ClickHouse export's envelope
  (AgenticFF's repository), burn-rate alerts. Not run against a real collector or Grafana.

- 2026-12-22: F1 built with ADR 0027's 0027-a and -b, on branch `flags`, not pushed. The hub's
  `flags` domain (`apps/hub/src/ops/flags/`, `flags_rules`, migration 0072): flags declared as data
  by their owners (`notify.push`, `analytics.dashboards`, `tenancy.own_domains`,
  `dns.untried_adapters`, release flags until 2027-01-31: off on the hosted service's `main` and
  `release` builds, on in development and CI builds and on a self-hosted hub); rules staff set over
  an evaluation context (account, tenant, role, plan, edition, host, channel), first match wins;
  `Flags::get` from memory with OpenFeature's value, variant and reason, refreshed on
  `devagotchi_flags_changed` (LISTEN/NOTIFY); changes only through settings' save path
  (`settings::service::save_flag`, `settings:manage`, `flags_set`), `flags.changed` on the chain;
  `flags_list` for staff. The gates' refusals declared once (`devagotchi_contracts::GateRefusal`:
  `not_available` 404, `turned_off` 503, `not_in_plan` 403, `plan_limit` 403), `Endpoint` gained
  `flag` and `entitlement`, the access matrix a flag and an entitlement column, proven both ways
  (`authz::tests::proof`). The first ops flag: who may sign up, `tenancy.sign_up` (`nobody`,
  `invite_only`, `waiting_list`, `open`; nobody on a self-hosted hub, invite only on the hosted
  service's builds, open in development and CI), read through `tenancy::access::Admission`; the
  setting of that key and the site's `early_access.mode` are gone, a chosen rule moved into the
  flag by migration 0072, `DEVAGOTCHI_HUB_SIGN_UP_START` takes the flag's words. Not yet: F2, F3,
  the targeting key (0027-d).

- 2026-12-23: ADR 0027's 0027-c built, on branch `one-answer`, not pushed. `identity_session_get`
  (`identity/answer/`) answers every signed-in caller's `permissions` (a generated `Permission`
  type), the value of every flag the UI is given (`flags`, through `Flags::get`, signed out
  included) and `entitlements` (empty until 0027-e). The UI's root layout reads it once
  (`apps/web/src/routes/access.svelte.ts`) and again on `access.changed`, which grants, revokes, a
  role's change, a role link spent and a plan set append to the account's stream, and which a
  flag's change sends to every open stream; `events_list` asked as `text/event-stream` is the
  stream, live (`events/live/`, E3's first part). The access matrix's decisions moved out of the
  tests (`authz/matrix/model.rs`) so the generator writes each endpoint's `needs`; each page's
  `meta.ts` declares `access` and `flag`, held to its endpoints by `apps/web/src/routes/pages.test.ts`.
  Billing's presence (`Extensions::with_billing`) and the setup guide's steps and count are
  `tenancy_service_get`'s (`billing`, `setup`), no longer a folder glob or `setup.ts`.

- 2026-12-23: F3's flags page and ADR 0027's 0027-f built, on branch `flags-activity`, not pushed.
  Cloud Admin › Settings › Flags (`service:read` reads, `settings:manage` changes): `flags_list`
  answers each flag's value for the reader and for someone signed out, what it ships with on each
  edition, a release flag's last day and whether it is due within 14 days or past, who changed it
  by name, and the latest `flags.changed` steps of the home tenant's chain; a rule is added,
  changed, moved or removed through the page's own confirm step (a before and after of the rules);
  a flag with a page of its own (`Flag::home`: the sign-up rule's is Sign-ups) is shown with the way
  there and refused by `flags_set` (`changed_elsewhere`). Activity on real data
  (`ops_insights_get`): visits, the sign-up milestones (made, secured, waiting, admitted, first
  machine, first command, first board), accounts made by day, and what the spaces used (calls,
  failures, time, by day, plan and tool, and each space's own for `customers:read`), every count
  held to the display rules in the engine (`ops/analytics/display/`, ADR 0027 point 5: a group of
  fewer than 5 reads fewer than 5, and a count that would let one be worked out from a total is
  withheld beside it). Finished, its release flag `analytics.dashboards` went with its declaration
  and its tests. Not yet: F2, the per-id journey (`insights:journey`, waits on 0027-d's analytics
  id), the display rules on Installs and on the old `/operator/analytics` page.
- 2026-12-23: F2 built, and the measurements' screens (the operator: "clear RBAC/feature flag
  enforced UI for measurements, debugging, so we can optimize and make sure this is all faithfully
  getting built"), on branch `ops-measure`, not pushed. The hub measures itself with no outside
  collector: the instruments always exist and an in-process OpenTelemetry reader keeps each minute
  in Postgres (migration 0074, `observe_minutes` 2 days, `observe_hours` 35 days), each request's
  trace is collected in its root span and kept by its level (`observe_traces`, 3 days), each refusal
  and failure with its request id (`observe_errors`, 14 days). Cloud Admin › Service (release flag
  `observe.screens`): Health (requests, failures and p50/p95/p99 per route and MCP tool over 1 h, 24
  h, 7 d; the six objectives of measurement.md over 28 days with their error budgets and the last
  hour's burn, the machine one marked not measured; the store, outside calls, the processes), Errors
  (by code over time, newest first, a search by request id), A request (the trace as a waterfall,
  ColdLight's new `Waterfall`, which `/ops/calls` now draws its hops with too, and the log lines) and
  Diagnostics (F2's levels: level 1 the ops flag `observe.service`, which pauses the export live;
  level 2 per account at most 24 h, a person's dev stats or support's for a customer, on the chain,
  that account alone at debug; level 3 at most 1 h by `service:manage`). Six endpoints, each with
  its matrix row. Not yet: row-level security on these tables, burn-rate alerts (F4), T2's spans.
- 2026-12-23: the domain understood, and more DNS hosts (POA&M 256 to 260; the operator: "properly
  set up and even understand the domain assigned to it ... proper API and broker/connector for the
  big registrars out there and cloudflare"), on branch `domain-understood`, not pushed. The hub's
  `dns::domain` finds who answers a domain's DNS (its NS records through the one resolver,
  `tenancy::address::lookup`, matched to each DNS entry's `nameservers` patterns, or a registrar's
  own DNS) and where it is registered and until when (RDAP: IANA's bootstrap registry, RFC 9224,
  then the registry, RFC 9082 and 9083), matched by IANA Registrar ID to a registrar catalog
  (`services/ops/providers/registrars/`, `devagotchi.registrar/v1`: the page where nameservers are
  changed; Squarespace Domains with no DNS API), and says the next step with its pages:
  `dns_domain_get`, `devagotchi hub dns domain`, Settings › DNS's "Your domain" card. D2 grows a
  token auth (`Auth::Oauth2Token`: client credentials, or a service account's JWT) for the vendors
  that take one, and adapters for Gandi, Name.com, Akamai Cloud (Linode), Vultr, Google Cloud DNS
  and Azure DNS (Dynadot, NameSilo, OVHcloud, DNSimple, deSEC, Bunny and Vercel in progress), each
  passing the conformance suite against its stand-in, each claim now run per vendor and naming all
  that fail. An adapter is released by its `proof.json` (a passing `devagotchi hub dns prove` run
  against the real vendor, which `tests/dns_live.py` records for the operator; Cloudflare's says it
  was released on 2026-12-21 without one), no longer by a fixed list. Not run against any real
  registry, resolver or vendor account. Next: the operator's proof runs, and the setup guide, the
  deployment view and a space's own domain reading the answer (260).

## Non-goals here

A tenant connecting its own providers (the connections gateway keeps that); usage-based billing;
a policy language; replacing the daily anonymous report or first-party analytics.
