//! `dns_get`: each of the service's hosts right, missing or elsewhere as the provider holds it,
//! with what it is now and the plan that sets it; when the provider cannot be read, why, with
//! the records to set by hand; and a provider other than Cloudflare, read through its adapter.

use serde_json::json;

use super::{HOSTS, IPV4, World, bare, bare_with, get, host, operator, world};
use crate::deployment::dns::model::Address;

/// The zone as an operator left it by hand: the site right, the app a proxied CNAME to a
/// preview, sign-in at another server, MCP proxied, the API right, www and the panel missing,
/// and records the hub never touches beside them.
pub(super) fn by_hand(world: &World) {
    let vendor = &world.vendor;
    vendor.add("A", "example.localhost", "203.0.113.7", false);
    vendor.add("TXT", "example.localhost", "v=spf1 -all", false);
    vendor.add("MX", "example.localhost", "mail.example.net", false);
    vendor.add(
        "CNAME",
        "app.example.localhost",
        "preview.example.net",
        true,
    );
    vendor.add("A", "auth.example.localhost", "198.51.100.4", false);
    vendor.add("A", "mcp.example.localhost", "203.0.113.7", true);
    vendor.add("A", "api.example.localhost", "203.0.113.7", false);
    vendor.add("A", "blog.example.localhost", "192.0.2.80", false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_host_is_right_missing_or_elsewhere_as_the_provider_holds_it() {
    let world = or_skip!(world());
    by_hand(&world);
    let (_, cookie) = operator(&world).await;
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["reading"], "read", "{answer}");
    assert_eq!(answer["can_change"], true);
    assert_eq!(
        answer["address"],
        json!({ "ipv4": "203.0.113.7", "ipv6": null })
    );
    assert_eq!(
        answer["zone"],
        json!({ "name": "example.localhost", "status": "active" })
    );
    assert_eq!(answer["provider"]["provider"], "cloudflare");
    assert_eq!(answer["provider"]["sets_records"], true);
    let listed: Vec<&str> = answer["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|host| host["host"].as_str().unwrap())
        .collect();
    assert_eq!(listed, HOSTS, "the host split's names, and no other");
    let roles: Vec<&str> = answer["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|host| host["role"].as_str().unwrap())
        .collect();
    assert_eq!(roles, ["site", "www", "app", "auth", "mcp", "api", "ops"]);

    for (name, state) in [
        ("example.localhost", "right"),
        ("www.example.localhost", "missing"),
        ("app.example.localhost", "elsewhere"),
        ("auth.example.localhost", "elsewhere"),
        ("mcp.example.localhost", "elsewhere"),
        ("api.example.localhost", "right"),
        ("ops.example.localhost", "missing"),
    ] {
        let one = host(&answer, name);
        assert_eq!(one["state"], state, "{name}: {one}");
        assert_eq!(
            one["want"],
            json!([{ "type": "A", "content": "203.0.113.7", "proxied": false }]),
            "{name}"
        );
        assert_eq!(one["why"].is_null(), state == "right", "{name}: {one}");
    }
    // Only address records are its: the site's TXT and MX are not what it is now.
    assert_eq!(
        host(&answer, "example.localhost")["now"],
        json!([{ "type": "A", "content": "203.0.113.7", "proxied": false }])
    );
    let app = host(&answer, "app.example.localhost");
    assert_eq!(
        app["now"],
        json!([{ "type": "CNAME", "content": "preview.example.net", "proxied": true }])
    );
    assert_eq!(app["needs_replace"], true);
    assert_eq!(
        app["plan"],
        json!([
            { "action": "delete", "record": { "type": "CNAME", "content": "preview.example.net", "proxied": true }, "was": null, "replaces": true },
            { "action": "create", "record": { "type": "A", "content": "203.0.113.7", "proxied": false }, "was": null, "replaces": false }
        ])
    );
    let auth = host(&answer, "auth.example.localhost");
    assert_eq!(
        auth["needs_replace"], false,
        "another address is updated in place"
    );
    assert_eq!(auth["plan"][0]["action"], "update");
    assert_eq!(auth["plan"][0]["was"]["content"], "198.51.100.4");
    assert!(
        auth["why"].as_str().unwrap().contains("198.51.100.4"),
        "{auth}"
    );
    let mcp = host(&answer, "mcp.example.localhost");
    assert_eq!(mcp["needs_replace"], true, "a proxied record is replaced");
    assert!(mcp["why"].as_str().unwrap().contains("proxied"), "{mcp}");
    assert_eq!(
        host(&answer, "www.example.localhost")["plan"][0]["action"],
        "create"
    );
    let message = answer["message"].as_str().unwrap();
    assert!(message.contains("5 of 7 hosts"), "{message}");
    assert!(
        world.vendor.writes().is_empty(),
        "reading changes nothing: {:?}",
        world.vendor.writes()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_an_address_or_a_provider_the_answer_says_what_is_missing() {
    // No address: nothing to point at, whatever the provider.
    let world = or_skip!(bare(None));
    let (_, cookie) = operator(&world).await;
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["reading"], "no_address", "{answer}");
    assert!(
        answer["message"]
            .as_str()
            .unwrap()
            .contains("DEVAGOTCHI_HUB_PUBLIC_IPV4"),
        "{answer}"
    );
    assert_eq!(answer["hosts"].as_array().unwrap().len(), 7);
    assert_eq!(host(&answer, "app.example.localhost")["want"], json!([]));

    // An address and no provider: each host's records, to set by hand or once one is connected.
    let world = or_skip!(bare(Some(Address {
        ipv4: Some(IPV4),
        ipv6: Some("2001:db8::7".parse().unwrap()),
    })));
    let (_, cookie) = operator(&world).await;
    let (_, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(answer["reading"], "no_provider", "{answer}");
    assert!(answer["provider"].is_null());
    let app = host(&answer, "app.example.localhost");
    assert!(app["state"].is_null(), "not read: {app}");
    assert_eq!(
        app["want"],
        json!([
            { "type": "A", "content": "203.0.113.7", "proxied": false },
            { "type": "AAAA", "content": "2001:db8::7", "proxied": false }
        ])
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_provider_other_than_cloudflare_is_read_through_its_own_adapter() {
    // Porkbun connected, as the Providers screen connects it, through its own check.
    let world = or_skip!(bare_with(
        &super::stand_in::porkbun::KIT,
        Some(Address {
            ipv4: Some(IPV4),
            ipv6: None,
        })
    ));
    world.connect().await;
    world
        .vendor
        .add("A", "app.example.localhost", "198.51.100.4", false);
    let (_, cookie) = operator(&world).await;
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["reading"], "read", "{answer}");
    assert_eq!(answer["provider"]["provider"], "porkbun");
    assert_eq!(answer["provider"]["sets_records"], true);
    assert_eq!(
        answer["zone"],
        json!({ "name": "example.localhost", "status": "listed" })
    );
    assert!(
        answer["message"]
            .as_str()
            .unwrap()
            .contains("Porkbun's zone"),
        "{answer}"
    );
    assert_eq!(host(&answer, "app.example.localhost")["state"], "elsewhere");
    assert_eq!(host(&answer, "www.example.localhost")["state"], "missing");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_token_and_a_missing_zone_are_said_with_what_to_do() {
    let world = or_skip!(world());
    let (_, cookie) = operator(&world).await;

    world.vendor.take_only("another-token");
    let (status, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["reading"], "refused", "{answer}");
    let message = answer["message"].as_str().unwrap();
    assert!(message.contains("Edit zone DNS"), "{message}");

    world.vendor.take_only(super::TOKEN);
    world.vendor.drop_zone();
    let (_, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(answer["reading"], "no_zone", "{answer}");
    assert!(
        answer["message"]
            .as_str()
            .unwrap()
            .contains("example.localhost"),
        "{answer}"
    );
    assert!(answer["zone"].is_null());
}
