//! The sending domain's records: planned from the provider's entry, its one SPF record merged
//! never doubled; read in DNS through the hub's resolver (a stand-in), each said right, missing,
//! wrong, or the vendor's to give; and set through the DNS provider in use (a stand-in
//! Cloudflare), only those whose name and value are known, the SPF record changed in place, each
//! change on the home tenant's chain, by `service:manage` alone.

use std::collections::BTreeMap;

use devagotchi_providers::Kind;
use serde_json::{Value, json};

use super::http::{World, holding, world};
use crate::clients::notify::mail::records::model::{plan, spf_new, spf_with};
use crate::commercial::tenancy::address::tests::dns::StandIn as Resolver;
use crate::deployment::dns::tests::stand_in::{StandIn as DnsVendor, cloudflare};
use crate::ops::providers::model::ProviderConnect;

#[test]
fn spf_mechanisms_merge_into_the_one_record_before_its_all() {
    let mechanisms = vec!["include:spf.messagingengine.com".to_string()];
    assert_eq!(
        spf_with("v=spf1 include:_spf.google.com ~all", &mechanisms),
        (
            "v=spf1 include:_spf.google.com include:spf.messagingengine.com ~all".to_string(),
            true
        )
    );
    assert_eq!(
        spf_with("v=spf1 include:spf.messagingengine.com -all", &mechanisms),
        (
            "v=spf1 include:spf.messagingengine.com -all".to_string(),
            false
        )
    );
    assert_eq!(
        spf_with("v=spf1 mx", &mechanisms).0,
        "v=spf1 mx include:spf.messagingengine.com"
    );
    assert_eq!(
        spf_new(&mechanisms),
        "v=spf1 include:spf.messagingengine.com ~all"
    );
    // A provider's records filled with the sending domain; its credentials where a value names one.
    let fastmail = devagotchi_providers::find(Kind::Email, "fastmail").unwrap();
    let planned = plan(&fastmail.domain_records, "example.com", &BTreeMap::new());
    let names: Vec<String> = planned.iter().map(|each| each.key()).collect();
    assert_eq!(
        names,
        [
            "TXT example.com",
            "CNAME fm1._domainkey.example.com",
            "CNAME fm2._domainkey.example.com",
            "CNAME fm3._domainkey.example.com",
            "TXT _dmarc.example.com",
        ]
    );
    assert_eq!(
        planned[1].value.as_deref(),
        Some("fm1.example.com.dkim.fmhosted.com")
    );
}

/// The world with Fastmail as the email provider in use sending as `hub@example.com`, Cloudflare
/// as the DNS provider holding `example.com`, and the resolver answering for it.
async fn connected() -> Option<(World, DnsVendor, Resolver)> {
    let world = world().await?;
    let providers = world.hub.hub.providers.as_ref().unwrap();
    let dns = DnsVendor::start(&cloudflare::KIT, "example.com").await;
    world.hub.hub.dns.send_to(&dns.url);
    providers.send_checks_to(&dns.url);
    providers
        .connect(
            "github:42",
            &ProviderConnect {
                kind: Kind::Dns,
                provider: "cloudflare".into(),
                label: None,
                credentials: cloudflare::KIT.credentials(),
            },
        )
        .await
        .unwrap();
    let (fastmail, _) = providers
        .connect(
            "github:42",
            &ProviderConnect {
                kind: Kind::Email,
                provider: "fastmail".into(),
                label: None,
                credentials: BTreeMap::from([
                    ("username".to_string(), "hub@example.com".to_string()),
                    (
                        "app_password".to_string(),
                        "fastmail-app-password".to_string(),
                    ),
                ]),
            },
        )
        .await
        .unwrap();
    providers.put_in_use(&fastmail.id).await.unwrap();
    world.mail().apply(Some(providers)).await.unwrap();
    let resolver = Resolver::start().await;
    world.hub.hub.domains.resolve_with(resolver.resolver());
    Some((world, dns, resolver))
}

fn record<'a>(answer: &'a Value, key: &str) -> &'a Value {
    answer["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["key"] == key)
        .unwrap_or_else(|| panic!("{key} in {answer}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_records_are_read_in_dns_and_set_through_the_dns_provider_by_service_manage() {
    let (world, dns, resolver) = or_skip!(connected());
    let owner = crate::commercial::tenancy::web::tests::operator::operator_cookie(&world.hub).await;
    // The domain as its owner left it: an SPF record for another sender, a DKIM key in place.
    resolver.txt(
        "example.com",
        &[
            "v=spf1 include:_spf.google.com ~all",
            "google-site-verification=abc",
        ],
    );
    resolver.cname(
        "fm2._domainkey.example.com",
        "fm2.example.com.dkim.fmhosted.com",
    );
    dns.add(
        "TXT",
        "example.com",
        "v=spf1 include:_spf.google.com ~all",
        false,
    );

    let (status, answer) = world.get("/api/v1/notify/mail/records", &owner).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["domain"], "example.com");
    assert_eq!(answer["provider"], "Fastmail");
    assert_eq!(answer["dns_provider"], "Cloudflare");
    assert_eq!(answer["can_set"], true, "{answer}");
    let spf = record(&answer, "TXT example.com");
    assert_eq!(spf["state"], "wrong", "{answer}");
    assert_eq!(
        spf["want"],
        "v=spf1 include:_spf.google.com include:spf.messagingengine.com ~all"
    );
    assert_eq!(
        record(&answer, "CNAME fm1._domainkey.example.com")["state"],
        "missing"
    );
    assert_eq!(
        record(&answer, "CNAME fm2._domainkey.example.com")["state"],
        "right"
    );
    assert_eq!(
        record(&answer, "CNAME fm2._domainkey.example.com")["settable"],
        false
    );
    assert_eq!(
        record(&answer, "TXT _dmarc.example.com")["state"],
        "missing"
    );

    // Support sees and may not set; nothing changes at the provider.
    let support = holding(&world.hub, "support@example.com", "support").await;
    let (status, _) = world.get("/api/v1/notify/mail/records", &support).await;
    assert_eq!(status, 200);
    let keys = json!({ "keys": ["TXT example.com", "CNAME fm1._domainkey.example.com",
                                "CNAME fm3._domainkey.example.com", "TXT _dmarc.example.com"] });
    let (status, refused) = world
        .post("/api/v1/notify/mail/records", &support, keys.clone())
        .await;
    assert_eq!(status, 403, "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("service:manage")
    );
    // A record that is already right is not set again.
    let (status, refused) = world
        .post(
            "/api/v1/notify/mail/records",
            &owner,
            json!({ "keys": ["CNAME fm2._domainkey.example.com"] }),
        )
        .await;
    assert_eq!(status, 400, "{refused}");
    assert_eq!(refused["error"]["code"], "not_settable");
    assert!(dns.writes().is_empty(), "{:?}", dns.writes());

    // The operator sets them: the SPF record changed in place, the rest made; nothing else.
    let (status, set) = world
        .post("/api/v1/notify/mail/records", &owner, keys)
        .await;
    assert_eq!(status, 200, "{set}");
    assert_eq!(set["changed"].as_array().unwrap().len(), 4, "{set}");
    assert_eq!(
        dns.at("example.com"),
        ["TXT v=spf1 include:_spf.google.com include:spf.messagingengine.com ~all"]
    );
    assert_eq!(
        dns.at("fm1._domainkey.example.com"),
        ["CNAME fm1.example.com.dkim.fmhosted.com"]
    );
    assert_eq!(dns.at("_dmarc.example.com"), ["TXT v=DMARC1; p=none"]);
    assert!(
        dns.at("fm2._domainkey.example.com").is_empty(),
        "left as it was"
    );
    let home = world.hub.accounts.home_tenant().await.unwrap();
    let events: Vec<String> = world
        .hub
        .accounts
        .events(&home, 50)
        .await
        .unwrap()
        .into_iter()
        .map(|event| event.event)
        .collect();
    assert_eq!(
        events
            .iter()
            .filter(|e| e.starts_with("mail.record."))
            .count(),
        4,
        "{events:?}"
    );
}
