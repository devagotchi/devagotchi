//! The wildcard every space's address needs (tenant addresses C12, M1's "the wildcard on the DNS
//! records page"): on a hosted hub that lists a suffix, `*.<suffix>` is one of the service's
//! hosts, role `spaces`, which the DNS screen reads and a fix sets through the provider the
//! operator connected, and `devagotchi hub dns status` shows; every adapter sets and reads it.

use super::conformance::{Kept, lab};
use super::stand_in::{VENDORS, cloudflare};
use super::{IPV4, World, fix, get, host, operator};
use crate::deployment::dns::act::{self, Fix, Steps};
use crate::deployment::dns::model::{Address, DnsState};

/// The spaces' suffix in these tests, under the zone the service's names are in.
const SUFFIX: &str = "hub.example.localhost";
const WILDCARD: &str = "*.hub.example.localhost";

/// A hosted hub whose spaces' addresses are made under [`SUFFIX`], the server at [`IPV4`] and
/// Cloudflare connected.
async fn spaces() -> Option<World> {
    let world = super::made(
        &cloudflare::KIT,
        Some(Address {
            ipv4: Some(IPV4),
            ipv6: None,
        }),
        Some(SUFFIX),
    )
    .await?;
    world.connect().await;
    Some(world)
}

#[tokio::test]
async fn every_adapter_sets_and_reads_the_wildcard_under_a_suffix() {
    for kit in VENDORS {
        let lab = lab(kit).await;
        let id = kit.id;
        lab.vendor
            .add("A", "blog.example.localhost", "192.0.2.80", false);
        let steps = Steps::kept();
        let found = act::find(&lab.zone, "example.localhost", &steps)
            .await
            .unwrap_or_else(|error| panic!("{id}: {error:?}"))
            .unwrap_or_else(|| panic!("{id}: no zone"));
        let hosts = vec![WILDCARD.to_string()];
        let judged = act::judge(&lab.zone, &found, &hosts, IPV4, None, &steps)
            .await
            .unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(judged[0].state, DnsState::Missing, "{id}: {:?}", judged[0]);
        let planned: Vec<(String, crate::deployment::dns::plan::Judged)> =
            hosts.iter().cloned().zip(judged).collect();
        let ledger = Kept::default();
        let (changed, left) = act::apply(
            &lab.zone,
            &found,
            Fix {
                planned: &planned,
                hosts: &[],
                replace: &[],
                account: lab.zone.provider_name(),
                ledger: &ledger,
            },
            &steps,
        )
        .await
        .unwrap_or_else(|stopped| panic!("{id}: {stopped:?}"));
        assert_eq!(changed.len(), 1, "{id}: {changed:?}");
        assert!(left.is_empty(), "{id}: {left:?}");
        assert_eq!(lab.vendor.at(WILDCARD), ["A 203.0.113.7"], "{id}");
        assert_eq!(
            lab.vendor.at("blog.example.localhost"),
            ["A 192.0.2.80"],
            "{id}: no other record is touched"
        );
        // Read back through the adapter, the wildcard is right.
        let again = act::judge(&lab.zone, &found, &hosts, IPV4, None, &steps)
            .await
            .unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(again[0].state, DnsState::Right, "{id}: {:?}", again[0]);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_dns_screen_and_the_command_line_keep_the_spaces_wildcard() {
    let world = or_skip!(spaces());
    let (_, cookie) = operator(&world).await;

    // The screen lists it after the service's own names, missing.
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    let roles: Vec<&str> = answer["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|host| host["role"].as_str().unwrap())
        .collect();
    assert_eq!(
        roles,
        ["site", "www", "app", "auth", "mcp", "api", "ops", "spaces"]
    );
    let wildcard = host(&answer, WILDCARD);
    assert_eq!(wildcard["state"], "missing", "{wildcard}");
    assert_eq!(wildcard["plan"][0]["action"], "create", "{wildcard}");

    // A fix of that host alone sets it at the provider the operator connected, on the chain.
    let (status, fixed) = fix(
        &world,
        &cookie,
        serde_json::json!({ "hosts": [WILDCARD], "replace": [] }),
    )
    .await;
    assert_eq!(status, 200, "{fixed}");
    assert_eq!(world.vendor.at(WILDCARD), ["A 203.0.113.7"]);
    assert_eq!(
        world.vendor.at("app.example.localhost"),
        Vec::<String>::new(),
        "a fix of one host sets that host alone"
    );
    let events = super::chain(&world).await;
    assert!(
        events
            .iter()
            .any(|(_, event, detail)| event == "dns.create" && detail.contains(WILDCARD)),
        "{events:?}"
    );

    // The command line on the server says it is right.
    let mut out = Vec::new();
    crate::deployment::dns::cli::status(
        &mut out,
        &world.hub.hub.dns,
        &world.hub.config,
        crate::deployment::dns::service::Reach {
            providers: world.providers(),
            untried: true,
        },
    )
    .await
    .unwrap();
    let said = String::from_utf8(out).unwrap();
    assert!(
        said.contains(&format!("right     {WILDCARD} A 203.0.113.7")),
        "{said}"
    );
}
