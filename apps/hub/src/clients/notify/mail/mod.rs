//! Mail: the one way the hub sends email (ADR 0021 point 5: `notifications` › `mail`; the
//! domain's folder is `notify` until its rename, POA&M 112). Every sender in the product calls
//! its service: sign-in links, password resets, the claim mail, an ask's mail, early access's,
//! a test from Cloud Admin or the command line, and the connections' `email_send` on a customer's
//! own key. The way mail goes is the email provider in use (Cloud Admin › Settings › Email, or ›
//! Providers), else the install's own server (`auth.email`), and nothing else.
//!
//! The seam follows the integration pattern (`.ai/ops/patterns/integration.md`): each catalog
//! entry (`services/ops/providers/catalog/email/`) opens one adapter with its credentials alone, every
//! SMTP entry the one SMTP adapter (`smtp`, through lettre), every API entry its vendor's
//! (`postmark`, `resend`, `sendgrid`, `mailgun`, `amazon_ses`, `brevo`, `mailjet`, `sparkpost`,
//! each through `providers::vendor`), all behind one trait (`model::Adapter`) and one conformance
//! suite against stand-ins (`tests/`).
//!
//! # Owns
//!
//! In the hub's Postgres: `mail_sends` (migration 0075): each send, its purpose, provider and
//! outcome, the recipient masked, the newest 500 kept.
//!
//! # Serves
//!
//! - Its typed API (`http`, `records::http`, in notify's `ENDPOINTS`), for Cloud Admin › Settings › Email:
//!   `notify_mail_get` and `notify_mail_records_get` with `service:read`; `notify_mail_save` and
//!   `notify_mail_test` with `settings:manage`; `notify_mail_records_set` with `service:manage`,
//!   as every DNS change.
//! - `Mail` (`service`), to every sender; `service::send_through`, to the connections' `email_send`.
//! - `/healthz` `mail` (`Mail::status`), and `devagotchi hub check-mail` (`crate::engine::cli`).
//! - `records`: the DNS records a sending domain needs for its provider, read in DNS and set
//!   through the DNS provider in use.
//!
//! # Settings
//!
//! - Deploy-time: `auth.email` (the install's server: its URL, password, sender), the seed while
//!   no provider is in use.
//! - Live (`crate::engine::config::live`): `mail.from`, the address mail is sent as, and
//!   `mail.per_address_per_hour`, set on Settings › Email and the settings page.
//! - The email provider in use and its credentials: `crate::ops::providers`.
//!
//! # Depends on
//!
//! `crate::ops::providers` (the account in use, opened; `vendor` for every API call), `devagotchi-providers`
//! (the catalog), `crate::deployment::dns` (the DNS provider's zone, for the records), `crate::commercial::tenancy::address`
//! (the resolver records are read with), `crate::identity::authz` (who may), `crate::engine::store`, `lettre`.
//! Area card: `.ai/clients/README.md` (its category, by `.ai/taxonomy.toml`); plan:
//! `.ai/clients/plans/mail.md`.

pub mod amazon_ses;
pub mod brevo;
pub mod http;
pub mod mailgun;
pub mod mailjet;
pub mod model;
pub mod postmark;
pub mod records;
pub mod resend;
pub mod sendgrid;
pub mod service;
pub mod smtp;
pub mod sparkpost;
pub mod store;

#[cfg(test)]
pub(crate) mod tests;
