# The bar: what a commercial SaaS is held to, and where Devagotchi stands

What experienced developers check first when they judge a hosted product and its code: how it is
organised, how it keeps data apart, how people prove who they are, who may do what, how it ships,
how it is watched, and what a paying customer can expect. Each line names the practice in the
words the industry uses (`.ai/lexicon.yaml` explains them), where it stands today, and the file or
plan row that shows it. **Met**: built and tested. **Partial**: built in part, the rest has a row.
**Missing**: not built; the row that builds it.

Checked against the code on 2026-12-18. A line changes only with the code or the row that proves it.

## 1. Code and structure

| Practice | Stands | Shown by |
|---|---|---|
| Code organised by domain, each with the same role files; the rules are tests | Met | `.ai/patterns/layout.md`, `devtool/bebop` |
| One typed API contract per endpoint; the UI's client generated from it | Met | `.ai/patterns/api.md`, `devtool/api-codegen` |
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
