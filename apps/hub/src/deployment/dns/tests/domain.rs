//! A domain understood, against a stand-in resolver and a stand-in registry: who answers its DNS
//! (its nameservers matched to the catalog; a registrar's own DNS; a host the catalog does not
//! know), where it is registered and until when, and what to do next for the person asking (the
//! provider in use, the adapters released or flagged), in words with the pages; and the endpoint
//! the DNS screen reads, on the test Postgres.

use serde_json::Value;

use super::rdap::{Held, Registry, object};
use super::{operator, world};
use crate::commercial::tenancy::address::lookup::service::Resolver;
use crate::commercial::tenancy::address::tests::dns::StandIn;
use crate::deployment::dns::domain::model::{DomainNext, DomainReading, NameserversFrom};
use crate::deployment::dns::domain::service::{Asker, Facts, facts, judge};

const CLOUDFLARE: [&str; 2] = ["anna.ns.cloudflare.com", "bob.ns.cloudflare.com"];
const PORKBUN: [&str; 2] = ["curitiba.ns.porkbun.com", "fortaleza.ns.porkbun.com"];

/// For someone with no DNS provider in use and the untried adapters off, on 2026-12-23.
fn nobody() -> Asker<'static> {
    Asker {
        in_use: None,
        untried: false,
        today: "2026-12-23",
        soon: "2027-01-22",
    }
}

/// A resolver and a registry that know `example.test`: delegated to `nameservers`, registered at
/// IANA `iana` named `registrar`, until `expires`.
async fn known(
    nameservers: &[&str],
    iana: u32,
    registrar: &str,
    expires: &str,
) -> (StandIn, Registry) {
    let dns = StandIn::start().await;
    dns.ns("example.test", nameservers);
    let registry = Registry::start().await;
    registry.hold(
        "example.test",
        Held::Domain(object(
            "example.test",
            iana,
            registrar,
            expires,
            nameservers,
        )),
    );
    (dns, registry)
}

async fn found(dns: &StandIn, registry: &Registry, name: &str) -> Facts {
    facts(&dns.resolver(), &registry.client(), name).await
}

#[tokio::test]
async fn a_domain_on_cloudflare_registered_at_godaddy_says_to_connect_cloudflare_and_why_not_godaddy()
 {
    let (dns, registry) = known(&CLOUDFLARE, 146, "GoDaddy.com, LLC", "2027-03-04T10:00:00Z").await;
    let answer = judge(found(&dns, &registry, "example.test").await, nobody());
    assert_eq!(answer.dns.reading, DomainReading::Read);
    assert_eq!(answer.dns.zone.as_deref(), Some("example.test"));
    assert_eq!(answer.dns.from, Some(NameserversFrom::Resolver));
    let host = answer.dns.host.as_ref().unwrap();
    assert_eq!(host.provider.as_deref(), Some("cloudflare"));
    assert!(
        host.adapter && host.sets_records && !host.in_use,
        "{host:?}"
    );
    let connect = host.connect.as_ref().unwrap();
    assert!(
        connect.url.starts_with("https://dash.cloudflare.com/"),
        "{connect:?}"
    );
    assert!(
        connect.url.contains("example.test"),
        "the domain filled in: {}",
        connect.url
    );
    assert_eq!(answer.next, DomainNext::Connect);

    let registrar = answer.registration.registrar.as_ref().unwrap();
    assert_eq!(
        (registrar.name.as_str(), registrar.iana_id),
        ("GoDaddy.com, LLC", Some(146))
    );
    assert_eq!(registrar.entry.as_deref(), Some("godaddy"));
    assert!(
        registrar.nameservers.is_some(),
        "where its nameservers are changed"
    );
    assert_eq!(
        answer.registration.expires.as_deref(),
        Some("2027-03-04T10:00:00Z")
    );

    let message = &answer.message;
    assert!(message.contains("answered by Cloudflare"), "{message}");
    assert!(
        message.contains("registered at GoDaddy.com, LLC, until 2027-03-04"),
        "{message}"
    );
    assert!(message.contains("Connect Cloudflare"), "{message}");
    let why = answer.why_dns_host.as_deref().unwrap();
    assert!(
        why.starts_with("The hub needs Cloudflare, not GoDaddy.com, LLC"),
        "{why}"
    );
    assert!(answer.moving.is_none());
}

#[tokio::test]
async fn the_provider_in_use_answering_the_domain_is_ready_and_one_that_does_not_is_said_elsewhere()
{
    let (dns, registry) = known(
        &CLOUDFLARE,
        1910,
        "Cloudflare, Inc.",
        "2027-03-04T10:00:00Z",
    )
    .await;
    let facts = found(&dns, &registry, "example.test").await;
    let ready = judge(
        facts.clone(),
        Asker {
            in_use: Some("cloudflare"),
            ..nobody()
        },
    );
    assert_eq!(ready.next, DomainNext::Ready);
    assert!(ready.dns.host.as_ref().unwrap().in_use);
    assert!(
        ready.why_dns_host.is_none(),
        "Cloudflare is the registrar and the DNS host"
    );

    let elsewhere = judge(
        facts,
        Asker {
            in_use: Some("porkbun"),
            ..nobody()
        },
    );
    assert_eq!(elsewhere.next, DomainNext::Elsewhere);
    assert!(
        elsewhere
            .message
            .contains("The DNS provider in use is Porkbun, but Cloudflare answers the domain"),
        "{}",
        elsewhere.message
    );
}

#[tokio::test]
async fn an_adapter_not_yet_proven_is_set_by_hand_until_its_flag_is_on() {
    let (dns, registry) = known(&PORKBUN, 1861, "Porkbun LLC", "2027-03-04T10:00:00Z").await;
    let facts = found(&dns, &registry, "example.test").await;
    let off = judge(facts.clone(), nobody());
    let host = off.dns.host.as_ref().unwrap();
    assert_eq!(host.provider.as_deref(), Some("porkbun"));
    assert!(host.adapter && !host.sets_records, "{host:?}");
    assert_eq!(off.next, DomainNext::ByHand);
    let moving = off.moving.as_ref().unwrap();
    assert_eq!(
        moving.to, "cloudflare",
        "the catalog's recommended host, released"
    );
    assert!(
        off.message
            .contains("set them there by hand, or point the nameservers at Cloudflare"),
        "{}",
        off.message
    );

    let on = judge(
        facts,
        Asker {
            untried: true,
            ..nobody()
        },
    );
    assert_eq!(on.next, DomainNext::Connect);
    assert!(on.moving.is_none());
}

#[tokio::test]
async fn a_registrar_s_own_dns_without_an_api_says_to_move_the_nameservers_with_both_pages() {
    let squarespace = devagotchi_providers::registrars()
        .iter()
        .find(|registrar| registrar.dns.is_none())
        .expect("a registrar whose DNS has no API (Squarespace Domains)");
    let pattern = &squarespace.nameservers[0];
    let server = pattern.replace("*.", "ns1.").replace('*', "7");
    let iana = squarespace.iana_ids[0];
    let (dns, registry) = known(
        &[server.as_str()],
        iana,
        &squarespace.name,
        "2027-03-04T10:00:00Z",
    )
    .await;
    let answer = judge(found(&dns, &registry, "example.test").await, nobody());
    let host = answer.dns.host.as_ref().unwrap();
    assert_eq!(host.registrar.as_deref(), Some(squarespace.id.as_str()));
    assert!(host.provider.is_none() && !host.adapter);
    assert_eq!(answer.next, DomainNext::MoveNameservers);
    let moving = answer.moving.as_ref().unwrap();
    assert_eq!(moving.to, "cloudflare");
    assert!(
        moving.add.is_some(),
        "where the domain is added at Cloudflare"
    );
    assert!(moving.connect.is_some());
    assert!(
        moving.change_at.is_some(),
        "where the nameservers are changed at the registrar"
    );
    assert_eq!(moving.registrar.as_deref(), Some(squarespace.name.as_str()));
    assert!(
        answer.message.contains("change its nameservers at"),
        "{}",
        answer.message
    );
    assert!(
        answer.why_dns_host.is_none(),
        "the registrar is the DNS host"
    );
}

#[tokio::test]
async fn a_dns_host_the_catalog_does_not_know_is_named_by_its_nameservers_domain() {
    let (dns, registry) = known(
        &["ns1.example-dns.test", "ns2.example-dns.test"],
        99999,
        "Example Registrar",
        "2027-03-04T10:00:00Z",
    )
    .await;
    let answer = judge(found(&dns, &registry, "www.example.test").await, nobody());
    assert_eq!(
        answer.dns.zone.as_deref(),
        Some("example.test"),
        "the nearest parent with NS records"
    );
    let host = answer.dns.host.as_ref().unwrap();
    assert_eq!(
        (host.provider.as_deref(), host.name.as_str()),
        (None, "example-dns.test")
    );
    assert_eq!(answer.next, DomainNext::MoveNameservers);
    let registrar = answer.registration.registrar.as_ref().unwrap();
    assert!(registrar.entry.is_none() && registrar.nameservers.is_none());
    assert!(answer.moving.as_ref().unwrap().change_at.is_none());
    assert!(answer.why_dns_host.is_some());
}

#[tokio::test]
async fn a_name_nothing_answers_for_is_to_be_registered() {
    let dns = StandIn::start().await;
    let registry = Registry::start().await;
    let answer = judge(found(&dns, &registry, "nothing.test").await, nobody());
    assert_eq!(answer.dns.reading, DomainReading::NotFound);
    assert_eq!(answer.registration.reading, DomainReading::NotFound);
    assert_eq!(answer.next, DomainNext::Register);
    assert!(
        answer.message.contains("Register nothing.test"),
        "{}",
        answer.message
    );
}

#[tokio::test]
async fn without_a_resolver_the_registry_s_nameservers_stand_in() {
    let registry = Registry::start().await;
    registry.hold(
        "example.test",
        Held::Domain(object(
            "example.test",
            146,
            "GoDaddy.com, LLC",
            "2027-03-04T10:00:00Z",
            &CLOUDFLARE,
        )),
    );
    let answer = judge(
        facts(&Resolver::default(), &registry.client(), "example.test").await,
        nobody(),
    );
    assert_eq!(answer.dns.from, Some(NameserversFrom::Registry));
    assert_eq!(answer.dns.nameservers, CLOUDFLARE);
    assert_eq!(
        answer.dns.host.as_ref().unwrap().provider.as_deref(),
        Some("cloudflare")
    );
    assert!(
        answer.dns.message.contains("resolver could not be asked"),
        "{}",
        answer.dns.message
    );

    let unknown = judge(
        facts(&Resolver::default(), &registry.client(), "nothing.test").await,
        nobody(),
    );
    assert_eq!(unknown.dns.reading, DomainReading::Failed);
    assert_eq!(unknown.next, DomainNext::Unknown);
}

#[tokio::test]
async fn an_expiry_within_thirty_days_or_past_says_to_renew() {
    for (expires, said) in [
        (
            "2027-01-10T00:00:00Z",
            "It expires within thirty days: renew it at GoDaddy.com, LLC.",
        ),
        (
            "2026-12-01T00:00:00Z",
            "It has expired: renew it at GoDaddy.com, LLC.",
        ),
    ] {
        let (dns, registry) = known(&CLOUDFLARE, 146, "GoDaddy.com, LLC", expires).await;
        let answer = judge(found(&dns, &registry, "example.test").await, nobody());
        assert!(
            answer.message.contains(said),
            "{expires}: {}",
            answer.message
        );
    }
    let (dns, registry) = known(&CLOUDFLARE, 146, "GoDaddy.com, LLC", "2027-03-04T00:00:00Z").await;
    let answer = judge(found(&dns, &registry, "example.test").await, nobody());
    assert!(!answer.message.contains("renew"), "{}", answer.message);
}

#[tokio::test]
async fn the_dns_screen_reads_the_service_s_domain_understood() {
    let Some(world) = world().await else { return };
    let dns = StandIn::start().await;
    dns.ns("example.localhost", &CLOUDFLARE);
    let registry = Registry::start().await;
    registry.hold(
        "example.localhost",
        Held::Domain(object(
            "example.localhost",
            146,
            "GoDaddy.com, LLC",
            "2027-03-04T10:00:00Z",
            &CLOUDFLARE,
        )),
    );
    world.hub.hub.domains.resolve_with(dns.resolver());
    world.hub.hub.dns.rdap().send_to(&registry.url);
    let (_, cookie) = operator(&world).await;
    let get = |cookie: Option<String>| {
        let mut request = world
            .hub
            .http
            .get(format!("{}/api/v1/dns/domain", world.hub.url))
            .header("sec-fetch-site", "same-origin");
        if let Some(cookie) = cookie {
            request = request.header(reqwest::header::COOKIE, cookie);
        }
        async move {
            let response = request.send().await.unwrap();
            (
                response.status().as_u16(),
                response.json::<Value>().await.unwrap_or(Value::Null),
            )
        }
    };
    let (status, answer) = get(Some(cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(
        answer["name"], "example.localhost",
        "the service's own domain"
    );
    assert_eq!(answer["dns"]["host"]["provider"], "cloudflare");
    assert_eq!(
        answer["dns"]["host"]["in_use"], true,
        "the world connects Cloudflare"
    );
    assert_eq!(answer["next"], "ready");
    assert_eq!(answer["registration"]["registrar"]["entry"], "godaddy");

    let (status, signed_out) = get(None).await;
    assert_eq!(status, 401, "{signed_out}");
    assert_eq!(signed_out["error"]["code"], "sign_in_required");
}

#[tokio::test]
async fn a_registrar_s_shared_nameservers_name_it_only_when_rdap_does() {
    let squarespace = devagotchi_providers::registrars()
        .iter()
        .find(|registrar| registrar.id == "squarespace")
        .expect("Squarespace Domains in the registrar catalog");
    // Squarespace's own DNS answers on NS1's servers too, which serve other domains as well.
    let shared = ["dns1.p01.nsone.net", "dns2.p01.nsone.net"];
    let (dns, registry) = known(&shared, 146, "GoDaddy.com, LLC", "2027-03-04T10:00:00Z").await;
    let elsewhere = judge(found(&dns, &registry, "example.test").await, nobody());
    let host = elsewhere.dns.host.as_ref().unwrap();
    assert_eq!(
        (host.registrar.as_deref(), host.name.as_str()),
        (None, "nsone.net"),
        "registered at GoDaddy, so not Squarespace's own DNS"
    );
    let (dns, registry) = known(
        &shared,
        squarespace.iana_ids[0],
        &squarespace.name,
        "2027-03-04T10:00:00Z",
    )
    .await;
    let own = judge(found(&dns, &registry, "example.test").await, nobody());
    assert_eq!(
        own.dns.host.as_ref().unwrap().registrar.as_deref(),
        Some("squarespace")
    );

    // Google's servers answer Cloud DNS's zones and domains moved from Google Domains alike.
    let google = [
        "ns-cloud-a1.googledomains.com",
        "ns-cloud-a2.googledomains.com",
    ];
    let (dns, registry) = known(
        &google,
        squarespace.iana_ids[0],
        &squarespace.name,
        "2027-03-04T10:00:00Z",
    )
    .await;
    let either = judge(found(&dns, &registry, "example.test").await, nobody());
    assert_eq!(
        either.dns.host.as_ref().unwrap().provider.as_deref(),
        Some("google-cloud-dns")
    );
    assert!(
        either.message.contains(
            "Squarespace Domains answers its own customers' DNS on these nameservers too"
        ),
        "{}",
        either.message
    );
}
