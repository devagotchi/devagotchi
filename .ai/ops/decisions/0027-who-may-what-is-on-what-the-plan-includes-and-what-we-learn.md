---
status: accepted
categories: [identity, ops, commercial, ui, product]
decides: Roles say who may, flags whether something is on, and the plan what is included, all decided in the engine; product analytics are pseudonymous.
date: 2026-12-22
---

# ADR 0027: Who may, what is on, what the plan includes, and what we learn

Status: accepted on 2026-12-22 (the operator: "we are in pre-release just build it if its wrong we fix it but most of it appeared correct"), with the recommended answers below. It builds on ground the operator accepted on
2026-12-22: [ADR 0024](../../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md) point 4 ("The UI
holds no rule the engine owns") and point 5 (one refusal shape), [ADR 0017](../../ui/decisions/0017-the-ui-takes-actions-events-and-intents-as-typed-signals-only.md)
(typed signals; point 7, the browser's own signals go one way), [ADR 0021](../../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md)
point 5 (one concept, one domain; `analytics` split from `ops`) and [ADR 0022](../../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md)
point 3 (each domain registers its live settings). Also on [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md)
(core and enterprise), [ADR 0010](../../deployment/decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md)
(devagotchi.com follows `main`), [ADR 0011](../../deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md)
(names are aliases), and ADR 0020 (accepted, on branch `onboarding`, not yet on main: closed sign-ups
and invites). Its evidence is [the gates inventory](../research/2026-12-22-gates-inventory.md).
Proposed work items are labelled 0027-a to 0027-l until the POA&M numbers them at merge.

## Context and problem statement

The operator, 2026-12-22: "is that the correct approach? are we ensuring that UI that should be
feature flagged vs RBAC enforced properly created? Is this taking in lessons learned that still result
in strong useful information to use personally. If not we want to take that on while we then
anonymous the user itself but collect their stats and metadata so we can truly make use of the
information for bettering the experience". And on tiers: "we offer paid premium self-branding or
premium users get to pick their own .devagotchi.com and eventually .shippin.to ... this was all
discussed and needs to be properly organized and interwoven". He wrote this just after a stable random
install id was added to the daily report (branch `observability`, migration 0070); his message is read
here as agreement to pseudonymous collection, and his acceptance of this decision is what confirms it.

What the tree has (main at `d31541cc`; the inventory has every row):

- **Permissions are proven; nothing else is.** 95 typed endpoints each have a reviewed decision in
  `apps/hub/src/identity/authz/tests/matrix.rs` (4 answer anyone, 49 any account on its own things, 41 staff
  by one of 19 permissions, 1 an API key), proven over HTTP for every built-in role and in Postgres
  (`devagotchi.authz_can`), and published as [docs/roles-and-permissions.md](../../../docs/roles-and-permissions.md).
  Beside them, 232 literal routes in 43 files are gated by other mechanisms with no row.
- **No flag exists.** [measurement.md](../patterns/measurement.md) sets the OpenFeature model, three
  kinds and "Who may do something is RBAC (`authz`), never a flag"; platform-foundations F1 to F3 are
  not built. Switches are settings or deploy variables, each read its own way. The sign-up rule is read
  three ways: the engine's saved choice (`config/live/mod.rs:48`), the site file's on the landing
  (`site/web/landing/plans.rs:61`), and the edition on the sign-in page's Sign-up tab
  (`identity/web/sign_in.rs:243`), which on `onboarding` is offered while sign-ups are closed and then
  refused. And because devagotchi.com follows `main` and work lands on `main` the same day, whatever is
  unfinished is on devagotchi.com unless something hides it.
- **Entitlements are five plan-limit keys** (`projects`, `machines`, `clients`, `usernames`,
  `domains`), from the site's plans or an edition's `PlanPolicy` (`extensions.rs:38`), refused as
  `plan_limit`. The address page renders the engine's offer (`OfferState`: `not_offered`, `paid` with
  the plans address, `open`, `full`), which is the model; brand sections and white label have no key.
  Edition checks (`.hosted()`, `is_hosted(`, `counts_for_operator`, `Mode::Multi`) appear 58 times in
  46 files.
- **The UI decides in places.** Cloud Admin's page-to-permission map is the UI's own (`access` in each
  section's `meta.ts`) and is wrong for Overview › Summary, which Support and Operations open and are
  refused on (it reads `customers:read` and `insights:read` endpoints); the `Permission` type is typed
  by hand (`(ops)/section.ts`); "this edition has Billing" is a folder glob; setup readiness is
  computed in `cloud/setup.ts`. `identity_session_get` gives permissions to staff only, and no flags or
  entitlements.
- **What is measured learns little about a journey.** Visits are counted with a daily-rotating HMAC
  (Plausible's method: "The salt is rotated and deleted every 24 hours"), so nobody is followed across
  days; milestones are per tenant, once each, never the home tenant's; usage is per tenant a day and a
  tool at a time. None of M1's steps but the first machine is recorded, the operator's own journey is
  excluded, no display rule protects small groups, and nobody can see their own figures.

## Decision drivers

- One evaluator per question, in the engine; Svelte renders the answer (ADR 0024 point 4, accepted).
- No gate stands in for another. Hodgson's "Permissioning Toggles" "may be very-long lived" and are
  "always ... per-request": a flag that is really a permission or a plan never goes away and is never
  tested as either.
- The law's words, not the hope: pseudonymised data is personal data where the additional information
  exists (GDPR Art. 4(5), Recital 26; the ICO: "Pseudonymised data is personal data in the hands of
  someone who holds the additional information").
- Learn from what people do, as the operator asked, without knowing who they are.
- Self-hosting runs with no outside service (ADR 0007 point 3); pre-release, no shims.

## Decision

### 1. Three gates, each with one evaluator in the engine

| Gate | The question | Its one evaluator | Its source | Changed by | Refusal when the answer is no |
|---|---|---|---|---|---|
| **Permission** | who may | `authz::Authz::can` (built) | roles and grants (`authz_*`) | `staff:manage`, `roles:manage`, audited | as the matrix: `401` signed out, `404 not_found` off the staff, `403 not_permitted` |
| **Flag** | whether something is on, for this caller's context | `flags::Flags::get(key, &Context)`, a new domain `apps/hub/src/ops/flags/` (`flags_*`) | each domain's flags as data, their rules in Postgres | `settings:manage`, through settings' one save path, audited | release flag off: `404 not_available`; ops flag off: `503 turned_off`, `next` saying who turns it back on |
| **Entitlement** | what the plan or edition includes | `entitlements::Entitlements::get(key, tenant)`, a new core domain `engine/hub/src/entitlements/` (`entitlements_*`) | the site's plans (core), the edition's `PlanPolicy` (the cloud's billing and offers), and overrides with an end date (POA&M 98) | billing and `customers:manage`, audited | not included: `403 not_in_plan`, `next` the plans address; all used: `403 plan_limit` (kept), `next` the same |

1. **Never one standing in for another.** No permission is a flag, no plan is a role ("Pro" is not a
   role), and nothing a plan includes is a flag. Who may is `authz`; whether it is on is `flags`; what
   is included is `entitlements`.
2. **In this order:** permission, then flag, then entitlement, then the act's own limits. A caller
   who may not learns nothing about what is on or what a plan includes.
3. **Flags follow OpenFeature.** The evaluation context's targeting key is the caller's analytics id
   (point 3), never an account id or an email; its fields are `tenant`, `roles`, `plan`, `edition`,
   `host` (its kind: `hub`, `random`, `username`, `custom`), `cohort`, `build`, `channel`. Each answer
   carries its value, variant and reason (`STATIC`, `DEFAULT`, `TARGETING_MATCH`, `SPLIT`, `DISABLED`,
   `ERROR`), and an evaluation never fails the request: "Flag evaluation calls must always return the
   `default value` in the event of abnormal execution" (OpenFeature 1.4.10).
4. **Flags are data in their domain**, as ADR 0022 point 3 has settings: `pub const FLAGS: &[Flag]`
   in the domain's `model.rs` (key `<domain>.<name>`, kind, type, default, owner, whether the UI is
   given it, and for a release flag its `remove_by` date), listed by `flags::registry()`. The three
   kinds are measurement.md's: *release* flags hide unfinished work and fail a repository rule after
   their date (Hodgson's "time bombs"); *ops* flags are kept switches (kill switches, the sign-up
   rule, `telemetry.receive`, `analytics.enabled`, custom domains, the diagnostic levels);
   *experiment* flags come later. The line with a setting: a setting is a value a behaviour uses (an
   address, a number, a provider); a flag decides whether a behaviour runs.
5. **An edition check that decides what a person is offered becomes an entitlement**; one that
   decides how the code works (routing a host, choosing a store) stays where it is.
6. **Declared at the endpoint.** `Endpoint` gains `flag` and `entitlement` (each `Option`), generated
   into the client with the rest; an endpoint behind either refuses with the code above, its refusals
   list them, and the access matrix gains a flag column and an entitlement column, proven both ways.

**The worked example: the tiers.** From [cloud-edition.md](../../commercial/plans/cloud-edition.md)
decisions 3 and 6 and C11 to C16 (that plan keeps the tiers; this table is how they are gated). A
number not yet chosen is the operator's.

| Entitlement | Kind | Free | Starter (paid) | Brand | White label (enterprise) | Self-hosted core | Enforced at, and refused with |
|---|---|---|---|---|---|---|---|
| `address.kinds` | set: `random`, `username`, `custom` | `random` | `random`, `username`, `custom` (a CNAME or the records, C15) | as Starter | as Starter, and a suffix of their own (C11) | the hub's own address | `tenancy_username_take`, `tenancy_domain_add`: `not_in_plan` (today `plan_limit`) |
| `usernames` | count | 0 | the operator's number | the same or more | the same or more | — | `tenancy_username_take`: `plan_limit` when all are held |
| `domains` | count | 0 | the operator's number | the same or more | the same or more | — | `tenancy_domain_add`: `plan_limit` |
| `brand.sections` | set: `name`, `logo`, `colours` | none | none | all three, on the sections of their hub shown to them and their team | the whole product | the site's own brand is the deploy's (`site.json`) | the branding endpoints (with C11): `not_in_plan` |
| `white_label` | boolean | no | no | no | yes: the edition editor (C11) | — | the editor's endpoints: `not_in_plan` |
| `projects`, `machines`, `clients` | count | the site's Free (projects 1) | the operator's numbers | the operator's | the operator's | the config's | today's `plan_limit` at a board's bind, an enrolment, an app's approval |
| `placement.dedicated` | boolean | no | a paid option | a paid option | yes | — | the panel (cloud, C16) |

The UI never hides one of these by its own rule: the engine's answer says `not_offered` (this hub
does not give it: not shown), `paid` (shown, with the upgrade path to the plans), `open` or `full`, as
the address page does today.

**Addresses under a suffix of their own (recommended; the operator's to choose).** Tenants' names
live under a suffix used for nothing else: `<name>.hub.devagotchi.com` now (`tenancy.domains`, the
address M1's journey already names), `<name>.shippin.to` later; each suffix submitted to the Public
Suffix List's private section with its `_psl` TXT record, as github.io and vercel.app are. Why:
GitHub moved Pages off github.com in 2013 to remove "potential vectors for cross domain attacks
targeting the main github.com session", phishing that borrows the name, and session fixation and CSRF
through "Related Domain Cookies"; Vercel: "a deployment on `your-project.vercel.app` can't set a
cookie with `Domain=vercel.app`. Browsers reject it." The hub's own cookies are already `__Host-`
(host-only); the list's entry covers every cookie the hub does not set, now and once brand sections
let a customer shape their pages. The list's changes "may take time to percolate" and "there is no
way to expedite", so the suffix is submitted when it is chosen. A registrable domain used only for
tenants (github.io's shape; `shippin.to` if it serves nothing else) is the strongest form.

### 2. The UI renders from one answer

`identity_session_get` grows into the one answer (recommended; a new endpoint is the alternative):
beside today's fields, `permissions` for every signed-in caller (a generated `Permission` type, never
typed by hand), `flags` (the values of the flags marked for the UI, evaluated for this caller's
context, signed out included, so `/connect`, `/signup` and the landing read the same sign-up rule),
and `entitlements` (each key's offer for the caller's space: state, limit, the plans address). Answers
only gain fields (G2).

- The root layout reads it once and gives it to both shells and every page by context; nothing else
  calls it. It is read again when the account's stream says `access.changed` (a grant, a flag's change,
  a plan's change: one event kind, ADR 0008 and 0017 point 4), and on focus until that stream exists
  (POA&M 127).
- A page declares what it needs in its `meta.ts`: `access` (a permission), `flag`, `entitlement`. A
  test holds each declaration to the matrix row of every endpoint the page reads, so Overview ›
  Summary's mismatch cannot recur. A permission not held, or a release flag off, removes the page; an
  entitlement not included keeps it, with its offer.
- No page decides on its own (ADR 0024 point 4): the edition's Billing comes from `entitlements`, not
  a folder glob; setup readiness comes from `tenancy_service_get`, not `setup.ts`. The one answer says
  what the shell shows; each page's own answer keeps saying what this caller can do with its data
  (`can_change`, one name for it in 0024's batch).

### 3. Pseudonymous measurement

- **The install id** stays as `observability` builds it (32 random hex, made at first start, tied to
  nothing). It is shown on the hub's telemetry page with a "make a new one" button: a new random id,
  the install's age counted from then, so the receiver cannot join the old id to the new. The deploy's
  off switch and the 24-hour hold before the first report are kept.
- **An analytics id per account**: 128 random bits in a table of its own in the `analytics` domain
  (today `ops/analytics`, its own domain by ADR 0021 point 5; `analytics_subjects`: account to
  analytics id), apart from identity, under row-level security, read
  only by the analytics service. The events carry the analytics id, never the account; the browser
  never holds it (the hub attaches it on receipt, from the session). It is deleted with the account,
  and the account's raw events with it; daily totals of groups of five or more are kept.
- **Events limited to a listed schema.** Beside the envelope's fields (measurement.md, "The envelope"):

  | Field | What it holds |
  |---|---|
  | `screen` | the route template (`/cloud/customers/accounts`), never a path with an id |
  | `action` | the control's declared name (its screen's `content.ts`) or the endpoint's name |
  | `outcome` | `ok` or the declared refusal code |
  | `duration` | a bucket: under 0.1 s, 0.1 to 0.3, 0.3 to 1, 1 to 3, 3 to 10, over 10 |
  | `client` | the AI app's family (`claude`, `chatgpt`, `grok`, `cursor`, `other`, `none`), or for a browser its device class (`phone`, `tablet`, `computer`) |
  | `edition`, `build` | as the envelope |
  | `plan` | the plan's id |
  | `cohort` | the ISO week of the analytics id's first step (`2026-W52`) |

  The receiver refuses a record with any other field, as the telemetry receiver does, and a test fails
  when a field is added without being listed where the person reads it. Never a name, an email, an
  address (IP, mail or postal), content, a path, a prompt, an argument, a URL, a host name, a
  User-Agent, or anything typed. The browser sends through `ui/src/api/signals.ts` only (ADR 0017
  point 7); `devagotchi.ui.interaction` (POA&M 150, on `observability`) is the same records counted
  without the id.
- **Pseudonymous, not anonymous.** On a hosted hub the hub holds the link from account to analytics
  id: that is the "additional information" of Art. 4(5), so these events are personal data, kept apart
  and protected as the definition requires. The installs' reports reach a receiver that holds no key,
  which the ICO says "may be anonymous information in their hands"; that reading is counsel's to
  confirm. Counsel reviews this design, the privacy page's words (POA&M 42, playback D13) and the
  lawful basis before strangers' data arrives. Nothing is stored on a device beyond the sign-in
  session the hub already sets.

### 4. Journeys and lessons learned

The M1 path is a list of named steps, each recorded once, where it happens, in the transaction that
does it (as milestones are), the home tenant's included:

| Step | Where it happens | Today |
|---|---|---|
| `install` | the hub's first start (`telemetry_install`, `observability`) | the id is made; no step |
| `claim` | the claim link used (`identity::accounts::claim`, `onboarding`) | none |
| `builtin_password` | the built-in account made (ADR 0020, `onboarding`) | none |
| `master_account` | `identity_master_make` (`onboarding`) | none |
| `own_space` | the person's space first opened (the home tenant for the operator) | `made`, never the home tenant |
| `first_ai` | an AI app's first approved connection (OAuth consent or an API key's first call) | `operation` is the first call |
| `first_machine` | a machine's first enrolment (`machines/link`) | `machine`, never the home tenant |
| `first_approval` | the first approval decided (`agenticff_approval_decide`, `machines_approve`) | none |
| `first_invited_sign_up` | a sign-up with an invite (`tenancy::invites`, `onboarding`) | none |

- **On a hosted hub**, per analytics id: the time between steps and where people stop (reached a step,
  not the next within 7 days), by cohort week, client family and plan.
- **On a self-hosted install**, only step counts leave, in the daily report (a version 3 with a
  `journey` field: each step's count that day, never which account), listed in docs/telemetry.md
  like every field, refused by the receiver otherwise, under the one telemetry switch.
- **Lessons become work.** Each milestone's demo opens its journey's figures (the playback's ways of
  working, rule 6: "What we learned" under the milestone); a step where people stop or wait becomes a
  POA&M item with its figure as its source. `tests/m1_journey_browser.py` asserts each step recorded
  once.

### 5. Display rules

- An aggregate never shows a group under five: it reads "fewer than 5", and a second cell is
  suppressed where a total would give the first away (the counter-suppression of CMS's rule, which
  uses 11). Sweeney's k-anonymity is the model: each released row indistinguishable "from at least k-1
  individuals".
- A view of one analytics id's steps needs a permission of its own, `insights:journey`, held by no
  built-in role and given by grant; each look is a step on the home tenant's chain
  (`analytics.journey_viewed`); the view shows the id's first 8 characters, never the account.
- Raw events are kept 90 days (`analytics.retention_days`, as visits); daily totals are kept.

### 6. Each person's own figures

On their own page (`/account/activity`, endpoint `analytics_mine_get`, any account, its own only):
their steps with their times, their calls by tool and outcome, their errors, identified to themselves
alone; the operator's included, since the home tenant counts. The same page has the switch that stops
their counting, and is their copy of what is kept about them.

### 7. Where it sits in the milestones

| Milestone | What of this decision (recommended) | Why there |
|---|---|---|
| **M1** Open the doors | 0027-a the flags domain with release and ops flags, the sign-up rule as its first ops flag (closed by default on a commercial install, invite-only through ADR 0020's invites); 0027-b the gate codes and the matrix's columns; 0027-c the one answer; 0027-d the analytics id and M1's steps; 0027-k the suffix submitted to the list; 0027-l the privacy page with counsel | M1's demo is a stranger signing up while sign-ups are closed, on every surface that says so, Cloud Admin opening for every role, and the first journey's numbers |
| **M2** Their machine, their AI, their phone | 0027-h each person's own figures | the customer sees their machine, their AI and their own usage |
| **M3** Run the business | 0027-f the display rules and the per-id view; 0027-g the report's step counts and the install id's reset; 0027-i Settings › Flags and the diagnostic levels (F2, F3) | the operator's dashboards (POA&M 110, 62) |
| **M6** Billing and early-adopter plans | 0027-e the entitlements domain with billing, overrides with an end, `not_in_plan`; brand and white label keys with C11 | plans become what people pay for |
| After M6 | experiment flags | something to compare first |

## Considered options

- **One mechanism for all three, flags carrying permissions and plans.** LaunchDarkly documents
  entitlements as permanent flags targeted at segments, and warns that "it's easy for long-lived flags
  to run so well and silently that the default values and fallback values" go stale, and that when
  its service cannot be reached "some of your end users could receive too much or too little access".
  Rejected: a plan's truth is billing, a permission's is `authz`, and each needs its own test and its
  own refusal.
- **A role per plan** ("Pro" as a role). Rejected: a role is how someone helps run the service ("A
  staff member holds roles beside their own account, so they are a customer too",
  docs/roles-and-permissions.md); a plan is what a customer bought.
- **Entitlements read from the payment provider at each check.** Rejected: Stripe itself says "We
  recommend you persist these entitlements internally for faster resolution"; its
  `entitlements.active_entitlement_summary.updated` event is how the cloud's billing feeds the source.
- **A flag service now** (LaunchDarkly, Unleash, Flagsmith). Deferred: a self-hosted hub runs with no
  outside service, and OpenFeature's model keeps every call site the same if one is chosen later.
- **Each page deciding, today's `meta.ts` as the authority.** Rejected: it is how Overview › Summary
  came to refuse two roles.
- **Daily-rotating ids for everyone, no per-person id.** Kept for public visits; rejected for
  journeys, which need the same person across days to measure time between steps and where they stop.
- **The account id as the analytics key.** Rejected: it joins measurement to identity with nothing
  kept apart, which is what Art. 4(5) asks for.
- **A third-party analytics script or cookie.** Rejected: first party only (measurement.md; the visits'
  design).
- **Tenants directly under the brand, `<name>.devagotchi.com`.** Rejected: every part of the service
  (`site`, `www`, `app`, `auth`, `mcp`, `api`, `ops`) is a reserved name forever and the list grows with
  each part; a tenant's name sits beside `auth.devagotchi.com` under one registrable domain, sharing
  its cookie scope and lending it the brand for phishing; and devagotchi.com cannot go on the list
  without separating the service's own hosts from each other.

## Consequences

- Good: one place answers each question, and the sign-up rule is one evaluation on every surface;
  every role opens Cloud Admin; a feature can land on `main` without reaching devagotchi.com's
  customers; the operator learns from journeys without knowing who walked them; each person sees what
  is kept about them; counsel reviews one precise list.
- Costs: two new domains and a migration; the matrix and its proof grow; M1 carries more (the
  playback's two-build limit still holds, so it is the operator's call); the list's entry takes months
  to reach every browser; pseudonymous data carries data-protection duties (access, deletion,
  retention) that the person's own page and the 90 days answer.
- When accepted, in the same commit as the code each touches (not here): measurement.md's "daily
  anonymous report" and the Installs page's words become "pseudonymous", and its flags section points
  here; docs/telemetry.md gains version 3's `journey`; the site's privacy page states point 3;
  cloud-edition.md's tiers point to the table above.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `authz::tests::proof` (every typed endpoint's decision, over HTTP and in Postgres) | in place; gains the flag and entitlement columns, each gated endpoint called with its flag off and its entitlement absent, expecting the declared code and `next` | point 1 |
| `every_endpoint_has_a_decision_and_every_decision_an_endpoint` | in place; new beside it, `every_route_has_a_decision`, with a shrink-only baseline of today's 232 literal routes | point 1 |
| `flags::tests` each flag on and off (measurement.md, "Tested both ways") | new | point 1 |
| bebop `flags.remove-by`: a release flag past its date fails | new | point 1 |
| `one_sign_up_rule_on_every_surface`: the landing, the sign-in page, discovery, `/connect` and `/signup` follow one evaluation | new | points 1, 2 |
| api-codegen generates `Permission`, the flag keys and the entitlement keys (ADR 0024 point 1) | new | point 2 |
| `cloud_pages_hold_what_they_read`: each page's `access` covers every endpoint it reads, by the matrix | new, in the UI's tests | point 2 |
| ESLint: no `.staff`, `.permissions.includes(` or section-folder `import.meta.glob` in a route outside the shells | new | point 2 |
| `an_event_with_an_unlisted_field_is_refused`, and the list equal to the published one | new, as the telemetry receiver's | point 3 |
| `the_analytics_id_is_apart_and_leaves_with_the_account` | new | point 3 |
| `tests/m1_journey_browser.py` (`onboarding`): each step recorded once, the home tenant's included | extended | point 4 |
| `a_group_under_five_is_not_shown`, with counter-suppression | new | point 5 |
| the matrix's row for the per-id view (`insights:journey`) and its look on the chain | new | point 5 |
| `analytics_mine_get` in the matrix as an account's own | new | point 6 |

## The work it creates

Labelled until the POA&M numbers them at merge:

- **0027-a** The `flags` domain (platform-foundations F1): flags as data per domain, `flags_*`,
  `Flags::get` from memory with OpenFeature's details, changes through settings' save path, the
  `remove_by` rule; the sign-up rule as its first ops flag, every reader of it moved onto it; release
  flags on what the inventory lists unfinished on devagotchi.com.
- **0027-b** The gate refusals (`not_available`, `turned_off`, `not_in_plan`, `plan_limit`), `flag` and
  `entitlement` on `Endpoint`, the matrix's two columns and their proof, the published page's columns.
- **0027-c** The one answer: `identity_session_get`'s `permissions`, `flags`, `entitlements`; read once
  by the root layout; `meta.ts` declarations; the page-reads test; Billing and setup readiness from the
  engine; refreshed on `access.changed`.
- **0027-d** The analytics id and M1's steps, recorded where they happen, the home tenant included; the
  listed schema and its receiver.
- **0027-e** The `entitlements` domain: keys as data, the site's plans and the edition's `PlanPolicy`
  as sources, overrides with an end (POA&M 98), `not_in_plan`; the tiers' keys; brand and white label
  with C11.
- **0027-f** The display rules on Activity and Installs; `insights:journey` and its audited view
  (POA&M 110).
- **0027-g** The daily report's version 3 with `journey` step counts; the install id shown and made
  anew on the telemetry page (after `observability` lands).
- **0027-h** Each person's own figures, `/account/activity` and `analytics_mine_get`, with their
  switch.
- **0027-i** Cloud Admin › Settings › Flags and the diagnostic levels as ops flags (F2, F3).
- **0027-j** The literal routes into the typed API or into the matrix, from the baseline down
  (`/admin/*` and `/operator/*` first).
- **0027-k** The tenant suffix chosen and submitted to the Public Suffix List with its `_psl` record;
  reserved names for it.
- **0027-l** Counsel's review of points 3 to 6 and the privacy page's words, before a stranger's data
  arrives (with POA&M 42).

## For the operator to decide

1. **The one answer:** grow `identity_session_get` (recommended: every shell already reads it, and
   signed-out callers need the sign-up rule), or a new endpoint for access alone.
2. **Where flags and entitlements live:** new core domains `flags` and `entitlements` (recommended:
   core endpoints ask both in every edition), or flags as a facet of the settings registry and
   entitlements under `tenancy`, which ADR 0007's M2 moves to the cloud.
3. **The refusals:** `not_available` (404), `turned_off` (503), `not_in_plan` (403) and `plan_limit`
   (403) as above (recommended), or one code for every gate that is off.
4. **M1's load:** whether M1 carries 0027-a, -b, -c, -d, -k and -l (recommended, they are its demo), or
   some wait for M2 under the two-build limit.
5. **Counting on a hosted hub:** on for every account with the privacy page saying so, a per-person off
   switch, and GPC and DNT honoured as visits are (recommended, counsel confirming the basis), or off
   until each person opts in.
6. **The smallest group shown:** five, as you said (recommended, with counter-suppression), or CMS's 11.
7. **Who sees one id's journey:** `insights:journey`, held by no built-in role, given by grant
   (recommended), or held by Admin.
8. **The tenants' suffixes:** `<name>.hub.devagotchi.com` now and `<name>.shippin.to` later, each on
   the Public Suffix List (recommended); which Shippin suffix (`shippin.to` as you wrote, or
   `hub.shippin.app` as the config's example names); or tenants directly under `devagotchi.com`
   (rejected above).
9. **The tiers' numbers:** Starter's usernames, domains, projects, machines and apps; Brand's and
   White label's.
10. **Self-hosted step counts:** under the one telemetry switch (recommended), or a switch of their
    own.

## Accepted with

The recommended answer to each open choice, taken on the operator's word of 2026-12-22; each may be reversed:

1. The one answer grows `identity_session_get` (no new endpoint).
2. Flags and entitlements are new core domains, `flags` and `entitlements`.
3. A refusal code per gate: `not_available`, `turned_off`, `not_in_plan`, with `plan_limit` kept for "all used".
4. M1 carries 0027-a, -b, -c, -d, -k and -l.
5. Counting on a hosted hub is on, with a privacy notice, a per-person switch, and GPC and DNT honoured; counsel confirms the basis before strangers' data arrives.
6. The smallest group shown is 5.
7. One analytics id's journey is seen only with `insights:journey`, held by no built-in role, by grant, every look audited.
8. Tenant suffixes: `hub.devagotchi.com` now and `shippin.to` later, each on the Public Suffix List.
9. The tiers' numbers are set with billing (M6).
10. Self-hosted step counts go under the one telemetry switch.

## Sources

Read 2026-12-22:

- OpenFeature specification: evaluation context (3.1.1 the targeting key, 3.1.2 custom fields, 3.2.3
  merge order): https://openfeature.dev/specification/sections/evaluation-context; flag evaluation
  (1.4 evaluation details, 1.4.10 never throw, return the default):
  https://openfeature.dev/specification/sections/flag-evaluation; reasons and error codes:
  https://openfeature.dev/specification/types; hooks (before, after, error, finally; "providing data to
  telemetric tools"): https://openfeature.dev/specification/sections/hooks
- Pete Hodgson, Feature Toggles (aka Feature Flags), martinfowler.com, revised 2017-10-09 (release,
  experiment, ops and permissioning toggles; expiration dates and "time bombs"):
  https://martinfowler.com/articles/feature-toggles.html
- GitLab, Service Ping (weekly; opt-out for free self-managed; "Preview payload"):
  https://docs.gitlab.com/administration/settings/usage_statistics/; its development page (the
  payload's `uuid` and `hostname`; "not anonymous"):
  https://docs.gitlab.com/development/internal_analytics/service_ping/
- Grafana, configuration, `[analytics] reporting_enabled` ("doesn't track IP addresses, only counters
  of running instances, versions, dashboards, and errors"; every 24 hours):
  https://grafana.com/docs/grafana/latest/setup-grafana/configure-grafana/
- GDPR Art. 4(1) and 4(5), and Recital 26 (pseudonymised data attributable "by the use of additional
  information" is personal data; anonymous information is outside the Regulation), in gdpr-info.eu's
  reproduction of Regulation (EU) 2016/679: https://gdpr-info.eu/art-4-gdpr/,
  https://gdpr-info.eu/recitals/no-26/
- UK ICO, anonymisation guidance (under review after the Data (Use and Access) Act): about it,
  https://cy.ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/data-sharing/anonymisation/about-this-guidance/;
  pseudonymisation ("Pseudonymised data is personal data in the hands of someone who holds the
  additional information"; without it "may be anonymous information in their hands"):
  https://cy.ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/data-sharing/anonymisation/pseudonymisation/.
  ico.org.uk refused the automated read (403); the same pages were read on its cy.ico.org.uk host.
- L. Sweeney, k-anonymity: a model for protecting privacy, International Journal on Uncertainty,
  Fuzziness and Knowledge-based Systems 10 (5), 2002:
  https://dataprivacylab.org/dataprivacy/projects/kanonymity/index.html
- ResDAC, the CMS cell size suppression policy (no cell of 1 to 10; counter-suppression):
  https://resdac.org/articles/cms-cell-size-suppression-policy
- Plausible, data policy (the daily salt, "rotated and deleted every 24 hours"; no IP or User-Agent
  stored; no cookies): https://plausible.io/data-policy. PostHog's cookieless page was tried and did
  not serve its text.
- Stripe, Entitlements (features on products, active entitlements, the summary webhook, "persist these
  entitlements internally"): https://docs.stripe.com/billing/entitlements
- LaunchDarkly, Using entitlements to manage customer experience (permanent flags, segments, fallback
  risk): https://launchdarkly.com/docs/guides/flags/entitlements
- The Public Suffix List (supercookies; the private section): https://publicsuffix.org/; its guidelines
  (mutually untrusting parties, the `_psl` TXT record, "no way to expedite"):
  https://github.com/publicsuffix/list/wiki/Guidelines
- GitHub, New GitHub Pages domain: github.io, 2013-04-05:
  https://blog.github.com/news-insights/product-news/new-github-pages-domain-github-io/
- Vercel, Can I set a cookie from my Vercel project subdomain to vercel.app?:
  https://vercel.com/kb/guide/can-i-set-a-cookie-from-my-vercel-project-subdomain-to-vercel-app
