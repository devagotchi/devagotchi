//! The DNS conformance suite (`.ai/ops/patterns/integration.md`): every adapter behind `dns::zone`,
//! against its vendor's stand-in (`stand_in`), proves the same claims, and an adapter that fails
//! one says which vendor it is. It finds the zone and reads a name's records and no other's;
//! a fix creates what is missing, updates in place what points elsewhere, and replaces a CNAME
//! (or Cloudflare's proxied record, or a stray second address) only at the host named, touching
//! no other record; a second fix changes nothing; a refused credential is said in the vendor's
//! own words with the next step and no secret; a write the vendor refuses part-way says what was
//! made and changes nothing after it; a throttled call is tried again; each step is said as it
//! happens; and the proof an operator runs against the real vendor (`zone::proof`) makes, reads,
//! changes and deletes one TXT record and touches nothing else. No Postgres: the act
//! (`dns::act`) runs on the adapter with a ledger kept here. Each claim runs every vendor on its
//! own task ([`each`]) and names every vendor that fails it.

use std::collections::BTreeMap;
use std::sync::Mutex;

use devagotchi_providers::{Kind, find};

use super::stand_in::{Kit, StandIn, VENDORS};
use super::{HOSTS, IPV4};
use crate::dns::act::{self, Fix, Ledger, Steps, Stopped};
use crate::dns::model::{DnsOutcome, DnsStepKind};
use crate::dns::plan::Judged;
use crate::dns::zone::model::{Found, ZoneError};
use crate::dns::zone::proof::{self, model::Outcome};
use crate::dns::zone::{self, Pending, Zone};
use crate::providers::check::{self, Verdict};

const DOMAIN: &str = "example.localhost";

/// A ledger that keeps each change it is given, `event detail`.
#[derive(Default)]
pub(super) struct Kept(pub(super) Mutex<Vec<String>>);

impl Ledger for Kept {
    fn record<'a>(&'a self, event: &'a str, detail: &'a str) -> Pending<'a, ()> {
        Box::pin(async move {
            self.0.lock().unwrap().push(format!("{event} {detail}"));
            Ok(())
        })
    }
}

/// `claim` for every vendor, each on its own task, so that one vendor's failure does not hide
/// another's: every vendor that fails is named with its words, and the claim fails once, after
/// all of them ran.
pub(super) async fn each<F, Fut>(claim: F)
where
    F: Fn(&'static Kit) -> Fut,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    let mut failed = Vec::new();
    for kit in VENDORS {
        if let Err(error) = tokio::spawn(claim(kit)).await {
            let words = match error.try_into_panic() {
                Ok(panic) => panic
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| panic.downcast_ref::<&str>().map(|text| text.to_string()))
                    .unwrap_or_else(|| "it panicked".into()),
                Err(error) => error.to_string(),
            };
            failed.push(format!("{}: {words}", kit.id));
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {} vendors failed:\n{}",
        failed.len(),
        VENDORS.len(),
        failed.join("\n")
    );
}

/// One vendor's stand-in holding [`DOMAIN`], and the adapter opened on it.
pub(super) struct Lab {
    pub(super) kit: &'static Kit,
    pub(super) vendor: StandIn,
    pub(super) zone: Zone,
}

pub(super) async fn lab(kit: &'static Kit) -> Lab {
    lab_with(kit, kit.credentials()).await
}

pub(super) async fn lab_with(kit: &'static Kit, credentials: BTreeMap<String, String>) -> Lab {
    let vendor = StandIn::start(kit, DOMAIN).await;
    let provider = find(Kind::Dns, kit.id).unwrap();
    let zone = zone::open(provider, &credentials, Some(&vendor.url))
        .unwrap_or_else(|error| panic!("{}: {error:?}", kit.id))
        .unwrap_or_else(|| panic!("{} has no adapter", kit.id));
    Lab { kit, vendor, zone }
}

/// The zone as an operator left it by hand: the domain right, with records the hub never
/// touches beside it; the app a CNAME to a preview (proxied where the vendor proxies); sign-in
/// at another server; MCP proxied, or (where nothing is proxied) with a stray second address;
/// the API right; www and the panel missing; a blog the hub has no business with.
pub(super) fn by_hand(lab: &Lab) {
    let v = &lab.vendor;
    let proxies = lab.kit.proxies;
    v.add("A", DOMAIN, "203.0.113.7", false);
    v.add("TXT", DOMAIN, "v=spf1 -all", false);
    v.add("MX", DOMAIN, "mail.example.net", false);
    v.add(
        "CNAME",
        "app.example.localhost",
        "preview.example.net",
        proxies,
    );
    v.add("A", "auth.example.localhost", "198.51.100.4", false);
    v.add("A", "mcp.example.localhost", "203.0.113.7", proxies);
    if !proxies {
        v.add("A", "mcp.example.localhost", "192.0.2.99", false);
    }
    v.add("A", "api.example.localhost", "203.0.113.7", false);
    v.add("A", "blog.example.localhost", "192.0.2.80", false);
}

/// The zone found and every host read and judged, as a fix starts.
pub(super) async fn read(lab: &Lab, steps: &Steps) -> (Found, Vec<(String, Judged)>) {
    let id = lab.kit.id;
    let found = act::find(&lab.zone, DOMAIN, steps)
        .await
        .unwrap_or_else(|error| panic!("{id}: {error:?}"))
        .unwrap_or_else(|| panic!("{id}: no zone"));
    let hosts: Vec<String> = HOSTS.iter().map(|host| host.to_string()).collect();
    let judged = act::judge(&lab.zone, &found, &hosts, IPV4, None, steps)
        .await
        .unwrap_or_else(|error| panic!("{id}: {error:?}"));
    (found, hosts.into_iter().zip(judged).collect())
}

/// A fix of `hosts` (none: all), replacing at `replace`, recorded in `ledger`.
pub(super) async fn fix(
    lab: &Lab,
    hosts: &[&str],
    replace: &[&str],
    ledger: &Kept,
    steps: &Steps,
) -> Result<(Vec<String>, Vec<String>), Stopped> {
    let (found, planned) = read(lab, steps).await;
    let hosts: Vec<String> = hosts.iter().map(|host| host.to_string()).collect();
    let replace: Vec<String> = replace.iter().map(|host| host.to_string()).collect();
    let fix = Fix {
        planned: &planned,
        hosts: &hosts,
        replace: &replace,
        account: lab.zone.provider_name(),
        ledger,
    };
    let (changed, left) = act::apply(&lab.zone, &found, fix, steps).await?;
    Ok((
        changed
            .iter()
            .map(|done| format!("{}: {}", done.host, done.change.describe()))
            .collect(),
        left.iter().map(|left| left.host.clone()).collect(),
    ))
}

#[test]
fn every_dns_provider_in_the_catalog_has_an_adapter_and_a_stand_in() {
    let catalog: Vec<&str> = devagotchi_providers::of_kind(Kind::Dns)
        .map(|provider| provider.id.as_str())
        .collect();
    let mut stood_in: Vec<&str> = VENDORS.iter().map(|kit| kit.id).collect();
    let mut listed = catalog.clone();
    listed.sort();
    stood_in.sort();
    assert_eq!(
        stood_in, listed,
        "a stand-in for each DNS entry, and no other"
    );
    for provider in devagotchi_providers::of_kind(Kind::Dns) {
        assert!(zone::supports(provider), "{} has an adapter", provider.id);
    }
}

#[tokio::test]
async fn each_entry_s_check_takes_its_credentials_and_refuses_another() {
    each(|kit| async move {
        let http = crate::providers::vendor::client().unwrap();
        let lab = lab(kit).await;
        let provider = find(Kind::Dns, kit.id).unwrap();
        let verdict = check::run(&http, provider, &kit.credentials(), Some(&lab.vendor.url)).await;
        assert!(
            matches!(verdict, Verdict::Accepted(_)),
            "{}: {verdict:?}",
            kit.id
        );
        lab.vendor.take_only("another-key");
        let verdict = check::run(&http, provider, &kit.credentials(), Some(&lab.vendor.url)).await;
        assert!(
            matches!(verdict, Verdict::Refused(_) | Verdict::Failed(_)),
            "{}: another key is not accepted: {verdict:?}",
            kit.id
        );
    })
    .await;
}

#[tokio::test]
async fn each_adapter_finds_the_zone_and_reads_a_name_s_records_and_no_other_s() {
    each(|kit| async move {
        let lab = lab(kit).await;
        by_hand(&lab);
        let id = kit.id;
        let found = lab.zone.find("www.example.localhost").await;
        let found = found
            .unwrap_or_else(|error| panic!("{id}: {error:?}"))
            .unwrap();
        assert_eq!(
            found.name, DOMAIN,
            "{id}: the zone is the host's nearest parent"
        );
        let mut kinds: Vec<String> = lab
            .zone
            .records(&found, DOMAIN)
            .await
            .unwrap_or_else(|error| panic!("{id}: {error:?}"))
            .into_iter()
            .map(|record| {
                assert_eq!(record.name, DOMAIN, "{id}");
                record.kind
            })
            .collect();
        kinds.sort();
        assert_eq!(
            kinds,
            ["A", "MX", "TXT"],
            "{id}: every type at the name, nothing else"
        );
        let mcp = lab
            .zone
            .records(&found, "mcp.example.localhost")
            .await
            .unwrap();
        assert_eq!(mcp.len(), if kit.proxies { 1 } else { 2 }, "{id}: {mcp:?}");
        assert!(
            lab.vendor.writes().is_empty(),
            "{id}: reading writes nothing"
        );

        lab.vendor.drop_zone();
        let none = lab.zone.find(DOMAIN).await;
        assert_eq!(
            none,
            Ok(None),
            "{id}: a zone the account does not hold is none"
        );
    })
    .await;
}

#[tokio::test]
async fn each_adapter_creates_what_is_missing_updates_in_place_and_leaves_replacements() {
    each(|kit| async move {
        let lab = lab(kit).await;
        by_hand(&lab);
        let id = kit.id;
        let (ledger, steps) = (Kept::default(), Steps::kept());
        let (changed, left) = fix(&lab, &[], &[], &ledger, &steps)
            .await
            .unwrap_or_else(|stopped| panic!("{id}: {stopped:?}"));
        assert_eq!(
            changed,
            [
                "www.example.localhost: create A 203.0.113.7",
                "auth.example.localhost: update A 198.51.100.4 to A 203.0.113.7",
                "ops.example.localhost: create A 203.0.113.7",
            ],
            "{id}"
        );
        assert_eq!(
            left,
            ["app.example.localhost", "mcp.example.localhost"],
            "{id}"
        );
        let v = &lab.vendor;
        for name in [
            "www.example.localhost",
            "auth.example.localhost",
            "ops.example.localhost",
        ] {
            assert_eq!(v.at(name), ["A 203.0.113.7"], "{id}: {name}");
        }
        let proxied = if kit.proxies { ", proxied" } else { "" };
        assert_eq!(
            v.at("app.example.localhost"),
            [format!("CNAME preview.example.net{proxied}")],
            "{id}: the CNAME stays until it is named"
        );
        let mcp = if kit.proxies {
            vec!["A 203.0.113.7, proxied".to_string()]
        } else {
            vec!["A 192.0.2.99".into(), "A 203.0.113.7".into()]
        };
        assert_eq!(v.at("mcp.example.localhost"), mcp, "{id}");
        assert_eq!(
            v.at(DOMAIN),
            ["A 203.0.113.7", "MX mail.example.net", "TXT v=spf1 -all"],
            "{id}: no other record is touched"
        );
        assert_eq!(v.at("blog.example.localhost"), ["A 192.0.2.80"], "{id}");
        for change in v.changes() {
            assert!(
                ["www.", "auth.", "ops."]
                    .iter()
                    .any(|host| change.contains(&format!(" {host}example.localhost "))),
                "{id}: only the planned hosts changed: {change}"
            );
        }
        let provider = lab.zone.provider_name();
        assert_eq!(
            *ledger.0.lock().unwrap(),
            [
                format!("dns.create www.example.localhost: create A 203.0.113.7 at {provider}"),
                format!(
                    "dns.update auth.example.localhost: update A 198.51.100.4 to A 203.0.113.7 at {provider}"
                ),
                format!("dns.create ops.example.localhost: create A 203.0.113.7 at {provider}"),
            ],
            "{id}: each change in the ledger"
        );
        let kinds: Vec<DnsStepKind> = steps.taken().iter().map(|step| step.kind).collect();
        use DnsStepKind::{Audit, Change, Left, Read, Zone};
        assert_eq!(
            kinds,
            [
                Zone, Read, Read, Read, Read, Read, Read, Read, Change, Audit, Left, Change, Audit,
                Left, Change, Audit
            ],
            "{id}: each step said as it happened"
        );
        assert!(
            steps
                .taken()
                .iter()
                .all(|step| step.outcome != DnsOutcome::Failed),
            "{id}"
        );
    })
    .await;
}

#[tokio::test]
async fn each_adapter_replaces_a_cname_or_its_equivalent_only_at_the_host_named() {
    each(|kit| async move {
        let lab = lab(kit).await;
        by_hand(&lab);
        let id = kit.id;
        let named = ["app.example.localhost", "mcp.example.localhost"];
        let (ledger, steps) = (Kept::default(), Steps::kept());
        let (changed, left) = fix(&lab, &named, &named, &ledger, &steps)
            .await
            .unwrap_or_else(|stopped| panic!("{id}: {stopped:?}"));
        assert!(left.is_empty(), "{id}: {left:?}");
        let proxied = if kit.proxies { " (proxied)" } else { "" };
        assert_eq!(
            changed[0],
            format!("app.example.localhost: delete CNAME preview.example.net{proxied}"),
            "{id}"
        );
        assert_eq!(
            changed[1], "app.example.localhost: create A 203.0.113.7",
            "{id}"
        );
        let v = &lab.vendor;
        assert_eq!(v.at("app.example.localhost"), ["A 203.0.113.7"], "{id}");
        assert_eq!(v.at("mcp.example.localhost"), ["A 203.0.113.7"], "{id}");
        assert!(
            v.at("www.example.localhost").is_empty(),
            "{id}: a host not named is not set"
        );
        assert_eq!(v.at("auth.example.localhost"), ["A 198.51.100.4"], "{id}");
    })
    .await;
}

#[tokio::test]
async fn a_second_fix_changes_nothing_at_any_adapter() {
    each(|kit| async move {
        let lab = lab(kit).await;
        by_hand(&lab);
        let id = kit.id;
        let all = ["app.example.localhost", "mcp.example.localhost"];
        let ledger = Kept::default();
        fix(&lab, &[], &all, &ledger, &Steps::kept())
            .await
            .unwrap_or_else(|stopped| panic!("{id}: {stopped:?}"));
        let (writes, recorded) = (lab.vendor.writes().len(), ledger.0.lock().unwrap().len());
        let (changed, left) = fix(&lab, &[], &all, &ledger, &Steps::kept())
            .await
            .unwrap_or_else(|stopped| panic!("{id}: {stopped:?}"));
        assert!(
            changed.is_empty() && left.is_empty(),
            "{id}: {changed:?} {left:?}"
        );
        assert_eq!(
            lab.vendor.writes().len(),
            writes,
            "{id}: nothing more written"
        );
        assert_eq!(
            ledger.0.lock().unwrap().len(),
            recorded,
            "{id}: nothing more recorded"
        );
    })
    .await;
}

#[tokio::test]
async fn a_refused_credential_is_said_in_the_vendor_s_words_with_the_next_step_and_no_secret() {
    each(|kit| async move {
        let lab = lab(kit).await;
        let id = kit.id;
        lab.vendor.take_only("another-key");
        let Err(ZoneError::Refused(message)) = lab.zone.find(DOMAIN).await else {
            panic!("{id}: another key is refused");
        };
        assert!(
            message.contains(kit.refused),
            "{id}: the vendor's words: {message}"
        );
        assert!(message.contains(kit.next), "{id}: the next step: {message}");
        let entry = find(Kind::Dns, id).unwrap();
        for credential in entry
            .credentials
            .iter()
            .filter(|credential| credential.secret)
        {
            let value = &kit.credentials()[&credential.id];
            assert!(
                !message.contains(value.as_str()),
                "{id}: a secret in: {message}"
            );
        }
    })
    .await;
}

#[tokio::test]
async fn a_write_refused_part_way_says_what_was_made_and_changes_nothing_after_it() {
    each(|kit| async move {
        let lab = lab(kit).await;
        by_hand(&lab);
        let id = kit.id;
        lab.vendor.fail_writes_to("auth.example.localhost");
        let (ledger, steps) = (Kept::default(), Steps::kept());
        let Err(Stopped::Change(_, words)) = fix(&lab, &[], &[], &ledger, &steps).await else {
            panic!("{id}: the fix stops at the refused write");
        };
        assert!(
            words.starts_with("Made 1 change (www.example.localhost: create A 203.0.113.7)."),
            "{id}: {words}"
        );
        assert!(
            words.contains(kit.failing),
            "{id}: the vendor's words: {words}"
        );
        assert!(
            words.ends_with("Nothing after it was changed."),
            "{id}: {words}"
        );
        assert!(
            lab.vendor.at("ops.example.localhost").is_empty(),
            "{id}: nothing after"
        );
        assert_eq!(
            lab.vendor.at("auth.example.localhost"),
            ["A 198.51.100.4"],
            "{id}"
        );
        assert_eq!(
            ledger.0.lock().unwrap().len(),
            1,
            "{id}: only what was made is recorded"
        );
        let last = steps.taken().pop().unwrap();
        assert_eq!(
            (last.kind, last.outcome),
            (DnsStepKind::Change, DnsOutcome::Failed),
            "{id}"
        );
    })
    .await;
}

#[tokio::test]
async fn a_throttled_call_is_tried_again_after_the_vendor_s_wait() {
    each(|kit| async move {
        let lab = lab(kit).await;
        let id = kit.id;
        lab.vendor.throttle_next(1);
        let found = lab.zone.find(DOMAIN).await;
        assert!(
            matches!(&found, Ok(Some(zone)) if zone.name == DOMAIN),
            "{id}: {found:?}"
        );
    })
    .await;
}

#[tokio::test]
async fn each_adapter_creates_reads_changes_and_deletes_a_txt_record_as_its_proof_does() {
    each(|kit| async move {
        let lab = lab(kit).await;
        by_hand(&lab);
        let id = kit.id;
        let ran = proof::service::run(proof::service::Asked {
            zone: &lab.zone,
            domain: DOMAIN,
            label: None,
            build: "test",
            on: "2026-12-23",
        })
        .await;
        assert!(ran.passed, "{id}: {:?}", ran.steps);
        let at = format!("{}.{DOMAIN}", proof::model::LABEL);
        assert!(lab.vendor.at(&at).is_empty(), "{id}: nothing left at {at}");
        for change in lab.vendor.changes() {
            assert!(
                change.contains(&format!(" {at} ")),
                "{id}: only the label is touched: {change}"
            );
        }
        assert_eq!(
            lab.vendor.at(DOMAIN),
            ["A 203.0.113.7", "MX mail.example.net", "TXT v=spf1 -all"],
            "{id}: no other record is touched"
        );
    })
    .await;
}

#[tokio::test]
async fn a_proof_refused_at_its_create_stops_there_and_makes_nothing() {
    each(|kit| async move {
        let lab = lab(kit).await;
        let id = kit.id;
        let at = format!("{}.{DOMAIN}", proof::model::LABEL);
        lab.vendor.fail_writes_to(&at);
        let ran = proof::service::run(proof::service::Asked {
            zone: &lab.zone,
            domain: DOMAIN,
            label: None,
            build: "test",
            on: "2026-12-23",
        })
        .await;
        assert!(!ran.passed, "{id}");
        let outcomes: Vec<Outcome> = ran.steps.iter().map(|step| step.outcome).collect();
        use Outcome::{Done, Failed, Skipped};
        assert_eq!(
            outcomes,
            [Done, Failed, Skipped, Skipped, Skipped],
            "{id}: {:?}",
            ran.steps
        );
        assert!(
            ran.steps[1].words.contains(kit.failing),
            "{id}: the vendor's words: {}",
            ran.steps[1].words
        );
        assert!(lab.vendor.at(&at).is_empty(), "{id}");
    })
    .await;
}
