//! Mail's records: the DNS records the domain mail is sent from needs for the provider in use to
//! deliver it and pass SPF, DKIM and DMARC (POA&M 245, closing 10's records half), as that
//! provider's catalog entry lists them, read in DNS and set through the DNS provider in use.
//!
//! # Owns
//!
//! Nothing: the records are the DNS provider's. Each one set is on the home tenant's audit chain
//! (`mail.record.create`, `mail.record.update`), with its name and value.
//!
//! # Serves
//!
//! `notify_mail_records_get` and `notify_mail_records_set` (`http`), over `service::read` and
//! `service::set`.
//!
//! # Settings
//!
//! None of its own: the sender (`mail.from`), the email and the DNS providers in use.
//!
//! # Depends on
//!
//! `super::service` (the sender), `crate::ops::providers` (the providers in use), `crate::deployment::dns::zone`
//! (the DNS provider's records), `crate::commercial::tenancy::address::lookup` (the resolver),
//! `crate::identity::accounts` (the audit chain).

pub mod http;
pub mod model;
pub mod service;
