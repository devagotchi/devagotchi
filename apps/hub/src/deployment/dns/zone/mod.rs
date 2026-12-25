//! Zones: a domain's records at its DNS provider, through the provider's API (platform-foundations
//! D2: what cannot be a field of the catalog is an adapter, plain tested code). The kind's one
//! trait, [`Adapter`]: find the zone that holds a name, read a name's records, create one,
//! overwrite one, delete one. Every DNS entry in the catalog has an adapter here, and every
//! adapter passes the same conformance suite against a stand-in that answers as its vendor's
//! documentation says (`super::tests::conformance`; `.ai/ops/patterns/integration.md`).
//!
//! An adapter is opened with the provider's catalog entry and its credentials alone, through the
//! one way the hub calls a vendor (`providers::vendor::Vendor`: the entry's origin only, the
//! credentials as the entry carries them, throttled calls tried again): nothing here knows whose
//! domain it is. The service's own names (`super::service`, the operator's provider in Cloud
//! Admin) use it today; a customer's own domain on their own provider (POA&M 97: the connections
//! gateway, tenant-scoped, the customer's credentials) opens the same adapters with theirs.
//!
//! A provider without an adapter opens as `None`: its caller lists the records to set by hand.
//! No credential is in any error.
//!
//! # Owns
//!
//! Nothing: the records are the provider's.
//!
//! # Serves
//!
//! [`open`], [`supports`], [`tried`] and the [`Zone`] they open, to `super::act` and
//! `super::service`, and to a space's own domain (`crate::commercial::tenancy::address`); [`proof`], the run
//! that proves an adapter against its vendor's real service and the record that releases it.
//!
//! # Settings
//!
//! None: the provider and its credentials are the caller's.
//!
//! # Depends on
//!
//! `devagotchi-providers` (the entry), `crate::ops::providers::vendor` (the call).

pub mod azure_dns;
pub mod bunny;
pub mod cloudflare;
pub mod desec;
pub mod digitalocean;
pub mod dnsimple;
pub mod gandi;
pub mod godaddy;
pub mod google_cloud_dns;
pub mod hetzner;
pub mod ionos;
pub mod linode;
pub mod model;
pub mod namecheap;
pub mod namecom;
pub mod namesilo;
pub mod ovhcloud;
pub mod porkbun;
pub mod proof;
pub mod route53;
pub mod vercel;
pub mod vultr;

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use devagotchi_providers::{Kind, Provider};

use crate::ops::providers::vendor::{self, Answer, Vendor};
use model::{Found, NewRecord, Record, ZoneError};

/// What an adapter's call comes to, later.
pub type Pending<'a, T> = Pin<Box<dyn Future<Output = Result<T, ZoneError>> + Send + 'a>>;

/// A DNS provider's zones, as one set of credentials reaches them. Each method is one act at the
/// vendor, said in the vendor's own words when it fails.
pub trait Adapter: Send + Sync {
    /// The zone that holds `name`: `name` itself or its nearest parent the credentials reach.
    fn find<'a>(&'a self, name: &'a str) -> Pending<'a, Option<Found>>;
    /// Every record at exactly `name` in `zone`, of any type.
    fn records<'a>(&'a self, zone: &'a Found, name: &'a str) -> Pending<'a, Vec<Record>>;
    /// `record` added beside whatever else is at its name.
    fn create<'a>(&'a self, zone: &'a Found, record: NewRecord<'a>) -> Pending<'a, ()>;
    /// The record `id` made `record` (the same type), DNS only.
    fn overwrite<'a>(
        &'a self,
        zone: &'a Found,
        id: &'a str,
        record: NewRecord<'a>,
    ) -> Pending<'a, ()>;
    /// The record `id` gone, and nothing else.
    fn delete<'a>(&'a self, zone: &'a Found, id: &'a str) -> Pending<'a, ()>;
}

/// How an adapter is made from its vendor's API.
type Open = fn(Vendor) -> Box<dyn Adapter>;

/// One adapter: its entry's id in the DNS catalog, how it is opened, and its proof record
/// (`<vendor>/proof.json`, `proof::model::Proof`), which says whether it has been run against
/// its vendor's own service.
struct Entry {
    id: &'static str,
    open: Open,
    proof: &'static str,
}

/// Every adapter, by its entry's id in the DNS catalog.
const ADAPTERS: &[Entry] = &[
    Entry {
        id: azure_dns::ID,
        open: azure_dns::open,
        proof: include_str!("azure_dns/proof.json"),
    },
    Entry {
        id: bunny::ID,
        open: bunny::open,
        proof: include_str!("bunny/proof.json"),
    },
    Entry {
        id: cloudflare::ID,
        open: cloudflare::open,
        proof: include_str!("cloudflare/proof.json"),
    },
    Entry {
        id: desec::ID,
        open: desec::open,
        proof: include_str!("desec/proof.json"),
    },
    Entry {
        id: digitalocean::ID,
        open: digitalocean::open,
        proof: include_str!("digitalocean/proof.json"),
    },
    Entry {
        id: dnsimple::ID,
        open: dnsimple::open,
        proof: include_str!("dnsimple/proof.json"),
    },
    Entry {
        id: gandi::ID,
        open: gandi::open,
        proof: include_str!("gandi/proof.json"),
    },
    Entry {
        id: godaddy::ID,
        open: godaddy::open,
        proof: include_str!("godaddy/proof.json"),
    },
    Entry {
        id: google_cloud_dns::ID,
        open: google_cloud_dns::open,
        proof: include_str!("google_cloud_dns/proof.json"),
    },
    Entry {
        id: hetzner::ID,
        open: hetzner::open,
        proof: include_str!("hetzner/proof.json"),
    },
    Entry {
        id: ionos::ID,
        open: ionos::open,
        proof: include_str!("ionos/proof.json"),
    },
    Entry {
        id: linode::ID,
        open: linode::open,
        proof: include_str!("linode/proof.json"),
    },
    Entry {
        id: namecheap::ID,
        open: namecheap::open,
        proof: include_str!("namecheap/proof.json"),
    },
    Entry {
        id: namecom::ID,
        open: namecom::open,
        proof: include_str!("namecom/proof.json"),
    },
    Entry {
        id: namesilo::ID,
        open: namesilo::open,
        proof: include_str!("namesilo/proof.json"),
    },
    Entry {
        id: ovhcloud::ID,
        open: ovhcloud::open,
        proof: include_str!("ovhcloud/proof.json"),
    },
    Entry {
        id: porkbun::ID,
        open: porkbun::open,
        proof: include_str!("porkbun/proof.json"),
    },
    Entry {
        id: route53::ID,
        open: route53::open,
        proof: include_str!("route53/proof.json"),
    },
    Entry {
        id: vercel::ID,
        open: vercel::open,
        proof: include_str!("vercel/proof.json"),
    },
    Entry {
        id: vultr::ID,
        open: vultr::open,
        proof: include_str!("vultr/proof.json"),
    },
];

/// A provider's zones, through its adapter.
pub struct Zone {
    name: String,
    api: Box<dyn Adapter>,
}

fn entry(provider: &Provider) -> Option<&'static Entry> {
    (provider.kind == Kind::Dns)
        .then(|| ADAPTERS.iter().find(|entry| entry.id == provider.id))
        .flatten()
}

/// Whether the hub has an adapter for `provider`, so it can set its records itself.
pub fn supports(provider: &Provider) -> bool {
    entry(provider).is_some()
}

/// Whether `provider`'s adapter opens on every build: a run against its vendor's own service
/// passed, or the operator released it, as its `proof.json` records (`proof`). The rest open
/// only while the release flag `dns.untried_adapters` is on for the caller (`super::model`).
pub fn tried(provider: &Provider) -> bool {
    entry(provider).is_some_and(|entry| proof::model::released(entry.id, entry.proof))
}

/// Every adapter's id and proof record, for the tests that hold each record to its schema.
#[cfg(test)]
pub(crate) fn proofs() -> impl Iterator<Item = (&'static str, &'static str)> {
    ADAPTERS.iter().map(|entry| (entry.id, entry.proof))
}

/// `provider`'s zones with `credentials` (by the entry's credential ids); `None` when the hub
/// has no adapter for it. `base` sends every call elsewhere (the tests' stand-in).
pub fn open(
    provider: &Provider,
    credentials: &BTreeMap<String, String>,
    base: Option<&str>,
) -> Result<Option<Zone>, ZoneError> {
    let Some(Entry { open, .. }) = entry(provider) else {
        return Ok(None);
    };
    let http = vendor::client().map_err(|error| {
        ZoneError::Failed(format!("No HTTP client for {}: {error}", provider.name))
    })?;
    let api = Vendor::open(http, provider, credentials, base).map_err(ZoneError::Failed)?;
    Ok(Some(Zone {
        name: provider.name.clone(),
        api: open(api),
    }))
}

impl Zone {
    /// The provider's name, for the words around an answer.
    pub fn provider_name(&self) -> &str {
        &self.name
    }

    pub async fn find(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        self.api.find(name).await
    }

    pub async fn records(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        self.api.records(zone, name).await
    }

    pub async fn create(&self, zone: &Found, record: NewRecord<'_>) -> Result<(), ZoneError> {
        self.api.create(zone, record).await
    }

    pub async fn overwrite(
        &self,
        zone: &Found,
        id: &str,
        record: NewRecord<'_>,
    ) -> Result<(), ZoneError> {
        self.api.overwrite(zone, id, record).await
    }

    pub async fn delete(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        self.api.delete(zone, id).await
    }
}

/// What a vendor's answer that did not do what was asked comes to, in its own words (`said`,
/// its codes and messages, scrubbed of every secret): a refusal of the credentials (`refused`:
/// 401 or 403, or the vendor's own refusal codes) with `next`, what to do about them; being
/// throttled past the retries; or a failure.
pub(crate) fn not_done(
    api: &Vendor,
    answer: &Answer,
    said: &str,
    refused: bool,
    next: &str,
) -> ZoneError {
    let name = api.name();
    let status = answer.status;
    let said = if said.is_empty() {
        String::new()
    } else {
        format!(": {}", api.scrub(said))
    };
    if refused || answer.refused() {
        ZoneError::Refused(format!(
            "{name} refused the credentials ({status}{said}). {next}"
        ))
    } else if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
        ZoneError::Failed(format!(
            "{name} is limiting how often it is called ({status}{said}), still after {} tries. Nothing more was changed; try again in a minute.",
            vendor::MAX_ATTEMPTS
        ))
    } else {
        ZoneError::Failed(format!("{name} answered {status}{said}."))
    }
}
