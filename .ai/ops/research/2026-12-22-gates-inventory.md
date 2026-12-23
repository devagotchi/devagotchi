---
status: active
category: ops
type: research
updated: 2026-12-22
---

# Gates inventory, 2026-12-22: who may, what is on and what the plan includes, screen by screen and endpoint by endpoint

The evidence for [ADR 0027](../decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md)
(proposed). The operator, 2026-12-22: "are we ensuring that UI that should be feature flagged vs RBAC
enforced properly created?". Read from `main` at `d31541cc`, and where a row says so from the branches
in flight: `onboarding` (`2f554b02`, ADR 0020's claim, sign-up and invites) and `observability`
(`e68b906e`, the install id and Installs). Nothing was built or run for this page: every "today" is
from reading the code, and the two mismatches in gap 5 are read, not seen.

## The gaps, first

1. **No flag exists.** Not one flag, release or ops, in the tree. What switches behaviour is a
   setting or a deploy variable, each read its own way: the sign-up rule (`tenancy.sign_up`),
   `analytics.enabled`, `telemetry.receive`, `tenancy.anonymous_connect`, `DEVAGOTCHI_CUSTOM_DOMAINS`,
   the dev-stats window. devagotchi.com follows `main` ([ADR 0010](../../deployment/decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md))
   and work lands on `main` the same day (AGENTS.md), so whatever is unfinished is on devagotchi.com
   unless something hides it. Unfinished there today: Activity's dashboards without real figures
   (POA&M 110), a space's own domain (C15: tested against stand-ins only; POA&M 44, 97), seven of the
   eight DNS adapters (none run against its vendor), push on a real phone (POA&M 14), Overview › Setup's
   "search" step (the hub cannot check it), and on `observability` the Installs page.
2. **One switch, read three ways: who may sign up.** The engine's rule is `HubConfig::sign_up()`, the
   choice saved in Cloud Admin over the site file's (`engine/hub/src/config/live/mod.rs:48`). The
   landing's plans band reads the site file's `early_access.mode` directly
   (`engine/hub/src/site/web/landing/plans.rs:61`), so a choice saved in Cloud Admin does not reach its
   early-access line. The sign-in page offers its Sign-up tab by the edition, `takes_strangers()`
   (`engine/hub/src/identity/web/sign_in.rs:243`), not by the rule: on `onboarding`, with sign-ups
   `closed`, the tab is offered and its form is then refused `sign_up_closed`.
3. **Entitlements are five plan-limit keys.** `projects`, `machines`, `clients`, `usernames`,
   `domains` (`engine/hub/src/site/model.rs:274`), set by the site's plans (the default site has one,
   Free: projects 1, usernames 0, domains 0) or a hosted edition's `PlanPolicy`
   (`engine/hub/src/extensions.rs:38`). The address page already renders the engine's offer, the
   model to copy: `OfferState` is `not_offered`, `paid` (with the plans address), `open` or `full`
   (`tenancy_address_get`). But the refusal is `plan_limit` both for "your plan does not include it"
   and "you hold all it gives", and brand sections and white label have no key at all (C11 not started).
4. **The access matrix covers the typed API only.** 95 typed endpoints each have a reviewed row
   (`engine/hub/src/authz/tests/matrix.rs`), proven over HTTP for every role and in Postgres. Beside
   them, 232 literal routes in 43 files are gated by other mechanisms with no row: the hub's own
   settings pages (`/admin/*`, `settings:manage` through `settings::web::owner::required`), the old
   operator page (`/operator/*`, `on_staff` and a permission), the older server-rendered app
   (`/app/*`, `/approvals*`), organisations (`/orgs/*`, `/api/v1/orgs/*`, their roles), AgenticFF's
   `/api/v1/*` (token scopes and its policy), `/mcp` (bearer token scopes), and joining and linking.
5. **Cloud Admin's page-to-permission map is the UI's own, and it is wrong twice.** Each page's
   `access` is written in its section's `meta.ts`; nothing ties it to the endpoints the page reads.
   Overview › Summary opens on `service:read` but reads `tenancy_console_get` (`customers:read`) and
   `tenancy_usage_get` (`insights:read`) in one `Promise.all`
   (`ui/src/routes/(cloud)/cloud/overview/service/+page.svelte`), so a Support member (no
   `insights:read`) and an Operations member (no `customers:read`) land on a refusal as their first
   page of Cloud Admin. And Operations holds `service:manage` ("who may sign up") but cannot open
   Sign-ups (`customers:read`), the only screen that changes it.
6. **The UI types the permissions by hand.** `Permission` and `everyPermission`
   (`ui/src/routes/(cloud)/section.ts`, 19 entries) are written, not generated; `invites:manage`
   (`onboarding`) has to be added there by hand.
7. **The UI decides the edition and the setup's state.** Overview decides "this edition has Billing" by
   whether the build holds a `billing/` folder (`import.meta.glob`, `overview/service/+page.svelte:16`,
   and the Setup page's payments step), and `ui/src/routes/(cloud)/cloud/setup.ts` computes each
   setup step's readiness: derived state, which accepted ADR 0024 point 4 gives to the engine.
8. **The one answer is a third of one.** `identity_session_get` gives `signed_in`, `name`, `staff`,
   `operator`, `settings` and, for staff only, `permissions` (`engine/hub/src/identity/http.rs:93`).
   No flags, no entitlements. Each shell reads it on its own (`(app)/+layout.svelte`,
   `(cloud)/+layout.svelte`), and Home reads it again for its greeting.
9. **Measurements are shown with no display rule.** Activity's top lists and breakdowns show a group
   of one; Installs (`observability`) shows each install by the first 8 characters of its id and
   every breakdown at any size. No view of one person exists, and no permission is named for one.
10. **The operator's own journey, and M1's, is not measured.** Milestones are never written for the
    home tenant (`engine/hub/src/ops/analytics/funnel.rs`, "Never for the home tenant"), and none of
    M1's steps but the first machine is a milestone: not the claim, the built-in password, the master
    account, the first AI connection, the first approval or the first invited sign-up.
11. **Pages shown on hubs that do not serve them.** Installs (`observability`) is in every hub's
    Cloud Admin for `service:read`, though only a hub with `telemetry.receive` on gets reports (its
    answer says `receiving`; the menu does not ask). Activity counts only on a hosted hub with
    `analytics.enabled`; its page is shown either way.
12. **Two words for one field.** Eleven answers say `can_change`; `providers_list` says `may_change`.
    For ADR 0024's names batch (POA&M 112).

What is right and stays: every Cloud Admin page that changes data takes "may this caller change it"
from its own answer (`can_change`), the address page renders the engine's offer, the menu and the
tabs show only pages whose permission the session holds and the engine checks every call again, and
apart from gap 7's two files no role or edition is compared in a Svelte file outside the two shells
(`(app)/shell.ts`, `(cloud)/section.ts` and their layouts).

## How to read the tables

- **Gate today:** what the engine checks: `anyone`, `account` (any signed-in account, its own
  things), a permission (`service:read`), `key` (an app's API key), or the mechanism of a route
  outside the matrix.
- **Release, Ops, Entitlement:** whether ADR 0027 would put it behind a release flag (unfinished,
  removed by a date), an ops flag (a kept switch) or an entitlement (what the plan or edition
  includes). `—`: none. A *candidate* is this page's reading for the operator to confirm.
- **UI's own rule:** whether a Svelte file decides showing or hiding by its own rule rather than from
  the engine's answer.

## 1. The app: a person's own space

Navigation from `ui/src/routes/(app)/<domain>/meta.ts` (ui.md U3), shown to everyone signed in.

| Entry (order) | Route folder | Reads | Gate today | UI's own rule | Release | Ops | Entitlement |
|---|---|---|---|---|---|---|---|
| Home (0) | `(app)/home/` | `identity_session_get`, `machines_list`, `ops_tokens_get`, `identity_apps_list`, `connectors_list`, `asks_list`, `identity_profile_get`, `notify_push_get`; `machines_approve` | account | none | — | — | — |
| Asks (1) | `(app)/asks/` | `asks_list`, `notify_push_get`; `machines_approve` | account | none | — | — | — |
| Projects (2): board, ticket, approvals | `(app)/agenticff/` | the 8 `agenticff_*` | account, then AgenticFF's policy per board | none | — | — | `projects` (count; Free 1; `plan_limit` at a board's bind) |
| Machines (10): Add a machine | `(app)/machines/add/` | `machines_add`, `machines_ready_get` | account | none | — | — | `machines` (count; the config's quota unless a plan sets it) |
| Apps (20) | `(app)/apps/` | `identity_apps_list`, `identity_app_scopes_set`, `identity_app_end` | account | none | — | — | `clients` (count) |
| Connections (30) | `(app)/connections/` | `connections_list`, `connections_add`, `connections_remove` | account | none | — | candidate: the connections gateway's kill switch | none today |
| Notifications (30) | `(app)/notify/` | `notify_push_*` (4) | account | none | candidate: until a push is proven on a real phone (POA&M 14) | — | — |
| Ops (90): Tokens, Calls; the dev-stats drawer in the layout | `(app)/ops/`, `(app)/+layout.svelte` | `ops_tokens_get`, `ops_call_get`, `ops_tool_lists_get`, `ops_dev_stats_*`, `ops_diagnostics_export` | account | the drawer shows when `ops_dev_stats_get` says on: the engine's | — | diagnostic level 2, per account with an end time (F2; today one switch opens a process-wide window, measurement.md) | — |
| Requests (100) | `(app)/input/` | `input_get`, `input_submit` | account | none | — | — | — |
| Feedback (110) | `(app)/feedback/` | `feedback_get` | account | none | — | — | — |
| Welcome (no entry; the profile gate) | `(app)/welcome/` | `identity_profile_*`, `identity_username_check` | account | none | — | — | the age a plan asks for (`onboarding`: 16 on a plan the site marks `free`, else 18) |
| Your menu: Cloud Admin, Your account, Hub settings | `(app)/shell.ts` (`menuOf`) | `identity_session_get` | `staff` = `Authz::on_staff`; `settings` = `settings:manage` with passkeys (`engine/hub/src/settings/web/owner.rs:59`) | reads the engine's booleans | — | — | — |
| A domain for staff only | `(app)/shell.ts` (`shownTo`), `(app)/domain.ts` (`audience`) | — | — | `audience: "staff"` is declared in the UI; no domain uses it today | — | — | — |

## 2. Account, sign-in and the flows

| Screen | Where | Reads | Gate today | UI's own rule | Release | Ops | Entitlement |
|---|---|---|---|---|---|---|---|
| Your address: the space's addresses, a username, an own domain | `ui/src/routes/account/address/` | `tenancy_address_get`, `tenancy_username_take`, `tenancy_domain_add`, `_check`, `_set`, `_remove` | account; `plan_limit` past the plan's `usernames` or `domains` | none: it renders `OfferState` and the plans link from the engine (the model) | the own domain, until run against a real domain, DNS and certificate (C15) | `DEVAGOTCHI_CUSTOM_DOMAINS` (on-demand TLS) | address kind, `usernames`, `domains` (section 7) |
| Move a guest into your account | `ui/src/routes/account/move-guest/` | `identity_move_guest_*` | account | none | — | — | — |
| Your account (server-rendered) | `/account`, `/app/me` | — | account | — | — | — | — |
| Connect an AI app | `ui/src/routes/connect/` | `connectors_list` | anyone; on a hosted hub with `tenancy.anonymous_connect`, Connect makes an account | none | — | the sign-up rule and `anonymous_connect`, read as one answer | — |
| Approve an app (OAuth consent) | `ui/src/routes/oauth/authorize/` | `identity_consent_get` | anyone (the consent itself needs a sign-in) | none | — | — | `clients` when the app is approved (`plan_limit`, `engine/hub/src/identity/web/oauth.rs:393`; the device code flow the same, `device.rs:419`) |
| Sign in, sign up (server-rendered) | `/auth/login`, `engine/hub/src/identity/web/sign_in.rs` | — | anyone | the Sign-up tab by edition, not by the rule (gap 2) | — | the sign-up rule; each sign-in method (settings) | — |
| Claim the hub | `/claim`: server-rendered on main; the app's page on `onboarding` (`ui/src/routes/claim/`) | `identity_claim_get`, `identity_claim`, `identity_master_make` (`onboarding`) | anyone while unclaimed: one hour, once (ADR 0020, on `onboarding`) | none | — | — | — |
| Sign up | `onboarding`: `ui/src/routes/signup/` | `identity_sign_up_get`, `identity_invite_check`, `identity_sign_up` | anyone; `closed` refuses `sign_up_closed` unless a live invite | `sendable` uses the engine's `mode` | — | the sign-up rule (ADR 0027's first ops flag) | the invite's plan or early-adopter grant (POA&M 98) |
| Device code, email links, password reset, passkeys, providers | `/device`, `/auth/email*`, `/auth/password/*`, `/passkey/*`, `/auth/provider/*` | — | anyone, in their flows | — | — | each method on or off (settings) | — |

## 3. Cloud Admin

The shell is `ui/src/routes/(cloud)/+layout.svelte`: signed out is asked to sign in, someone not on
the staff is told so, and a page whose `access` the session's permissions do not hold says so
(`opens`, `section.ts`). Sections and pages from `(cloud)/cloud/<section>/meta.ts`. "Matches" says
whether the page's `access` covers every endpoint the page reads, by the matrix.

| Section › page (order) | Route folder | `access` | Reads, and what each needs | Matches | Release | Ops | Entitlement, edition |
|---|---|---|---|---|---|---|---|
| Overview › Summary (0) | `overview/service/` | `service:read` | `tenancy_service_get` `service:read`; `tenancy_console_get` `customers:read`; `tenancy_usage_get` `insights:read`; `dns_get` `service:read` (failure tolerated) | **no**: Support and Operations are refused (gap 5) | — | — | "has Billing" by a folder glob (gap 7) |
| Overview › Setup | `overview/setup/` | `service:read` | `tenancy_service_get`, `dns_get` | yes | the "search" step (`ready: null`) | — | the payments step by a folder glob; readiness in `setup.ts` (gap 7) |
| Sign-ups › Waiting list (5) | `signups/waiting/` | `customers:read` | `tenancy_console_get` `customers:read`; `tenancy_admit` `customers:manage`; `tenancy_sign_up_set` `service:manage` | partly: Operations' `service:manage` has no screen | — | the sign-up rule is the switch this page sets | — |
| Sign-ups › Invites (`onboarding`) | `signups/invites/` | `customers:read` | `tenancy_invites_list` `customers:read`; `tenancy_invite_make`, `_revoke` `invites:manage` | yes | — | — | each invite's plan or early-adopter grant: an entitlement override with an end (POA&M 98) |
| Customers › Accounts (10) | `customers/accounts/` | `customers:read` | `tenancy_console_get`; `tenancy_admit`, `tenancy_plan_set` `customers:manage` (`can_change`) | yes | — | — | a customer's plan, basis, cohort and end: the entitlements' source |
| Customers › Staff | `customers/staff/` | `staff:read` | `authz_staff_get`; `authz_grant`, `_revoke`, `tenancy_role_link_make` `staff:manage` | yes | — | — | — |
| Customers › Roles | `customers/roles/` | `staff:read` | `authz_roles_get`; `authz_role_make`, `_edit`, `_delete` `roles:manage` | yes | — | — | — |
| Revenue › Plans & prices (20) | `revenue/plans/` | `billing:read` | `tenancy_plans_get`; `tenancy_plans_set` `plans:manage` | yes | — | — | billing is an edition's (the cloud lays its payments page over this section) |
| Activity › Visitors and sign-ups (30) | `insights/overview/` | `insights:read` | `ops_insights_get` | yes | candidate: the dashboards without real figures (POA&M 110) | counts only with `analytics.enabled` on a hosted hub; shown either way (gap 11) | — |
| Content › Posts, Guides, Help, Videos (40) | `content/[tab]/` | `content:read` | the 8 `content_*`: `content:read`, changes `content:manage` (`can_change`) | yes | — | — | — |
| Installation › Installs (45, `observability`) | `installation/installs/` | `service:read` | `ops_installs_get` `service:read` | yes | while `observability` lands | `telemetry.receive`: the page shows on every hub (gap 11) | — |
| Settings › Service (90) | `settings/service/` | `service:read` | `settings_list`; `settings_save` `settings:manage` (`can_change`) | yes | — | where the ops flags would be changed (F3: Settings › Flags, not built) | — |
| Settings › Providers | `settings/providers/` | `providers:read` | `providers_list`; the rest `providers:manage` (`may_change`) | yes | — | — | — |
| Settings › DNS records | `settings/dns/` | `service:read` | `dns_get`; `dns_fix` `service:manage` | yes | candidate: an adapter not yet run against its vendor | — | — |
| Settings › Domains | `settings/domains/` | `service:read` | `hosts_list`; `hosts_add`, `_check`, `_remove` `service:manage` | yes | — | — | — |
| Settings › Updates | `settings/updates/` | `service:read` | `updates_get`; `updates_set`, `_act` `service:manage` | yes | — | — | — |
| Settings › Sign-in, Email, Measurements, All hub settings | `/admin#…`, served by the engine | `settings:manage` | `/admin` needs `settings:manage` and passkeys | yes | — | — | — |
| Not built | Settings › Flags (F3), Instances (POA&M 60), Journeys | — | — | — | — | — | — |

## 4. The public site

Served by the engine (`engine/hub/src/site/web/`, the content domain's `content/web/`), anyone.

| Page | Gate today | UI's own rule | Release | Ops | Entitlement |
|---|---|---|---|---|---|
| Landing `/` with its plans band | anyone | the early-access line reads the site file, not the rule (gap 2); the Free plan's "Get started" is shown whatever the rule | — | the sign-up rule | the plans as the site lists them |
| `/pricing` | anyone | — | — | — | the tiers (section 7), from the same source as the entitlements |
| `/blog`, `/guides`, `/help`, `/videos`, `/tags/{tag}`, `/feed.xml` | anyone; drafts `content:read` | — | publishing is `content:manage`'s | — | — |
| `/docs`, `/privacy`, `/terms`, `/support`, `/llms.txt`, `/llms-full.txt`, `/robots.txt`, `/sitemap.xml` | anyone | — | — | — | — |
| `/.well-known/devagotchi.json` | anyone; it says the edition and, on a hosted hub, the rule (`HubConfig::sign_up()`) | — | — | the sign-up rule | — |
| `/offers/{token}` | the offer's token | — | — | — | the offers an edition's network makes (C11) |

## 5. The typed API: the matrix's 95 endpoints, by group

From [docs/roles-and-permissions.md](../../../docs/roles-and-permissions.md) (generated from the
matrix). In flight: `onboarding` adds 12 (the claim, the master account, sign-up, invites, the
built-in account's view, the propagation offer) and the permission `invites:manage`; `observability`
adds `ops_installs_get` (`service:read`).

| Group | Endpoints | Needs | Release | Ops | Entitlement |
|---|---|---|---|---|---|
| The AI clients' catalog | `connectors_list` | anyone | — | — | — |
| Who the browser is; consent | `identity_session_get`, `identity_consent_get` | anyone | — | — | the one answer grows here (ADR 0027 point 2) |
| A person's own account | 12: `identity_move_guest_*` (2), `identity_profile_get`, `_set`, `identity_username_check`, `identity_security_get`, `identity_session_end`, `identity_sessions_end_others`, `identity_password_change`, `identity_apps_list`, `identity_app_scopes_set`, `identity_app_end` | account | — | — | `clients` |
| A person's own calls and tokens | `ops_tokens_get`, `ops_tool_lists_get`, `ops_call_get`, `ops_dev_stats_get`, `_set`, `ops_diagnostics_export` | account | — | diagnostic levels (F2) | — |
| The service's measurements | `ops_insights_get` | `insights:read` | POA&M 110's dashboards | `analytics.enabled` | — |
| Machines | `machines_add`, `_ready_get`, `_list`, `_waiting_get`, `_approve` | account | — | — | `machines` |
| Connections | `connections_list`, `_add`, `_remove`; `connections_call` | account; `connections_call` an API key | — | a kill switch | — |
| Notifications | `notify_push_get`, `_subscribe`, `_unsubscribe`, `_test` | account | real phones (POA&M 14) | — | — |
| Boards and approvals | the 8 `agenticff_*` | account | — | — | `projects` |
| Knowledge | `knowledge_list` | anyone | — | — | — |
| Asks and requests | `input_get`, `input_submit`, `asks_list` | account | — | — | — |
| Feedback, activity | `feedback_get`, `events_list` | account | — | — | — |
| A space's addresses | `tenancy_address_get`, `tenancy_username_take`, `tenancy_domain_add`, `_check`, `_set`, `_remove` | account | own domains (C15) | `DEVAGOTCHI_CUSTOM_DOMAINS` | address kind, `usernames`, `domains` |
| Providers | `providers_list`; `_connect`, `_check`, `_use`, `_disconnect` | `providers:read`; `providers:manage` | — | — | — |
| Settings | `settings_list`; `settings_save` | `service:read`; `settings:manage` | — | ops flags are changed through this save path | — |
| Updates | `updates_get`; `updates_set`, `_act` | `service:read`; `service:manage` | — | — | — |
| DNS | `dns_get`; `dns_fix` | `service:read`; `service:manage` | adapters unrun | — | — |
| The service's names | `hosts_list`; `hosts_add`, `_check`, `_remove` | `service:read`; `service:manage` | — | — | — |
| The console | `tenancy_usage_get` `insights:read`; `tenancy_console_get` `customers:read`; `tenancy_admit`, `tenancy_plan_set` `customers:manage`; `tenancy_sign_up_set` `service:manage`; `tenancy_plans_get` `billing:read`; `tenancy_plans_set` `plans:manage`; `tenancy_service_get` `service:read`; `tenancy_role_link_make` `staff:manage` | as listed | — | `tenancy_sign_up_set` becomes the sign-up flag's change | plans are the entitlements' source |
| Roles and staff | `authz_roles_get`, `authz_staff_get`; `authz_role_make`, `_edit`, `_delete`; `authz_grant`, `_revoke` | `staff:read`; `roles:manage`; `staff:manage` | — | — | — |
| The site's content | `content_list`, `_preview`, `_video_props`; `content_save`, `_publish`, `_unpublish`, `_delete`, `_restore` | `content:read`; `content:manage` | — | — | — |

## 6. Routes outside the typed API

232 literal route paths in 43 files (`grep '\.route("'` outside tests). None has a matrix row.

| Group | Paths | Gate today | ADR 0027 |
|---|---|---|---|
| The public site | section 4 | anyone | the sign-up rule read through the flag |
| Sign-in and the AI apps' OAuth | `/auth/*`, `/passkey/*`, `/oauth/token`, `/.well-known/oauth-*`, `/device`, `/claim`, `/owner`, `/signed-out`, `/go/{token}/*` | anyone, in their flows | the Sign-up tab from the rule |
| MCP | `/mcp` (and per tenant host) | a bearer token and its scopes | an entitlement per tool family, when a plan limits one |
| Machines joining and linking | `/link`, `/join/*`, `/add`, `/add.ps1`, `/add/{asked}`, `/dist/{name}`, `/machines/root-steps/*`, `/machines/hand-off/*`, `/machines/revoke` | a machine's key, a join code, an account | `machines` at enrolment, the same entitlement as `machines_add` |
| The hub's own settings pages | `/admin`, `/admin/settings/{group}`, `/admin/sign-in/{name}`, `/admin/mail`, `/admin/sinks/*`, `/admin/analytics`, `/admin/vaultix`, `/admin/users/*`, `/admin/audit*`, `/admin/telemetry` | `settings:manage` with passkeys (`settings::web::owner::required`) | a row each in the matrix, or moved into the typed API (commercial-launch 4.5) |
| The old operator page | `/operator`, `/operator/admit`, `/plan`, `/analytics`, `/analytics.csv`, `/role-link`, `/role-remove`, `/account/role` | `on_staff`, then `staff:manage` for changes (`tenancy/web/roles.rs`) | retired into Cloud Admin; until then a row each |
| The older server-rendered app | `/app`, `/app/*` (machines, boards, projects, agents, keys, catalog, access, me, focus, attention, offline), `/approvals*`, `/account` | account, organisation roles, AgenticFF's policy | retired as the app's pages replace them |
| Organisations | `/orgs/*`, `/invite`, `/api/v1/orgs/*`, `/api/v1/invites/accept`, `/api/v1/projects/{project}/members` | organisation roles | a tenant's roles (platform-foundations R5) |
| AgenticFF's API | `/api/v1/tasks*`, `/claim-next`, `/events*`, `/stream`, `/protocol`, `/config`, `/projects*`, `/principals*`, `/roles*`, `/policies`, `/tokens/{id}`, `/grants*`, `/access-requests/*`, `/resume-alerts*`, `/sandbox-policies`, `/access-settings`, `/settings/principals` | token scopes and AgenticFF's policy | AgenticFF's own repository |
| Reports in | `/api/v1/telemetry/reports` | anyone, only where `telemetry.receive` is on | `telemetry.receive` as an ops flag |
| Push and the installed app | `/push/*`, `/sw.js`, `/manifest.webmanifest` | account for subscribing | — |
| Measurements of a project | `/api/v1/projects/{project}/stats` (`ops/warehouse`) | account and the project | — |
| The edition's own | `/billing/health` (cloud), `/tls/ask` (C15, on `custom-domains`) | the edition's | — |
| Health | `/healthz` | anyone | — |

## 7. Tiers: addresses, names and branding

The worked example ADR 0027 point 1 uses. The tiers are [cloud-edition.md](../../commercial/plans/cloud-edition.md)
decisions 3 and 6 and C11 to C15; this table is what each screen and endpoint does today.

| Screen or endpoint | Where | Gate today | Free | Starter | Brand | White label | What the engine refuses today |
|---|---|---|---|---|---|---|---|
| The friendly random address | `tenancy/hosts/` (C12), made with every tenant | none (every space) | yes | yes | yes | yes | — |
| A username address | `/account/address`, `tenancy_username_take`; names held to the site's `content/names.json` (C13) | account; the plan's `usernames` | no (0) | yes | yes | yes | `plan_limit` (no `not_in_plan`); `name_reserved`, `name_blocked`, `name_is_email`, `name_taken`, `username_held` |
| An own domain | `/account/address`, `tenancy_domain_add` and its check, set and remove (C15) | account; the plan's `domains` | no (0) | yes, by its records | yes | yes | `plan_limit`; `domain_is_the_service`, `domain_is_an_address`, `domain_waiting` |
| Display names | `identity_profile_set`, `identity_username_check` (`identity/names/`) | account | moderated by the site's list | same | same | same | `name_reserved`, `name_blocked`, `name_is_email` |
| The service's own names | Cloud Admin › Settings › Domains, `hosts_*` (ADR 0011) | `service:read`; changes `service:manage` | — | — | — | — | — |
| The site's brand (name, icon, words) | `engine/hub/site/<site>/site.json`; the app stamps it (POA&M 92) | the operator's deploy | the service's | the service's | the service's | the customer's | — |
| Brand sections of a space (name, logo, colours, for them and their team) | not built | — | no | no | yes | yes | no endpoint, no key |
| White label: the whole product under the customer's brand | not built (C11: the edition editor) | — | no | no | no | yes | no endpoint, no key |
| Dedicated placement | not built (C16) | — | no | a paid option | a paid option | yes | — |

## 8. What is measured today

- **Visits** (`engine/hub/src/ops/analytics/visit.rs`): each public page a hosted hub with
  `analytics.enabled` serves, its visitor an HMAC of the address and User-Agent under a key held in
  memory and replaced each UTC day, so a visitor counts once a day and cannot be followed to the next;
  no address or User-Agent written; `Sec-GPC: 1` and `DNT: 1` not counted, nor robots, nor the
  operator's own. Raw visits kept 90 days (`analytics.retention_days`), daily totals kept.
- **Milestones** (`funnel.rs`): each tenant's, once: made (with the AI client family), secured,
  waiting, admitted, first machine, first operation, first board, first workflow, first workflow
  done. Never the home tenant's.
- **Usage** (`model.rs`, `store.rs`): each tenant's MCP calls a day and a tool at a time.
- **Read in** Cloud Admin › Activity (`insights:read`) and Overview's usage (`insights:read`).
- **The daily report** (`ops/telemetry`): version 1 on main; version 2 on `observability`, in the
  envelope with the install's random id (`telemetry_install`, migration 0070), the 24-hour hold, the
  deploy's off switch, `/admin/telemetry` showing what would be sent, and Cloud Admin › Installation ›
  Installs on the receiving hub (`service:read`).
- **Not built:** a control's use (`devagotchi.ui.interaction`, POA&M 150 on `observability`), web
  vitals (T3), any per-person journey, any person's view of their own figures.
