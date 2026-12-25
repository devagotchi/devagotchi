//! The registrars, as data: where a domain is registered, and so where its nameservers are
//! changed. One JSON file per registrar under `registrars/<id>.json`, one schema generated from
//! [`Registrar`] (`platform/contracts/schemas/registrar.v1.schema.json`). A registrar is not a provider the hub
//! connects to: the hub reads who it is from RDAP (by its IANA Registrar ID) and tells the
//! operator what to change there, with its page's link. Where its DNS has an API the hub has an
//! adapter for, `dns` names that DNS entry; where it has none, `nameservers` lets a domain on its
//! DNS be named as its, and the operator is told to point the nameservers at a DNS host that has
//! one. No network and no filesystem access.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Link, Verification};

#[cfg(test)]
mod tests;

/// The schema's identifier, carried by every registrar file.
pub const REGISTRAR_SCHEMA: &str = "devagotchi.registrar/v1";

/// The link every registrar names: where a domain's nameservers are changed.
pub const NAMESERVERS_LINK: &str = "nameservers";

/// One registrar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Registrar {
    pub schema: String,
    /// `[a-z0-9-]`, the file's name.
    pub id: String,
    pub name: String,
    /// `[a-z0-9-]`: the company, as its DNS entry names it when it has one.
    pub vendor: String,
    pub website: String,
    /// Its IANA Registrar IDs (https://www.iana.org/assignments/registrar-ids/), as an RDAP
    /// answer's registrar entity gives them (`publicIds`, type `IANA Registrar ID`).
    pub iana_ids: Vec<u32>,
    /// Its DNS catalog entry's id, when the DNS it answers for its customers has an API the hub
    /// has an adapter for; none when it has none.
    #[serde(default)]
    pub dns: Option<String>,
    /// For a registrar whose DNS has no entry: the nameserver host patterns its customers' DNS is
    /// answered on (`*.example-dns.com`), so a domain on them is named as its.
    #[serde(default)]
    pub nameservers: Vec<String>,
    /// Its pages, by link id: `nameservers` (where a domain's nameservers are changed) always.
    pub links: BTreeMap<String, Link>,
    pub verification: Verification,
}

/// The JSON Schema every registrar file follows.
pub fn registrar_schema() -> serde_json::Value {
    serde_json::to_value(schemars::schema_for!(Registrar)).expect("registrar schema")
}

/// The registrars' files, compiled in. A test holds this list equal to the `registrars` folder.
pub(crate) const REGISTRAR_FILES: &[(&str, &str)] = &[
    (
        "amazon-registrar.json",
        include_str!("../../registrars/amazon-registrar.json"),
    ),
    (
        "cloudflare.json",
        include_str!("../../registrars/cloudflare.json"),
    ),
    (
        "dnsimple.json",
        include_str!("../../registrars/dnsimple.json"),
    ),
    (
        "dynadot.json",
        include_str!("../../registrars/dynadot.json"),
    ),
    ("gandi.json", include_str!("../../registrars/gandi.json")),
    (
        "godaddy.json",
        include_str!("../../registrars/godaddy.json"),
    ),
    (
        "hetzner.json",
        include_str!("../../registrars/hetzner.json"),
    ),
    ("ionos.json", include_str!("../../registrars/ionos.json")),
    (
        "namecheap.json",
        include_str!("../../registrars/namecheap.json"),
    ),
    (
        "namecom.json",
        include_str!("../../registrars/namecom.json"),
    ),
    (
        "namesilo.json",
        include_str!("../../registrars/namesilo.json"),
    ),
    (
        "ovhcloud.json",
        include_str!("../../registrars/ovhcloud.json"),
    ),
    (
        "porkbun.json",
        include_str!("../../registrars/porkbun.json"),
    ),
    (
        "squarespace.json",
        include_str!("../../registrars/squarespace.json"),
    ),
];

/// Every registrar, by name.
pub fn registrars() -> &'static [Registrar] {
    static ALL: OnceLock<Vec<Registrar>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Vec<Registrar> = REGISTRAR_FILES
            .iter()
            .map(|(path, text)| {
                serde_json::from_str(text)
                    .unwrap_or_else(|error| panic!("registrars/{path}: {error}"))
            })
            .collect();
        all.sort_by_key(|registrar| registrar.name.to_lowercase());
        all
    })
}

/// The registrar with IANA Registrar ID `id`.
pub fn registrar_by_iana(id: u32) -> Option<&'static Registrar> {
    registrars()
        .iter()
        .find(|registrar| registrar.iana_ids.contains(&id))
}

/// The registrar whose own DNS (one with no entry of its own) answers on these nameservers.
pub fn registrar_for_nameservers(nameservers: &[String]) -> Option<&'static Registrar> {
    registrars().iter().find(|registrar| {
        nameservers.iter().any(|server| {
            let server = server.trim_end_matches('.').to_ascii_lowercase();
            registrar
                .nameservers
                .iter()
                .any(|pattern| crate::matches(pattern, &server))
        })
    })
}

impl Registrar {
    /// The registered domains it names: its website and its documentation. A link of its own is
    /// on one of them.
    pub fn hosts(&self) -> Vec<String> {
        let mut out: Vec<String> = std::iter::once(self.website.as_str())
            .chain(self.verification.docs.iter().map(String::as_str))
            .filter_map(crate::registered)
            .collect();
        out.sort();
        out.dedup();
        out
    }
}
