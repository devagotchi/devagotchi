//! Stand-ins for every DNS provider the hub has an adapter for, each answering as its vendor's
//! own documentation says (the URLs beside each vendor's answers, in its file here), over one
//! zone kept in memory ([`Books`]): its records, every call, every change, and the rules every
//! vendor documents (a CNAME holds its name alone; a name the test makes fail refuses writes).
//! A vendor's stand-in is a router over the books ([`Kit::router`]); the conformance suite
//! (`super::conformance`) runs every adapter against its own.

pub(crate) mod azure_dns;
pub(crate) mod bunny;
pub(crate) mod cloudflare;
pub(crate) mod desec;
pub(crate) mod digitalocean;
pub(crate) mod dnsimple;
pub(crate) mod gandi;
pub(crate) mod godaddy;
pub(crate) mod google_cloud_dns;
pub(crate) mod hetzner;
pub(crate) mod ionos;
pub(crate) mod linode;
pub(crate) mod namecheap;
pub(crate) mod namecom;
pub(crate) mod namesilo;
pub(crate) mod ovhcloud;
pub(crate) mod porkbun;
pub(crate) mod route53;
pub(crate) mod vercel;
pub(crate) mod vultr;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;

/// A record the stand-in holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Held {
    pub(crate) id: String,
    pub(crate) kind: String,
    /// The full name, lowercase.
    pub(crate) name: String,
    pub(crate) content: String,
    pub(crate) proxied: bool,
    pub(crate) ttl: u64,
}

/// The zone: its id, its name, and the vendor's word for its state.
#[derive(Debug, Clone)]
pub(crate) struct Zone {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) status: String,
}

/// Why the books refused a write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Conflict {
    /// No record with that id.
    NotFound,
    /// A CNAME and another record at one name.
    Cname,
    /// The test made this name refuse writes.
    Failing,
}

/// What a call is let through as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gate {
    Pass,
    /// The vendor is throttling: answer as it does.
    Throttle,
    /// Another credential: refuse as the vendor does.
    Refuse,
}

#[derive(Default)]
pub(crate) struct Books {
    /// The one credential the vendor takes (a token, a secret, an access key id).
    pub(crate) key: String,
    pub(crate) zone: Option<Zone>,
    pub(crate) records: Vec<Held>,
    next: u32,
    /// Each call, `METHOD /path?query` (and the body of a write).
    pub(crate) calls: Vec<String>,
    /// Each call that changes something, as it came.
    pub(crate) writes: Vec<String>,
    /// Each change made, in plain terms: `create A www.example.localhost 203.0.113.7`.
    pub(crate) changes: Vec<String>,
    failing: Option<String>,
    throttle: u32,
}

pub(crate) type Shared = Arc<Mutex<Books>>;

impl Books {
    /// The call kept; whether to answer it, throttle it, or refuse its credential.
    pub(crate) fn seen(&mut self, call: String, write: bool, key: Option<&str>) -> Gate {
        self.calls.push(call.clone());
        if write {
            self.writes.push(call);
        }
        if self.throttle > 0 {
            self.throttle -= 1;
            return Gate::Throttle;
        }
        if key != Some(self.key.as_str()) {
            return Gate::Refuse;
        }
        Gate::Pass
    }

    /// The zone, when it is `name` (any case, with or without its trailing dot) or has id `id`.
    pub(crate) fn zone_named(&self, name: &str) -> Option<Zone> {
        let name = name.trim_end_matches('.').to_ascii_lowercase();
        self.zone.clone().filter(|zone| zone.name == name)
    }

    pub(crate) fn zone_by_id(&self, id: &str) -> Option<Zone> {
        self.zone.clone().filter(|zone| zone.id == id)
    }

    pub(crate) fn at(&self, name: &str) -> Vec<Held> {
        let name = name.trim_end_matches('.').to_ascii_lowercase();
        self.records
            .iter()
            .filter(|record| record.name == name)
            .cloned()
            .collect()
    }

    pub(crate) fn by_id(&self, id: &str) -> Option<Held> {
        self.records.iter().find(|record| record.id == id).cloned()
    }

    /// Whether `kind` may go at `name` beside what is there (`except` the record it replaces).
    fn allowed(&self, kind: &str, name: &str, except: Option<&str>) -> Result<(), Conflict> {
        if self.failing.as_deref() == Some(name) {
            return Err(Conflict::Failing);
        }
        let others: Vec<&Held> = self
            .records
            .iter()
            .filter(|record| record.name == name && Some(record.id.as_str()) != except)
            .collect();
        let clash = if kind == "CNAME" {
            !others.is_empty()
        } else {
            others.iter().any(|record| record.kind == "CNAME")
        };
        if clash { Err(Conflict::Cname) } else { Ok(()) }
    }

    pub(crate) fn add(
        &mut self,
        kind: &str,
        name: &str,
        content: &str,
        proxied: bool,
        ttl: u64,
    ) -> Result<Held, Conflict> {
        let name = name.trim_end_matches('.').to_ascii_lowercase();
        self.allowed(kind, &name, None)?;
        self.next += 1;
        let held = Held {
            id: format!("{}", 1000 + self.next),
            kind: kind.to_ascii_uppercase(),
            name,
            content: content.to_string(),
            proxied,
            ttl,
        };
        self.changes.push(format!(
            "create {} {} {}",
            held.kind, held.name, held.content
        ));
        self.records.push(held.clone());
        Ok(held)
    }

    /// The record `id` given `content` (and `proxied`, `ttl`): its name and type stay.
    pub(crate) fn update(
        &mut self,
        id: &str,
        content: &str,
        proxied: bool,
        ttl: u64,
    ) -> Result<Held, Conflict> {
        let held = self.by_id(id).ok_or(Conflict::NotFound)?;
        self.allowed(&held.kind, &held.name, Some(id))?;
        let record = self
            .records
            .iter_mut()
            .find(|record| record.id == id)
            .expect("held");
        self.changes.push(format!(
            "update {} {} {} to {}",
            record.kind, record.name, record.content, content
        ));
        record.content = content.to_string();
        record.proxied = proxied;
        record.ttl = ttl;
        Ok(record.clone())
    }

    pub(crate) fn remove(&mut self, id: &str) -> Result<(), Conflict> {
        let held = self.by_id(id).ok_or(Conflict::NotFound)?;
        if self.failing.as_deref() == Some(held.name.as_str()) {
            return Err(Conflict::Failing);
        }
        self.records.retain(|record| record.id != id);
        self.changes.push(format!(
            "delete {} {} {}",
            held.kind, held.name, held.content
        ));
        Ok(())
    }

    /// The set `kind` at `name` made to hold exactly `values`, for a vendor that keeps sets:
    /// all or nothing.
    pub(crate) fn set(
        &mut self,
        name: &str,
        kind: &str,
        values: &[String],
        ttl: u64,
    ) -> Result<(), Conflict> {
        let name = name.trim_end_matches('.').to_ascii_lowercase();
        let now: Vec<Held> = self
            .at(&name)
            .into_iter()
            .filter(|record| record.kind == kind)
            .collect();
        let gone: Vec<&Held> = now
            .iter()
            .filter(|record| !values.contains(&record.content))
            .collect();
        let new: Vec<&String> = values
            .iter()
            .filter(|value| !now.iter().any(|record| &record.content == *value))
            .collect();
        if gone.is_empty() && new.is_empty() {
            return Ok(());
        }
        if self.failing.as_deref() == Some(name.as_str()) {
            return Err(Conflict::Failing);
        }
        if !new.is_empty() && now.is_empty() {
            self.allowed(kind, &name, None)?;
        }
        let gone: Vec<String> = gone.iter().map(|record| record.id.clone()).collect();
        for id in gone {
            self.remove(&id)?;
        }
        for value in new {
            self.records_add_unchecked(kind, &name, value, ttl);
        }
        Ok(())
    }

    /// Every record of the zone replaced by `rows` (full name, type, content, ttl), as a vendor
    /// that writes a domain whole does: all or nothing, a record kept when it is still there.
    pub(crate) fn replace_all(
        &mut self,
        rows: &[(String, String, String, u64)],
    ) -> Result<(), Conflict> {
        let key = |name: &str, kind: &str, content: &str| format!("{name} {kind} {content}");
        let kept: Vec<String> = rows
            .iter()
            .map(|(name, kind, content, _)| key(name, kind, content))
            .collect();
        let gone: Vec<Held> = self
            .records
            .iter()
            .filter(|record| !kept.contains(&key(&record.name, &record.kind, &record.content)))
            .cloned()
            .collect();
        let new: Vec<&(String, String, String, u64)> = rows
            .iter()
            .filter(|(name, kind, content, _)| {
                !self.records.iter().any(|record| {
                    key(&record.name, &record.kind, &record.content) == key(name, kind, content)
                })
            })
            .collect();
        let touched = gone
            .iter()
            .map(|record| record.name.as_str())
            .chain(new.iter().map(|(name, ..)| name.as_str()));
        if let Some(failing) = &self.failing
            && touched.clone().any(|name| name == failing)
        {
            return Err(Conflict::Failing);
        }
        for (name, ..) in rows {
            let at: Vec<&str> = rows
                .iter()
                .filter(|(other, ..)| other == name)
                .map(|(_, kind, ..)| kind.as_str())
                .collect();
            if at.len() > 1 && at.contains(&"CNAME") {
                return Err(Conflict::Cname);
            }
        }
        for record in gone {
            self.remove(&record.id)?;
        }
        for (name, kind, content, ttl) in new {
            self.records_add_unchecked(kind, name, content, *ttl);
        }
        Ok(())
    }

    fn records_add_unchecked(&mut self, kind: &str, name: &str, content: &str, ttl: u64) {
        self.next += 1;
        let held = Held {
            id: format!("{}", 1000 + self.next),
            kind: kind.to_string(),
            name: name.to_string(),
            content: content.to_string(),
            proxied: false,
            ttl,
        };
        self.changes.push(format!(
            "create {} {} {}",
            held.kind, held.name, held.content
        ));
        self.records.push(held);
    }
}

/// One vendor's stand-in, and how the suite connects to it.
pub(crate) struct Kit {
    /// Its entry's id in the DNS catalog.
    pub(crate) id: &'static str,
    /// The credentials as the operator connects them, by the entry's credential ids.
    pub(crate) credentials: &'static [(&'static str, &'static str)],
    /// The one of them the stand-in checks.
    pub(crate) key: &'static str,
    /// The stand-in's routes over the books.
    pub(crate) router: fn(Shared) -> Router,
    /// The zone's id at the vendor, from its name.
    pub(crate) zone_id: fn(&str) -> String,
    /// Whether the vendor has proxied records (Cloudflare's orange cloud).
    pub(crate) proxies: bool,
    /// The vendor's own words when it refuses a credential, which the adapter repeats.
    pub(crate) refused: &'static str,
    /// Words of the next step the adapter gives with that refusal.
    pub(crate) next: &'static str,
    /// The vendor's own words when it refuses a write, which the adapter repeats.
    pub(crate) failing: &'static str,
}

/// A credential value a kit names as `{service-account:<client_email>}`: a service account's key
/// file as Google makes one (JSON with `client_email`, `private_key`, `private_key_id`), its key
/// a fresh RSA key made once per test run, so no private key is committed.
pub(crate) fn service_account(email: &str) -> String {
    static KEY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let key = KEY.get_or_init(|| crate::test_keys::rsa().pkcs8_pem);
    serde_json::json!({
        "type": "service_account",
        "project_id": "dns-tests",
        "private_key_id": "test-key-1",
        "private_key": key,
        "client_email": email,
        "token_uri": "https://oauth2.googleapis.com/token",
    })
    .to_string()
}

impl Kit {
    pub(crate) fn credentials(&self) -> BTreeMap<String, String> {
        self.credentials
            .iter()
            .map(|(id, value)| {
                let value = match value
                    .strip_prefix("{service-account:")
                    .and_then(|rest| rest.strip_suffix('}'))
                {
                    Some(email) => service_account(email),
                    None => value.to_string(),
                };
                (id.to_string(), value)
            })
            .collect()
    }
}

/// Every vendor's stand-in, in the catalog's order of ids.
pub(crate) const VENDORS: &[&Kit] = &[
    &azure_dns::KIT,
    &bunny::KIT,
    &cloudflare::KIT,
    &desec::KIT,
    &digitalocean::KIT,
    &dnsimple::KIT,
    &gandi::KIT,
    &godaddy::KIT,
    &google_cloud_dns::KIT,
    &hetzner::KIT,
    &ionos::KIT,
    &linode::KIT,
    &namecheap::KIT,
    &namecom::KIT,
    &namesilo::KIT,
    &ovhcloud::KIT,
    &porkbun::KIT,
    &route53::KIT,
    &vercel::KIT,
    &vultr::KIT,
];

/// A running stand-in.
pub(crate) struct StandIn {
    pub(crate) url: String,
    pub(crate) kit: &'static Kit,
    books: Shared,
}

impl StandIn {
    /// `kit`'s vendor holding one zone, `zone`, active, empty.
    pub(crate) async fn start(kit: &'static Kit, zone: &str) -> Self {
        let books: Shared = Arc::new(Mutex::new(Books {
            key: kit.key.to_string(),
            zone: Some(Zone {
                id: (kit.zone_id)(zone),
                name: zone.to_string(),
                status: "active".into(),
            }),
            ..Books::default()
        }));
        let app = (kit.router)(books.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self { url, kit, books }
    }

    /// A record put there before the test, as an operator made it by hand.
    pub(crate) fn add(&self, kind: &str, name: &str, content: &str, proxied: bool) -> String {
        let mut books = self.books.lock().unwrap();
        let held = books.add(kind, name, content, proxied, 300).unwrap();
        books.changes.clear();
        held.id
    }

    pub(crate) fn records(&self) -> Vec<Held> {
        self.books.lock().unwrap().records.clone()
    }

    /// The records at `name`, as `type content` (`, proxied`), sorted.
    pub(crate) fn at(&self, name: &str) -> Vec<String> {
        let mut found: Vec<String> = self
            .books
            .lock()
            .unwrap()
            .at(name)
            .into_iter()
            .map(|record| {
                format!(
                    "{} {}{}",
                    record.kind,
                    record.content,
                    if record.proxied { ", proxied" } else { "" }
                )
            })
            .collect();
        found.sort();
        found
    }

    /// Every call that asked for a change, as it came.
    pub(crate) fn writes(&self) -> Vec<String> {
        self.books.lock().unwrap().writes.clone()
    }

    /// Every change made, in plain terms.
    pub(crate) fn changes(&self) -> Vec<String> {
        self.books.lock().unwrap().changes.clone()
    }

    /// Only `key` works from now on.
    pub(crate) fn take_only(&self, key: &str) {
        self.books.lock().unwrap().key = key.to_string();
    }

    /// The zone gone from the account.
    pub(crate) fn drop_zone(&self) {
        self.books.lock().unwrap().zone = None;
    }

    /// The zone's state, in the vendor's word.
    pub(crate) fn zone_is(&self, status: &str) {
        if let Some(zone) = self.books.lock().unwrap().zone.as_mut() {
            zone.status = status.to_string();
        }
    }

    /// Every write to `name` refused from now on.
    pub(crate) fn fail_writes_to(&self, name: &str) {
        self.books.lock().unwrap().failing = Some(name.to_string());
    }

    /// The next `calls` calls throttled, as the vendor throttles.
    pub(crate) fn throttle_next(&self, calls: u32) {
        self.books.lock().unwrap().throttle = calls;
    }
}
