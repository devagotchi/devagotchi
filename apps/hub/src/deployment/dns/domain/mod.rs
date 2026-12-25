//! A domain understood: given a domain (the service's own, a space's, a customer's), the hub
//! finds who answers its DNS and where it is registered, and says what the operator does next,
//! with the page where they do it: "your domain's DNS is at X (connect X here), registered at Y,
//! expires on Z", and when the DNS host and the registrar differ, that the hub needs the DNS host
//! (it sets records where DNS is answered; the registrar only says which nameservers answer).
//!
//! - Who answers its DNS: its NS records through the hub's resolver (the nearest name at or above
//!   it with NS records of its own; `tenancy::address::lookup`, the one resolver), matched to the
//!   DNS catalog's nameserver patterns, kept as data in each entry
//!   (`services/ops/providers/catalog/dns/*.json` `nameservers`), or to a registrar's own DNS with no
//!   API (`services/ops/providers/registrars/*.json` `nameservers`).
//! - Where it is registered: RDAP (`rdap`), the registrar matched to the registrar catalog by its
//!   IANA Registrar ID, with the page where its nameservers are changed.
//! - What to do: connect the DNS host, set its records by hand while its adapter is not yet
//!   proven, or move the nameservers to a DNS host the hub sets records at (the provider in use,
//!   else the catalog's recommended one), with the pages to do it.
//!
//! Without the Public Suffix List, a name under a two-label public suffix that does not exist
//! (`nothing.co.uk`) finds that suffix's nameservers; RDAP then finds no registration, and the
//! answer says the domain is to be registered.
//!
//! # Owns
//!
//! Nothing in Postgres. The RDAP bootstrap registry, in memory (`rdap`).
//!
//! # Serves
//!
//! - `GET /api/v1/dns/domain` (`http::DNS_DOMAIN_GET`, in the DNS domain's `ENDPOINTS`), for
//!   Cloud Admin › Settings › DNS, the setup guide and the deployment view: the service's own
//!   domain, with `service:read`.
//! - `devagotchi hub dns domain (--name DOMAIN | --config ABS_JSON) [--json]` (`cli`): the same
//!   on any server, before a hub is installed.
//! - [`service::facts`] and [`service::judge`], to any domain whose domain it is (a space's own
//!   domain, `crate::commercial::tenancy::address`, judged for its own DNS connection).
//!
//! # Settings
//!
//! The resolver's (`DEVAGOTCHI_HUB_RESOLVERS`, deploy-time). None of its own.
//!
//! # Depends on
//!
//! `tenancy::address::lookup` (the resolver), `devagotchi-providers` (the DNS catalog's
//! nameserver patterns and links, the registrars), `super::zone` (which adapters exist and are
//! released), `super::service` (the provider in use, who may), `reqwest` (RDAP, in `rdap`).

pub mod cli;
pub mod http;
pub mod model;
pub mod rdap;
pub mod service;
