//! Zones: a domain's records at its DNS provider, through the provider's API (platform-foundations
//! D2: what cannot be a field of the catalog is an adapter, plain tested code). Find the zone
//! that holds a name, read a name's records, create one, overwrite one, delete one.
//!
//! One adapter per provider, chosen by the provider's catalog entry and given its credentials
//! alone: nothing here knows whose domain it is. The service's own names (`super::service`, the
//! operator's provider in Cloud Admin) use it today; a customer's own domain on their own
//! provider (POA&M 97: the connections gateway, tenant-scoped, the customer's credentials) is to
//! open the same adapters with theirs.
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
//! [`open`], [`supports`] and the [`Zone`] they open, to `super::service`.
//!
//! # Settings
//!
//! None: the provider and its credentials are the caller's.
//!
//! # Depends on
//!
//! `devagotchi-providers` (the entry: its API's base and how it carries the credentials).

pub mod cloudflare;
pub mod model;

use std::collections::BTreeMap;

use devagotchi_providers::Provider;

use model::{Found, NewRecord, Record, ZoneError};

/// A provider's zones, through its adapter.
pub enum Zone {
    Cloudflare(cloudflare::Cloudflare),
}

/// Whether the hub has an adapter for `provider`, so it can set its records itself.
pub fn supports(provider: &Provider) -> bool {
    matches!(provider.id.as_str(), cloudflare::ID)
}

/// `provider`'s zones with `credentials` (by the entry's credential ids); `None` when the hub
/// has no adapter for it. `base` sends every call elsewhere (the tests' stand-in).
pub fn open(
    provider: &Provider,
    credentials: &BTreeMap<String, String>,
    base: Option<&str>,
) -> Result<Option<Zone>, ZoneError> {
    match provider.id.as_str() {
        cloudflare::ID => Ok(Some(Zone::Cloudflare(cloudflare::Cloudflare::open(
            provider,
            credentials,
            base,
        )?))),
        _ => Ok(None),
    }
}

impl Zone {
    /// The provider's name, for the words around an answer.
    pub fn provider_name(&self) -> &'static str {
        match self {
            Zone::Cloudflare(_) => cloudflare::NAME,
        }
    }

    /// The zone that holds `name`: `name` itself or its nearest parent the provider has.
    pub async fn find(&self, name: &str) -> Result<Option<Found>, ZoneError> {
        match self {
            Zone::Cloudflare(api) => api.find(name).await,
        }
    }

    /// Every record at exactly `name` in `zone`, of any type.
    pub async fn records(&self, zone: &Found, name: &str) -> Result<Vec<Record>, ZoneError> {
        match self {
            Zone::Cloudflare(api) => api.records(zone, name).await,
        }
    }

    pub async fn create(&self, zone: &Found, record: &NewRecord<'_>) -> Result<Record, ZoneError> {
        match self {
            Zone::Cloudflare(api) => api.create(zone, record).await,
        }
    }

    /// The record `id` made `record`: its type, name and content, DNS only.
    pub async fn overwrite(
        &self,
        zone: &Found,
        id: &str,
        record: &NewRecord<'_>,
    ) -> Result<Record, ZoneError> {
        match self {
            Zone::Cloudflare(api) => api.overwrite(zone, id, record).await,
        }
    }

    pub async fn delete(&self, zone: &Found, id: &str) -> Result<(), ZoneError> {
        match self {
            Zone::Cloudflare(api) => api.delete(zone, id).await,
        }
    }
}
