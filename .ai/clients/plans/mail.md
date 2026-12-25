---
status: active
category: clients
type: plan
updated: 2026-12-23
---

# Mail is one native domain: every sender through it, SMTP built in, every big sender's API, and Settings › Email

- Work order: POA&M items 241 to 245 in `.ai/poam.md` (and the mail halves of 07, 08, 10 and 113
  they take); the operator, 2026-12-23: "Devagotchi should support SMTP natively and offer a
  properly folder organized and nested taxonomy aligned where it has providers for all the big third
  party as well as support custom."
- Governs: `apps/hub/src/clients/notify/mail/`, `services/ops/providers/catalog/email/`, the email half of
  `services/ops/providers/src/model.rs`, `apps/web/src/routes/(cloud)/cloud/settings/email/`.
- Decisions: [ADR 0021](../../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md)
  (point 5: mail's owner is `notifications`, sub-domain `mail`; point 3: nesting stops two levels
  below a domain), [ADR 0022](../../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md)
  (the sender is a live setting the domain registers), [ADR 0023](../../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md),
  [ADR 0024](../../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md),
  [ADR 0027](../../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md);
  the [integration pattern](../../ops/patterns/integration.md); the vendors' facts in
  [the mail providers research](../../ops/research/2026-12-23-mail-providers.md).
- Objective: one sub-domain sends every email the product sends; the operator chooses a mailbox
  over SMTP, a sending service's API or any server on Cloud Admin › Settings › Email, proven before
  it is kept; a test arrives; the last sends and failures are seen; the sending domain's SPF, DKIM
  and DMARC records are checked and, where their values are known, set through the DNS provider.
- Non-goals: OAuth (XOAUTH2) to a mail server (Microsoft 365 after January 2027, Outlook.com); a
  real account at each vendor (each entry stays `verification.level: docs`); reading a vendor's
  per-account DKIM values from its API; inbound mail; marketing mail.

## The shape

`apps/hub/src/clients/notify/mail/` (the domain's folder is `notify` until 112's renames):

| File | Holds |
|---|---|
| `mod.rs` | The front door: Owns (`mail_sends`), Serves, Settings, Depends on. |
| `model.rs` | A message (`Outgoing`, 1 to 50 recipients), what came of it (`Sent`), why it was refused (`Failure`: the login refused, TLS failed, relay denied, the mailbox, the sender, limited, the vendor's refusal, unreachable, no answer in time, not a message, not set up), what it was for (`Purpose`), the one trait every way of sending implements (`Adapter`), and Settings › Email's wire types. |
| `service.rs` | `Mail`, the one sender: the provider in use, else the install's server (`auth.email`); every send kept; `/healthz`'s `mail`; the adapter table (`ADAPTERS`) and `open`, `send_through` (the connections' `email_send` on a customer's key). |
| `store.rs` | `mail_sends` (migration 0075): each send, the recipient masked, the newest 500. |
| `http.rs` | `notify_mail_get`, `_save`, `_test`, `_records_get`, `_records_set`, listed with notify's. |
| `smtp/` | SMTP through lettre: STARTTLS on 587 required, TLS on 465, plain only to loopback, AUTH PLAIN then LOGIN, a certificate given for a server the platform does not trust, each refusal said as what it is. Every SMTP entry, preset or custom, and the install's server use it. |
| `postmark/`, `resend/`, `sendgrid/`, `mailgun/`, `amazon_ses/`, `brevo/`, `mailjet/`, `sparkpost/` | One adapter per sender, every call through `providers::vendor` (the entry's origin, its auth, retries, scrubbing). Mailgun and SparkPost serve their US and EU entries. |
| `records/` | The sending domain's records: planned from the entry's `domain_records`, the one SPF record merged never doubled, read through the hub's resolver, set through `dns::zone` with each change on the home tenant's chain. |
| `tests/` | `smtp` (the adapter against stand-in servers), `conformance` and `requests` (every API adapter against its vendor's stand-in), `http` and `records` (Settings › Email on Postgres), `stand_in/` (a mail server and each vendor). |

Who may: seen with `service:read`; chosen and tested with `settings:manage` (its label names
email); the records set with `service:manage`, as every DNS change is (`dns_fix`).

## Milestones

| Id | Milestone | Depends on | Evidence that closes it | State |
|---|---|---|---|---|
| M1 | One sender: every sender calls `Mail`; `/admin`'s mail card, `StoredMail`, `MailCell` and `notify/mail.rs` gone (241) | none | `notify::mail`, `identity::onboarding::tests::{reset, claim_mail}`, `identity::tests::providers`, `tenancy::tests::access`, `connections::email` on Postgres; `tests/claim_browser.py` | built |
| M2 | SMTP through lettre, the mailbox presets and custom SMTP (242) | M1 | `notify::mail::tests::smtp`; `devagotchi-providers`' tests | built |
| M3 | The API adapters through one conformance suite (243) | M1 | `notify::mail::tests::{conformance, requests}` | built |
| M4 | The catalog as the one source: kind, fields, links, records, docs (244) | none | `cargo test -p devagotchi-providers` | built |
| M5 | Cloud Admin › Settings › Email (245) | M1 to M4 | `notify::mail::tests::{http, records}`; the page's stories and test; the browser check | built |
| M6 | On the preview server: a provider chosen, a test arrived, the records set | M5, a push | the operator, on devagotchi.com | pending |

## Progress

- 2026-12-23: built on branch `mail-native`. The vendors' facts read from their own pages (the
  research note). SMTP moved from the hub's own client to lettre (the same rustls, aws-lc-rs and
  platform verifier; two new crates, `email-encoding` and `quoted_printable`, both permissive);
  18 email entries (custom SMTP; Google, Microsoft 365, Zoho, Fastmail, iCloud, Proton, Proton
  Bridge; Postmark, Resend, SendGrid, Mailgun US and EU, Amazon SES, Brevo, Mailjet, SparkPost
  US and EU). The catalog's `links` follow the runbook's shape (`create`, `docs`, `sign-up`).

## Decision log

- Mail is `notify/mail/`, a sub-domain of `notify` (ADR 0021's `notifications`), its vendor adapters
  directly under it (`notify/mail/postmark/`), not under a `providers/` folder: ADR 0021 point 3
  stops nesting two levels below a domain, and `notify/mail/providers/<vendor>/` would be three;
  it is the same shape as `dns/zone/<vendor>/`.
- lettre, not the hub's own SMTP: AUTH LOGIN, a `Date` and a `Message-ID`, encoded non-ASCII
  headers and bodies, and the protocol's refusals by step, from a maintained crate on the hub's TLS
  stack; deny.toml allows it (MIT; no OpenSSL, no native TLS). A body line of 76 characters or more
  goes as quoted-printable, so the tests' stand-ins decode what they receive.
- A key limited to sending is proven by the refusal its vendor gives a read (`Check.limited`):
  Resend's `restricted_api_key`, SES's `AccessDenied`, SparkPost's 403. Mailgun's sending key may
  only send, so its check is a message in test mode.
- The sender (`mail.from`) and the per-address limit are live settings (ADR 0022), shown on `/admin`
  too; the install's `auth.email` stays the deploy-time seed.
- Each send is kept with the recipient masked (`a…@example.com`), never whole. Its line in the
  hub's log (POA&M 194's `act`, once the row commits: `mail.sent` or `mail.refused`, with the
  purpose, the provider and the failure) names no recipient at all; choosing a provider writes
  `mail.chosen`; a record set is on the home tenant's chain, which logs its own.
- `/admin`'s saved mail server is deleted by migration 0075 (pre-release, no conversion): an install
  that used it chooses its provider again on Settings › Email.
- No release flag for untried mail adapters (DNS has `dns.untried_adapters`): a refused send is
  logged and seen on the page, and nothing at the vendor changes; recorded so it can be revisited.

## Outcome

Open until M6.
