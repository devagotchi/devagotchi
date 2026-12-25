//! The DNS adapters not yet run against their vendor, behind the release flag
//! `dns.untried_adapters` (ADR 0027 point 1), both ways: off, such a provider reads as one the
//! hub has no adapter for (its records listed to set by hand, a fix refused `dns_not_supported`)
//! while Cloudflare's, run against Cloudflare, reads as before; on, it is read through its own
//! adapter. Over HTTP on the test Postgres, against each vendor's stand-in.

use serde_json::json;

use super::{IPV4, bare_with, fix, get, operator, world};
use crate::deployment::dns::model::{Address, UNTRIED_ADAPTERS};
use crate::ops::flags::model::{Rule, Value};

fn off() -> [Rule; 1] {
    [Rule {
        when: Vec::new(),
        value: Value::Bool(false),
    }]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_untried_adapter_opens_only_while_its_flag_is_on() {
    let world = or_skip!(bare_with(
        &super::stand_in::porkbun::KIT,
        Some(Address {
            ipv4: Some(IPV4),
            ipv6: None,
        })
    ));
    world.connect().await;
    let (_, cookie) = operator(&world).await;
    let flags = &world.hub.config.flags();
    flags
        .set("github:42", UNTRIED_ADAPTERS.key, &off())
        .await
        .unwrap();

    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["reading"], "not_supported", "{answer}");
    assert_eq!(answer["provider"]["provider"], "porkbun");
    assert_eq!(answer["provider"]["sets_records"], false, "{answer}");
    assert!(
        answer["message"]
            .as_str()
            .unwrap()
            .contains("not available on this hub yet"),
        "{answer}"
    );
    let (status, refused) = fix(&world, &cookie, json!({ "hosts": [], "replace": [] })).await;
    assert_eq!(
        (status, refused["error"]["code"].clone()),
        (409, json!("dns_not_supported")),
        "{refused}"
    );

    // On again (what it ships with in this development build): read through its own adapter.
    flags
        .set("github:42", UNTRIED_ADAPTERS.key, &[])
        .await
        .unwrap();
    let (_, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(answer["reading"], "read", "{answer}");
    assert_eq!(answer["provider"]["sets_records"], true, "{answer}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cloudflares_adapter_run_against_cloudflare_is_not_behind_the_flag() {
    let world = or_skip!(world());
    let (_, cookie) = operator(&world).await;
    world
        .hub
        .config
        .flags()
        .set("github:42", UNTRIED_ADAPTERS.key, &off())
        .await
        .unwrap();
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["reading"], "read", "{answer}");
    assert_eq!(answer["provider"]["sets_records"], true, "{answer}");
}
