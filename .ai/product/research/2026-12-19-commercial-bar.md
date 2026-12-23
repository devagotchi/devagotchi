---
status: active
category: product
type: research
updated: 2026-12-19
---

# The bar: what a commercial SaaS is held to, and where Devagotchi stands

What experienced developers check first when they judge a hosted product and its code: how it is
organised, how it keeps data apart, how people prove who they are, who may do what, how it ships,
how it is watched, and what a paying customer can expect. Each line names the practice in the
words the industry uses (`.ai/lexicon.yaml` explains them), where it stands today, and the file or
plan row that shows it. **Met**: built and tested. **Partial**: built in part, the rest has a row.
**Missing**: not built; the row that builds it.

Checked against the code on 2026-12-18; sections 8 to 11 added 2026-12-19 (operator: "get serious real checklist to ensure we are aligned with modern practices"). A line changes only with the code or the row that proves it.

## 1. Code and structure

| Practice | Stands | Shown by |
|---|---|---|
| Code organised by domain, each with the same role files; the rules are tests | Met | `.ai/engine/patterns/layout.md`, `devtool/bebop` |
| One typed API contract per endpoint; the UI's client generated from it | Met | `.ai/engine/patterns/api.md`, `devtool/api-codegen` |
| Catalogs as data (AI clients, providers): one file per entry, sourced, compiled in | Met | `engine/connectors`, `engine/providers` |
| A design system with a story for every component | Met | `ui/src/coldlight`, Storybook |
| Queries through a query builder, raw SQL only in migrations | Partial | SeaQuery in `providers` and `authz`; the rest: commercial-launch 2.2 |
| Every screen in the app, none server-drawn | Partial | 64 server-drawn pages remain: components.md C3, C5, C7 |

## 2. Data

| Practice | Stands | Shown by |
|---|---|---|
| Postgres, each tenant's rows kept apart by row-level security | Met | `engine/hub/migrations/0007_tenant_rls.sql` |
| Forward-only migrations, run and tested on every start | Met | `engine/hub/migrations`, `platform/store` |
| One Postgres major everywhere (19) | Partial | a new stack runs 19 (`deploy/compose/env.sh`); a stack installed before keeps 18 until its upgrade: commercial-launch 2.1 |
| Secrets sealed, never shown again, only a hint | Met | `engine/hub/src/identity/sealed.rs`, `engine/hub/src/providers` |
| Nightly backups | Met | `deploy/compose/backup.sh` and its timer |
| A restore proven from a real backup | Missing | commercial-launch 9.10 |

## 3. Identity: email first, then stronger

A person starts with an email address and steps up. The levels are NIST SP 800-63B-4's
authenticator assurance levels (AAL).

| Level | What proves the person | Stands | Shown by |
|---|---|---|---|
| AAL1 | An email sign-in link, or an email and password | Met | `identity/accounts/email.rs`, `identity/accounts/passwords` |
| AAL1 | Google, GitHub, any OpenID Connect provider | Met | `identity/web/providers.rs`; Microsoft, Apple, GitLab from the catalog: platform-foundations P5 |
| AAL2 | A passkey (WebAuthn) | Met | `identity/accounts/passkey` |
| AAL2 | An authenticator app (TOTP) as a second factor | Missing | to add to sign-in-and-sessions |
| AAL2 | Recovery codes: single-use, stored hashed, shown once | Missing | removed with the built-in account (2026-12-19); every account's from its Security page: to add |
| AAL3 | Staff on a hardware-bound passkey, and step-up before privileged actions | Missing | commercial-launch 3.3 |

| Practice | Stands | Shown by |
|---|---|---|
| Sessions a person can see and end | Met | sign-in-and-sessions S1 |
| A fresh sign-in (10 minutes) before changing a password | Met | `FRESH_SECS`, `identity/accounts/sessions` |
| No default or built-in account: the person with the server makes their own on a one-time setup link; lost access is recovered on the server (`devagotchi hub owner`) | Met | `identity/accounts/claim`, `ai-operated-deployment.md` "First run" |
| An organisation brings its own sign-in (SSO: OIDC, then SAML) | Missing | to add |
| An organisation's people provisioned from its directory (SCIM) | Missing | to add, after SSO |

## 4. Organisations and access

| Practice | Stands | Shown by |
|---|---|---|
| A tenant per person or per organisation | Met | migration 0017 (`kind`: account, organisation) |
| Organisation roles, teams, project roles, invites | Met | `engine/hub/src/tenancy/orgs` |
| Staff access by permission (`domain:action`), built-in roles, the same check in Postgres | Partial | `engine/hub/src/authz` (R1, R2); call sites and policies R3; the roles screen R4 |
| Least privilege for AI: scoped tokens and keys | Met | OAuth scopes, API key scopes (`identity/accounts/api_keys`) |
| A tamper-evident audit trail | Met | the hash-chained `audit_entries` (`engine/hub/src/ops/audit`) |
| Support opens a customer's space only with consent, for a time | Missing | commercial-launch 3.4 |

## 5. Delivery

| Practice | Stands | Shown by |
|---|---|---|
| A fast CI report on every push; the full matrix nightly | Met | `.github/workflows/ci.yml` |
| Every main commit built as an image with signed build provenance | Met | `.github/workflows/image.yml` (core; the commercial image: ai-operated-deployment S10) |
| Servers follow the image and roll back an unhealthy one | Met | `deploy/compose/install.sh` (update timer) |
| A runbook an AI follows, its steps as data, every operator input classed | Met | `deploy/SETUP.md`, `deploy/setup.json` |
| A dependency policy | Met | `deny.toml` |
| Staging before production | Missing | commercial-launch 9.11 |

## 6. Observability

| Practice | Stands | Shown by |
|---|---|---|
| Structured logs with a request id across processes | Met | `platform/diagnostics` |
| Traces and metrics over OpenTelemetry (OTLP) | Missing | platform-foundations T1 |
| Error tracking | Missing | platform-foundations T1, T3 |
| A status page, alerts, service level objectives | Missing | commercial-launch 9.7, 9.8 |

## 7. What a paying customer expects

| Practice | Stands | Shown by |
|---|---|---|
| Plans with limits | Met | `tenancy_plans`, plan limits |
| Subscriptions and one-time purchases through a payment provider | Partial | the provider catalog; billing in the commercial repository (billing.md), credits: commercial-launch 4.6 |
| Terms and privacy, linked from sign-up | Partial | commercial-launch 9.1 |
| A person exports and deletes their own data | Missing | commercial-launch 9.2 |
| Mail that arrives (SPF, DKIM, DMARC) | Missing | commercial-launch 9.3 |

## 8. Installing and running the server

The pattern current self-hosted products document (Coolify, Portainer, Docker's own install
pages): the operator brings a fresh virtual machine with a supported long-term-support OS, one
line installs everything, and the server is then run with one command of the product's own.

| Practice | Stands | Shown by |
|---|---|---|
| A fresh VM with a supported LTS OS (Ubuntu 24.04 LTS, Debian 12 or 13), checked by the installer, which refuses any other | Partial | Debian and Ubuntu checked (`install.sh`); arm64 for the commercial image: ai-operated-deployment S10 |
| The VM made in one step: a cloud-init file pasted as the provider's "user data" when the VM is created, which installs and prints the setup link | Missing | ai-operated-deployment S13 |
| One line installs Docker, the stack, TLS, the update and backup timers | Met | `deploy/compose/install.sh` |
| Everything on the server under one name, `devagotchi`: folder, config, Compose project, containers, volumes, systemd units | Partial | project, containers and volumes are; the folder is `/opt/devagotchi-hub` and the units `devagotchi-hub-*`: S14 |
| One command to run the server (`devagotchi status`, `logs`, `update`, `backup`, `restore`, `claim-link`, `owner`, `uninstall`), as `gitlab-ctl` does | Missing | today `docker compose exec -T hub devagotchi hub …`: S14 |
| Only SSH, 80 and 443 reachable; SSH by key; security updates applied by themselves | Missing | S15 |
| A server with no domain yet answers on its IP address with a certificate | Missing | S8 |
| Update channels, automatic updates, rollback of an unhealthy image | Met | `install.sh --channel`, `update.sh` |
| Backups kept off the server, a restore proven | Partial | nightly on the server; commercial-launch 9.10 |
| Uninstall removes what was installed and keeps the data unless told | Missing | S14 |

## 9. White label: a product others sell as their own

The operating system's names stay `devagotchi`, as a vendor appliance's internals do; everything a
person sees carries the reseller's brand.

| Practice | Stands | Shown by |
|---|---|---|
| Every word, name, colour and picture a person sees comes from the site, and no product name is in the hub's code | Met | `engine/hub/src/site`, the brand test |
| The installed phone app and its notifications named by the site | Met | `site/pwa.rs`, `ui/src/service-worker/notify.ts` |
| Each customer's own domain, with its certificate made automatically | Partial | `hosts`; per-customer domains: commercial-launch 1.1, ADR 0006 I9 |
| A reseller's own plans, prices and legal pages | Partial | plans and site pages; billing 4.3 |
| A licence the product enforces per edition | Partial | BSL 1.1 (`license.md`); no edition key |

## 10. The screens: a solo developer's product with no shortcuts in its UI

| Practice | Stands | Shown by |
|---|---|---|
| One taxonomy, the engine's domains, grouping the navigation, the settings and the search alike | Missing | the customer app is ten one-off pages at one level; identity, providers, events, knowledge and a person's settings have no route folder (ui.md U3, U21) |
| Every domain the same four pages (overview, list, detail, settings), every page folder the same eight files | Missing | no domain has all four; folders differ (some keep their words and fixtures, some borrow their parent's); Revenue → Plans has no story or test (ui.md U21) |
| Every overview number opens its rows, every row opens its detail | Missing | no detail page exists: no route takes an id |
| A list's views (cards, table, timeline) of the same rows, its view and filter in the address | Missing | ui.md U21 |
| Speed budgets met (LCP ≤ 2.5 s, INP ≤ 200 ms, CLS ≤ 0.1), checked in CI and measured from real people | Missing | nothing measures them (ui.md U22 Q1) |
| A command menu (Ctrl+K) and keyboard shortcuts on every screen | Missing | only components' own keys (Tabs, Popover, Tooltip) (U22 Q9, Q10) |
| Undo instead of "are you sure?"; optimistic changes; skeletons, no layout shift | Missing | none in the app (U22 Q3, Q4, Q6) |
| Each person's views, filters, last tab and project remembered; drafts kept | Missing | none in the app (U22 Q8, Q11) |
| Copy beside every id and link; times relative with the exact time on hover | Partial | copy buttons on 20 screens; no detail pages to link (U22 Q13) |
| Empty states that say what fills them | Partial | some screens (U22 Q15) |
| One Settings area grouped by the taxonomy, for a person and for the operator | Partial | the operator's Providers and Service in the app; the rest on the server-drawn `/admin` and account pages |
| Every setting has a screen, counted, and the count of those without one only falls | Partial | 12 of 118 in the app (commercial-launch 4.5); no ratchet yet |
| Every action has a screen | Missing | 91 of 108 actions have none: commercial-launch 5.8 |
| Every screen has its loading, empty, refused and done states, each a story | Partial | the converted screens; 64 server-drawn pages remain |
| Accessible: keyboard, screen reader, contrast (WCAG 2.2 AA), checked in CI | Partial | ColdLight's tests; no axe scan in CI: mobile-experience P2f |
| Phone-first: every screen at 390 px with no sideways scroll | Partial | the phone pages, checked in CI; the converted app: to check |
| Help where a word is used (the glossary on screen) | Partial | knowledge drops; commercial-launch 8.5 |

## 11. The phone as the assistant

What the phone is for: what needs the person reaches them, and they decide, in plain screens,
what may happen without asking. References: iOS and Android permission prompts (allow once,
while using, never), Claude Code's allow, ask and deny rules per project, GitHub's fine-grained
tokens.

| Practice | Stands | Shown by |
|---|---|---|
| Push that reaches a real phone (iPhone from the Home Screen, Android) | Partial | sent only to a fake push service so far: mobile-experience P2g, O6 |
| Installs, opens offline, sends what it queued on reconnect | Partial | offline built (O1); queued writes: O3 |
| The person chooses what reaches them: by kind of event, by project, quiet hours | Missing | mobile-experience A1 |
| An approval answers with a scope: this once, for this task, always in this project, never; each exception listed and taken back in one tap | Missing | mobile-experience A2 |
| Full access only per project, marked experimental, for a set time | Missing | mobile-experience A3 |
| Full access everywhere only after a fresh passkey check, typed confirmation, an end time and an audit line: the person works for it | Missing | mobile-experience A3; commercial-launch 3.3 |
| Each AI app's grants as switches the person sees and changes | Partial | the five switches per connected app (`/apps`); not yet as rules on the phone |
