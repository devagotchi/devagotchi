//! Where a domain is registered, from RDAP, the Registration Data Access Protocol that replaced
//! WHOIS for every ICANN-accredited registry: IANA's bootstrap registry for DNS
//! (`https://data.iana.org/rdap/dns.json`, RFC 9224) names the registry's RDAP server for the
//! domain's top-level domain, and that server answers `domain/<name>` (RFC 9082 §3.1.3) with the
//! domain object (RFC 9083 §5.3): its registrar (the entity whose role is `registrar`, its name
//! in the jCard's `fn` and its IANA Registrar ID in `publicIds`, §4.8), its status (§4.6), its
//! registration and expiration dates (`events`, §4.5) and its nameservers. Asked over HTTPS only
//! (RFC 7480 §4.1), `Accept: application/rdap+json` (§4.2), a redirect followed at most
//! [`service::REDIRECTS`] times (§5.2), with a deadline on each call; 404 is "not registered
//! there" (§5.3), 429 "asked too often" (§5.5). Read on 2026-12-23 from the RFCs at
//! rfc-editor.org and IANA's registry page (https://www.iana.org/assignments/rdap-dns/).
//!
//! What is sent is the domain's name, to IANA and to the registry: public data, no account.
//! A top-level domain with no RDAP service in the bootstrap (some country codes) is said so,
//! never guessed; nor is WHOIS asked in its place.
//!
//! # Owns
//!
//! The bootstrap registry, kept in memory for a day.
//!
//! # Serves
//!
//! [`service::Rdap`], to `super::service`.
//!
//! # Settings
//!
//! None. Tests send every call to a stand-in (`Rdap::send_to`).
//!
//! # Depends on
//!
//! `reqwest` (HTTPS, no redirect of its own), `serde_json`.

pub mod model;
pub mod service;
