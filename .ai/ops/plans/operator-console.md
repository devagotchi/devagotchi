---
status: active
category: ops
type: plan
updated: 2026-12-25
---

# The operator console, and the app's navigation

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-10: "the UI and experience i have right now is bullshit"; "if I
  have the role I should be able to be a customer and access the admin panel via a link that
  appears only for those with the proper role(s)"; a "clear UI to manage this as a true
  commercial service". The Svelte app had no shell: each page stood alone, with no navigation
  and no "who am I" (ui.md U3 was never built), and the operator's pages were Rust-string HTML,
  which ui.md says are converted, never extended.
- PR: increment 377
- Branch / baseline: `increment-377/console` from `main` at `4331504d` (staff roles, #375)
- Objective: the app's navigation, built from the domains' `meta.ts`, showing each person the
  domains they may see (the operator console to the hub's staff alone) and who is signed in;
  the operator console in Svelte on ColdLight: customers (let in, plan, comped for a cohort
  until a day) and staff (one-time role links, taking a role away), on typed endpoints.
- Non-goals: deleting the Rust `/operator` page in this increment (it stays until the console
  is used; the account page and the role link now lead to the console); usage and analytics in
  Svelte (next); the website.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| O1 | `tenancy/console/` (model, service, http): `tenancy_console_get` for staff; `tenancy_admit`, `tenancy_plan_set`, `tenancy_role_link_make`, `tenancy_role_remove` for operators; `identity_session_get` for the navigation | staff roles | `tenancy::console::tests::endpoints` on Postgres; the API's pattern tests | done |
| O2 | The app's navigation (`(space)/AppNav.svelte`, `shell.ts`): domains from `meta.ts` (`import.meta.glob`), each shown by what it declares it needs (`access`, `flag`) and the one answer allows (ADR 0027 point 2; `audience` gone 2026-12-23), the current domain's tabs, who is signed in, the account and settings links | O1 | `AppNav.test.ts`, its stories | done |
| O3 | `(space)/tenancy/customers` and `(space)/tenancy/staff`: views, words, recorded fixtures, stories for every state, tests | O1 | `CustomersView.test.ts`, `StaffView.test.ts`; `npm run check`, `lint`, `test`, `catalog:check`, `build` | done |
| O4 | The account page's link and the role link lead to `/tenancy/customers` | O3 | `tenancy::web::tests::{roles, operator}` | done |
| O5 | Delete the Rust `/operator` page, its forms and Staff section, once the console is in use | O3 | its tests moved to the console's | next |

## Early-access grant acceptance (increment 413)

An operator can create a plan, assign it while a customer waits, then admit them with one click. Admission keeps the current assignment in the same transaction. Editing the cohort of a comped grant must preserve its UTC end date and the operator's note. The console endpoint test follows this workflow on Postgres and checks that only an operator receives the note. The customer view test exercises the edit dialog.

The grant already identifies the tenant, plan, basis, optional cohort and expiry. The server records the acting operator and time. These fields let the founder find a pilot cohort and see when access returns to the default plan without asking the customer for more information.

**Open commercial decision.** Saving the plan catalog replaces its definitions. A grant refers to a plan ID, and the catalog audit entry records IDs. If a pilot should keep an earlier price or set of limits after the catalog changes, the service needs a durable reference to those terms. Decide whether edits apply to existing grants before promising grandfathered terms. Stripe similarly identifies features by stable keys and gives a changed recurring amount its own price. [Feature entitlements](https://docs.stripe.com/billing/entitlements) and [price changes](https://docs.stripe.com/products-prices/manage-prices#create-a-price).

## The customer record, researched (2026-12-14): proposed, awaiting the operator

The operator, 2026-12-14: manage customers, offer early access and custom plans, and have the UI
"capture the senior dev minimal required inputs ... that give us unexpected capabilities even
later". What the record holds today, read against how subscription services keep it:

- **Limits are checked by key, never by plan name** (`site::LIMIT_KEYS`, `access.rs`). This is the
  entitlement pattern the references recommend; keep it.
- **Each customer's access is a record**: `tenancy_access`, with state (waiting or admitted),
  plan, basis (`standard`, `comped`, `paid`), cohort, note, end date and who admitted them.
  Early access and comped pilots are already expressible.

Four gaps, each cheap to capture now and costly to recover later. None is built until the
operator decides.

**Accepted by the operator, 2026-12-25 (UTC):** C1, C2, C3 and C4, as proposed below, chosen in
the planning of the ops panel (the plan's phase 3 builds C1 to C3, phase 2's funnel C4). What each
still needs, proposed for the operator to confirm or reverse when it is built: C2, the staff who
hold `billing:manage` set overrides; C3, an edit makes a new version and existing customers stay
on theirs (the proposal's own words); C4, the privacy page says what is kept before the first
sign-up is recorded.

| | Gap | Proposal | Decision it needs |
|---|---|---|---|
| C1 | A plan's features are lines of text, so nothing can be switched on per plan | Features get stable keys (`key`, `label`), checked by key like the limits | none beyond this plan |
| C2 | A custom deal needs a whole new plan | Per-customer overrides on `tenancy_access` (limits and feature keys over the plan's), set in the customer dialog and kept in the audit | whether staff may set them or only operators |
| C3 | Saving the plans changes every customer on them (the open decision above) | Plans get versions; a grant names the version it was given; an edit makes a new version, and existing customers move only when the operator moves them | whether edits apply to existing grants |
| C4 | Nothing is kept from sign-up | At account creation, server-side: the referrer's host, the landing path, `utm_source`, `utm_medium` and `utm_campaign` (first touch), the terms version accepted and when, and the browser's locale and time zone. No address beyond what visits keep; deleted with the account | privacy: what is kept, and whether the privacy page says so first |

Lifecycle stages (signed up, first machine, first AI app, active) need no new capture. They are
read from the activity stream once E2's producers write them. That is why the stream keeps facts
and who acted, not sentences (sessions-and-events E1).

Later, not now: staff seeing a customer's view, which the references keep read-only,
time-limited and audited.

References (vendor guidance, not standards):
- entitlements apart from plans, with custom deals as overrides: [Stigg](https://www.stigg.io/blog-posts/the-engineers-guide-to-entitlements-what-they-are-and-why-your-current-setup-isnt-enough), [Schematic](https://schematichq.com/blog/entitlement-management-system);
- grandfathering by versions: [Chargebee](https://chargebee.com/docs/billing/2.0/entitlements/grandfathering-entitlements);
- first-touch attribution kept server-side at sign-up: [Definite](https://www.definite.app/blog/simple-sign-up-attribution);
- read-only, audited impersonation: [Pigment](https://engineering.pigment.com/2026/04/08/safe-user-impersonation/).

## Delivery

The early-access correction builds on increment 412. The customer view tests and the full-router Postgres test pass locally. The latter creates a custom pilot plan and verifies its ID, basis, cohort, expiry and operator note after admission. The broader Windows end-to-end probe reports an unexpected MCP tool, `ai_cli_install`, introduced in #400.

**DELIVERY INCOMPLETE. The grant correction is local.**

## After the claim: the commercial console, planned (2026-12-19)

The operator, 2026-12-19: "at the end of claiming this i should have a real commercial cloud product
to setup and actually get moving towards publicly available never enabling something unless I have
the version of read write edit modify delete whatever for that option if its this or that we have UI
to support both that is how a real product works"; "a UI that will reward me with upfront effort to
truly manage my signups my customers their instances grainular control for staff".

### What real products give their owner (read 2026-12-19 from their own documentation)

| Product | What it does that we take |
|---|---|
| Shopify | The new admin opens ready to set up, with a checklist in order: plan, store and legal name, address, billing, email sender, shipping, taxes, payment providers, store policies, customer accounts, checkout, staff, domain, apps, products and theme, test orders, preview and launch, SEO and marketing (help.shopify.com, "General checklist") |
| Stripe | Everything works in test mode before activation; an account checklist: two-step sign-in, public details, notifications, fraud and disputes, payouts, team access (docs.stripe.com/get-started/account/checklist). Its checklist lives in the browser's cache; ours is kept by the hub |
| Auth0 | Each sign-in connection is its own page: created from a list of providers, its credentials, Save, and "Try Connection" to test it (auth0.com/docs, Google social connection) |
| Supabase | Authentication → Providers: each provider opens to an Enabled switch, its client id and secret, Save; the same through its Management API (supabase.com/docs, GitHub sign-in) |
| GitLab | The Admin area: instance overview (projects, users, groups), CI/CD, monitoring (system information, background jobs, logs, audit events); each user edited, deleted or impersonated; every instance setting also through the API, `GET` and `PUT /application/settings` (docs.gitlab.com, Admin area; Settings API) |

### The rules

- **C1. Complete or off.** An option is offered only when everything it makes can be listed, read,
  created, edited, switched off and deleted from the console. Until then it is behind a flag and not
  shown. Checked: every resource below names its six operations, each with its screen and its
  endpoint; a test fails a resource offered without them.
- **C2. Every alternative its own page** (Auth0, Supabase): each email provider, each sign-in method,
  each DNS or payment provider: its Enabled switch, its settings, **Test**, switch off, delete; drawn
  from the provider catalog, never one form for all.
- **C3. The screen and the API are one** (GitLab): whatever the console does, the typed API does,
  under the same permission (`.ai/engine/patterns/api.md`).
- **C4. A setup guide that rewards the effort** (Shopify, Stripe): after the claim the console opens
  on the steps that make the service ready to open, each done on its own screen and checked by the
  hub, not ticked by hand; what is left stays on Overview until done. Test mode first, as Stripe.
- **C5. Every change audited**, undoable where it can be (ui.md U22 Q6).
- **C6. Staff by permission:** roles are sets of permissions (`domain:action`), each person holds
  roles, elevation is for a time and audited; each staff member sees only the screens their
  permissions allow (platform-foundations R3, R4).
  Built 2026-12-22 (branch `rbac-proven`, not pushed): Customers › Staff and › Roles; who may call
  each endpoint is the reviewed matrix in `docs/roles-and-permissions.md`, proven over HTTP and in
  Postgres; nobody gives a role past their own permissions (platform-foundations D9).

### The setup guide (Overview, after the claim)

1. The service's name, logo and colours (the site's brand).
2. Its addresses: the domain, then `app.`, `auth.`, `mcp.`, `api.` and `ops.`, each with its DNS
   record shown and checked (written for you by a connected DNS provider).
3. Email that arrives: a provider connected and tested; SPF, DKIM and DMARC checked.
4. Sign-in methods: email and password and passkeys on; Google, GitHub or any OIDC each on its own
   page, tested.
5. Staff: invite them, each with a role.
6. Plans and prices: the free plan's limits, the paid tiers, the placement thresholds (intent 4).
7. Payments: a provider connected, a purchase in test mode.
8. Legal pages: terms and privacy written and published.
9. Search and sharing: titles, descriptions, share images, the sitemap. Its screen is Cloud Admin ›
   Site (POA&M 71 slice 1, built 2026-12-25, not committed): Pages sets each public page's search
   title, description, share picture and whether it is indexed; Search shows the sitemap, the robots
   rules and each page's structured data, and takes the Google and Bing verification codes. The
   setup guide's Search step still opens its own guide and does not check these yet.
10. Open sign-ups: closed, early access, or open.

### The console's sections (on `ops.`)

| Section | Pages |
|---|---|
| Overview | the setup guide until done; health; sign-ups today; active customers; what needs the operator |
| Sign-ups | the waiting list with where each came from; admit, decline, invite; the rule (closed, early access, open); abuse limits |
| Customers | list (search; filter by plan, state, placement, usage; views); detail: profile, plan and its history, usage against limits and thresholds, machines, AI apps, invoices, notes, audit, support access by the customer's consent; change plan, comp, suspend, resume, export, delete, move placement |
| Instances | shared cells, dedicated cells, managed instances: each one's tenants, load, build and health; make, update, back up, restore, move a tenant, retire |
| Installs | self-managed installs reporting in: builds, systems, activity (POA&M 62) |
| Revenue | plans (make, edit, version, archive), prices, credits, invoices, coupons, refunds |
| Growth | pages, titles, descriptions, share images, sitemap; the funnel (POA&M 71). The first part is the Site section (Pages, Search; slice 1, 2026-12-25, not committed); the funnel is to come |
| Staff | people, roles and their permissions (make, edit, delete), invites, sessions, elevation, audit |
| Settings | Service; Sign-in (a page per method); Sign-up fields (which fields each kind of account is asked: every customer, each plan's customers, staff; POA&M 325, built 2026-12-25, not committed); Email (a page per provider); Domains and addresses; Providers (a page per provider); Branding; Legal pages; Notifications; Security (passkeys for staff, session lengths); Backups |
| Audit | every change: who, what, when; filter, export |

### Built so far: the sections, their pages as tabs, every page one shape (2026-12-21)

The operator, 2026-12-21: "no properly organized grouped UI and tab routing just a fucking
spaghetti text project". Branch `ui-structure`, not pushed.

- **Every page the same shape** (ColdLight `PageShell`): the page's name, one plain line of what
  it is for, its status or key figure and its one main action; the section's pages as link tabs
  under them (`Tabs` kind `links`: each tab its own address, the current one marked
  `aria-current="page"`); how it works folded under "How this works"; then the page.
- **Cloud Admin's rail lists the sections; their pages are the tabs**, from each `meta.ts`, only
  those the person's permissions open (`section.ts` `navAt`). Overview: Summary, Setup. Sign-ups:
  Waiting list (new: the waiting people and who gets in, moved off Customers). Customers: Accounts,
  Staff. Revenue: Plans & prices. Activity (the `insights` folder): Visitors and sign-ups.
  Settings: Service, Providers, DNS records (named apart from Settings › Domains, the list of the
  service's names, coming beside it), Updates, then Sign-in, Email, Measurements and All hub
  settings on `/admin` until they move. Instances, Installs, Growth and Audit from the table above
  have no page yet, so no section (C1).
- **The app's pages** (Home, Projects, Machines › Add, Notifications, Ops › Tokens and Calls, Your
  address, Move a guest account) in the same shell; a domain's tabs moved from the side menu into
  the page's header; the phone's bottom tab bar unchanged.
- Visible words above the fold at 1280 px, menus included: Overview 149 → 66, Service settings
  205 → 63, Plans 108 → 60, Providers 139 → 91, DNS records 127 → 80; the rest in the delivery report.
  Checked: axe-core on every changed story (257), light and dark, at 390 and 1280 px: 1,028 runs,
  no violation; no sideways scroll at 390 px on any page shown. Not yet: Instances, Installs,
  Growth, Audit; Staff as its own section; the rail's surface still ends with the page's content.

### Every resource and its six operations, as the code stands (2026-12-19)

Endpoints read from the console's `http.rs` files: `tenancy_console_get`, `tenancy_usage_get`,
`tenancy_admit`, `tenancy_plan_set`, `tenancy_sign_up_set`, `tenancy_role_link_make`,
`tenancy_role_remove`, `tenancy_plans_get`, `tenancy_plans_set`, `tenancy_service_get`,
`tenancy_customer_form`, `tenancy_customer_make`, `providers_*`, `settings_list`, `settings_save`.

| Resource | List | Read | Create | Edit | Switch off | Delete | POA&M |
|---|---|---|---|---|---|---|---|
| Sign-ups | yes | no detail | invite: no | admit: yes | decline: no | no | 77 |
| Customers | yes | Customers › A customer (`tenancy_customer_get`, 2026-12-25, not committed): profile, plan and its history, use against limits, machines, AI apps, the invite, staff notes (`tenancy_note_add`, `tenancy_note_delete`), the space's events | sign-up; Add a customer (`tenancy_customer_make`: their account and space at once, a welcome link; sent again, `tenancy_welcome_send`) | plan: yes | suspend and resume (`tenancy_suspend`, `tenancy_resume`) | no (needs a grace period and a purge job) | 51, 77, 325 |
| Staff | yes (`authz_staff_get`) | each role, who gave it, since, until | role link (Read-only, Admin); a role given for good or until a day (`authz_grant`) | the end of a grant (give it again) | a grant runs out by itself | role taken away (`authz_revoke`) | 76 |
| Roles and permissions | yes (`authz_roles_get`) | each role's permissions in plain words, by area | a role of the service's own (`authz_role_make`) | name, words, permissions (`authz_role_edit`) | (a role nobody holds allows nothing) | once nobody holds it (`authz_role_delete`) | 76 |
| Plans | yes | yes | in the catalog | yes | archive: no | no | 41 |
| Providers | yes | yes | connect: yes | credentials: no (connect again) | use another: yes | disconnect: yes | 07 |
| Sign-in methods | old `/admin` only | | | | | | 08 |
| Email | old `/admin` only | | | | | | 07, 08 |
| Service settings | yes | yes | (fixed) | yes | (fixed) | (fixed) | done |
| Domains and addresses | the service's hosts (set at install): Settings › DNS | yes | a missing record: Fix | a record elsewhere: Fix | (fixed) | a replaced record only, ticked in Fix | 06, 96 |
| Branding, legal, SEO | SEO: Site › Pages, every public page (`site_pages_list`); branding and legal: no (the site directory) | a page's words, as the site's and as served | (each page is the site's) | a page's search title, description, share picture, indexed (`site_page_save`); the verification codes (`site_verification_set`) | indexed off: `noindex`, off the sitemap | back to the site's words (`site_page_restore`) | 71 |
| Posts, guides, help, videos (Content) | yes | yes (the form) | yes, a draft | yes | unpublish: yes | yes (a site's own item hidden, restored) | 99 (branch `site-blog`, 2026-12-22) |
| Instances and placements | no | | | | | | 60, 67 |
| Installs | no | | | | | | 62 |
| Audit | no screen | | | | | | 77 |
