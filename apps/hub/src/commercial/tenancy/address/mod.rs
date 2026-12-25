//! A space's address page (cloud-edition C13 and C15, POA&M 97): where its AI apps connect, the
//! username it takes, and a domain of its own. A space adds its domain; the hub gives it two
//! records to set (a TXT record with a token of its own that proves the domain is the space's,
//! and an A record, with an AAAA when the server has IPv6, that points it at the service) and
//! checks both in DNS; only when both check out does the domain become the space's `custom` host
//! (`crate::commercial::tenancy::hosts`), which the edge then gets a certificate for on its first visit. The
//! space may have the hub set the records for it through its own connection to its DNS provider
//! (`crate::connections`, its own key; never the service's provider), else it sets them by hand.
//! On its domain, signing in is handed off to the hub's sign-in address and back (`web`).
//!
//! The rules a domain is held to (`model::refusal`, `store::add`): not the service's own domain
//! or a name under it (`domain_is_the_service`), not an address under one of the service's
//! suffixes (`domain_is_an_address`), within the plan's `domains` limit (`plan_limit`), at
//! most three waiting at once. A domain another space holds may be added; it moves only when this
//! space's own TXT record proves it, and the space it leaves sees that on its chain. A space
//! replaces its live domain by adding the new one with `replaces`: the old one goes when the new
//! one checks out.
//!
//! # Owns
//!
//! `tenancy_domains` (each space's domains, their tokens and what the last check found) and
//! `tenancy_handoffs` (the hand-off's one-time codes, as hashes), migration 0067, both under the
//! space's row-level security; `auth_sessions.host`, the domain a session was handed off to.
//!
//! # Serves
//!
//! - `/api/v1/tenancy/address` and its changes (`http::ENDPOINTS`, joined to the `tenancy`
//!   client), for `/account/address` (`apps/web/src/routes/(space)/account/address/`).
//! - The spaces' live domains, from memory ([`service::Domains`]), for the edge's on-demand
//!   certificate check (`web::tls::tls_ask`, `GET /tls/ask?domain=`), which asks after the
//!   service's own names and the spaces' addresses too.
//! - The hand-off: `/auth/handoff/start`, `/auth/handoff`, `/auth/handoff/finish` (`web`), and
//!   the layer that sends a signed-out visitor of a space's domain into it.
//!
//! # Settings
//!
//! - The server's public address, deploy-time (`DEVAGOTCHI_HUB_PUBLIC_IPV4`, `_IPV6`,
//!   `crate::deployment::dns`): what a domain's address record points at. Unset: no space can add a domain.
//! - `DEVAGOTCHI_HUB_RESOLVERS`, deploy-time (`lookup`): the DNS resolvers a check asks.
//! - A plan's `domains` limit: the site's plans or a hosted edition's `PlanPolicy`.
//!
//! # Depends on
//!
//! `crate::commercial::tenancy::hosts` (the hosts, the routing), `crate::identity` (the sessions, the chain),
//! `crate::connections` (a space's DNS connection), `crate::deployment::dns` (its zone adapters, its address,
//! its record plan), `crate::site` (the plans).

pub mod http;
pub mod lookup;
pub mod model;
pub mod records;
pub mod service;
pub mod store;
pub(crate) mod web;

#[cfg(test)]
pub(crate) mod tests;
