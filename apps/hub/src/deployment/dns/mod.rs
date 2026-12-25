//! DNS: the service's own names, kept at the DNS provider the operator connected (POA&M 96,
//! platform-foundations P5's DNS). For each of the service's hosts (the site and its `www.`, the
//! app at `public_url`, sign-in, MCP, the API and the operations panel, as `config::hosts` names
//! them, and on a hosted hub the wildcard `*.<suffix>` every space's address needs) the hub knows
//! the records it should have, reads what the provider in use holds, says whether each host is
//! right, missing or elsewhere, and sets them on the operator's say.
//!
//! Its records are DNS only, never proxied: the server's own edge terminates TLS, and MCP and
//! OAuth discovery must reach this hub itself. It touches only the service's hosts and only their
//! address records (A, AAAA, CNAME), never deletes any other record, and replaces a CNAME, a
//! proxied record or a stray address only at a host the operator names (`plan`).
//!
//! These are the operator's names, set with the operator's provider. A customer's own domain on
//! their own provider (POA&M 97) is theirs, through the connections gateway, tenant-scoped; it is
//! to reuse `zone`'s adapters and `act` with the customer's credentials and chain, never this
//! domain's provider.
//!
//! # Owns
//!
//! Nothing in Postgres: the records are the provider's. Each change is on the hub's home
//! tenant's audit chain (`dns.create`, `dns.update`, `dns.delete`), with the host, the record and
//! what it replaced, never a credential.
//!
//! # Serves
//!
//! - `/api/v1/dns` and `/api/v1/dns/fix` (`http::ENDPOINTS`), for Cloud Admin › Settings › DNS:
//!   read with `service:read`, set with `service:manage`; a fix asked for `text/event-stream`
//!   streams each of its steps as it is taken.
//! - `devagotchi hub dns status` and `devagotchi hub dns fix` (`cli`): the same on the server,
//!   what an installer runs before the owner claims the hub.
//! - `zone`: the seam to a DNS provider's API (platform-foundations D2), the kind's one trait
//!   with an adapter for every DNS entry in the catalog, given the provider's catalog entry and
//!   its credentials alone (`.ai/ops/patterns/integration.md`).
//! - `act`: an act on a zone whoever's names they are (find, judge, apply), each step said as
//!   it happens and each change in the caller's ledger.
//! - `domain`: a domain understood (who answers its DNS, from its nameservers; where it is
//!   registered, from RDAP; what to do next), `/api/v1/dns/domain` and `devagotchi hub dns
//!   domain`.
//! - `zone::proof`: an adapter proven against its vendor's real service with the operator's own
//!   credentials (`devagotchi hub dns prove`), and the record that releases it.
//!
//! # Settings
//!
//! - The server's public address, deploy-time: `DEVAGOTCHI_HUB_PUBLIC_IPV4` (every host's A
//!   record) and `DEVAGOTCHI_HUB_PUBLIC_IPV6` (its AAAA record, when set), read when the hub
//!   starts (`install.sh --ip`, `--ipv6`). An address that is not one stops the start.
//! - The DNS provider in use: Cloud Admin › Settings › Providers (`crate::ops::providers`).
//!
//! # Depends on
//!
//! `crate::ops::providers` (the DNS account in use, opened); `crate::engine::config` (the hosts);
//! `crate::identity::authz` and the Cloud Admin helpers (`tenancy::console::http`, `tenancy::web::roles`) for
//! who may read and set; `crate::identity::accounts` for the audit chain; `devagotchi-providers`
//! (the catalog entry an adapter reads); `crate::ops::providers::vendor` (every call to a provider).

pub mod act;
pub mod cli;
pub mod domain;
pub mod http;
pub mod model;
pub mod plan;
pub mod service;
pub mod zone;

#[cfg(test)]
pub(crate) mod tests;
