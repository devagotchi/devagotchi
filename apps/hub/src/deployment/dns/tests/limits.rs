//! Each vendor's own catch, as its documentation states it and its entry's `requirements` and
//! `gaps` write it down, said in plain words when an account runs into it: Porkbun's API access
//! off for the domain, GoDaddy's account not allowed to use domain management, Namecheap's
//! calling address not on the whitelist and its whole-domain rewrite refused for a record it
//! cannot carry over; and a zone whose nameservers point elsewhere, said as pending.

use std::collections::BTreeMap;

use super::conformance::{Kept, by_hand, fix, lab, lab_with};
use super::stand_in::{cloudflare, godaddy, hetzner, namecheap, porkbun};
use crate::deployment::dns::act::{Steps, Stopped};
use crate::deployment::dns::zone::model::ZoneError;

const DOMAIN: &str = "example.localhost";

#[tokio::test]
async fn porkbun_says_a_domain_is_not_opted_in_to_api_access_and_where_to_turn_it_on() {
    let lab = lab(&porkbun::KIT).await;
    lab.vendor.zone_is("api-access-off");
    let Err(ZoneError::Refused(message)) = lab.zone.find(DOMAIN).await else {
        panic!("refused");
    };
    assert!(message.contains("not opted in to API access"), "{message}");
    assert!(message.contains("Domain Management"), "{message}");
}

#[tokio::test]
async fn godaddy_says_an_account_may_not_use_domain_management_and_what_it_needs() {
    let lab = lab(&godaddy::KIT).await;
    lab.vendor.zone_is("not-eligible");
    let Err(ZoneError::Refused(message)) = lab.zone.find(DOMAIN).await else {
        panic!("refused");
    };
    assert!(message.contains("ACCOUNT_NOT_ELIGIBLE"), "{message}");
    assert!(message.contains("at least one domain"), "{message}");
}

#[tokio::test]
async fn namecheap_says_the_calling_address_is_not_whitelisted() {
    let mut credentials: BTreeMap<String, String> = namecheap::KIT.credentials();
    credentials.insert("client_ip".into(), "198.51.100.200".into());
    let lab = lab_with(&namecheap::KIT, credentials).await;
    let Err(ZoneError::Refused(message)) = lab.zone.find(DOMAIN).await else {
        panic!("refused");
    };
    assert!(
        message.contains("1011150 Invalid request IP: 198.51.100.200"),
        "{message}"
    );
    assert!(
        message.contains("whitelist the hub's public IPv4 address"),
        "{message}"
    );
}

#[tokio::test]
async fn namecheap_never_rewrites_a_domain_holding_a_record_it_cannot_carry_over() {
    let lab = lab(&namecheap::KIT).await;
    by_hand(&lab);
    lab.vendor
        .add("CAA", DOMAIN, "0 issue letsencrypt.org", false);
    let ledger = Kept::default();
    let Err(Stopped::Change(_, words)) = fix(&lab, &[], &[], &ledger, &Steps::kept()).await else {
        panic!("refused");
    };
    assert!(words.contains("CAA record"), "{words}");
    assert!(words.contains("Namecheap's dashboard"), "{words}");
    assert!(lab.vendor.writes().is_empty(), "nothing was written");
}

#[tokio::test]
async fn a_zone_whose_nameservers_point_elsewhere_is_said_to_be_pending() {
    let at = lab(&cloudflare::KIT).await;
    at.vendor.zone_is("pending");
    let found = at.zone.find(DOMAIN).await.unwrap().unwrap();
    assert_eq!(found.answering(), Some(false));

    let at = lab(&namecheap::KIT).await;
    at.vendor.zone_is("not-on-namecheap-dns");
    let found = at.zone.find(DOMAIN).await.unwrap().unwrap();
    assert_eq!(found.status, "pending");

    let at = lab(&hetzner::KIT).await;
    at.vendor.zone_is("invalid");
    let found = at.zone.find(DOMAIN).await.unwrap().unwrap();
    assert_eq!(found.status, "delegation invalid");
    assert_eq!(found.answering(), Some(false));
}
