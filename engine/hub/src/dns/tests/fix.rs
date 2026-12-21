//! `dns_fix`: what is missing is created and what points at another address updated, a CNAME or
//! a proxied record replaced only at a host the fix names, no other record touched, a second fix
//! changing nothing, and each change on the home tenant's chain before it is answered.

use serde_json::{Value, json};

use super::answer::by_hand;
use super::{chain, fix, host, operator, refused, world};
use crate::dns::model::DNS_PATH;

/// The changes an answer reports, as `host: change`.
fn changed(answer: &Value) -> Vec<String> {
    answer["changed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|done| {
            format!(
                "{}: {} {} {}",
                done["host"].as_str().unwrap(),
                done["change"]["action"].as_str().unwrap(),
                done["change"]["record"]["type"].as_str().unwrap(),
                done["change"]["record"]["content"].as_str().unwrap()
            )
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fix_creates_what_is_missing_updates_what_points_elsewhere_and_leaves_replacements() {
    let world = or_skip!(world());
    by_hand(&world);
    let untouched = ["example.localhost", "blog.example.localhost"]
        .map(|name| (name, world.cloudflare.at(name)));
    let (me, cookie) = operator(&world).await;

    let (status, answer) = fix(&world, &cookie, json!({ "hosts": [], "replace": [] })).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(
        changed(&answer),
        [
            "www.example.localhost: create A 203.0.113.7",
            "auth.example.localhost: update A 203.0.113.7",
            "ops.example.localhost: create A 203.0.113.7",
        ]
    );
    let left: Vec<&str> = answer["left"]
        .as_array()
        .unwrap()
        .iter()
        .map(|left| left["host"].as_str().unwrap())
        .collect();
    assert_eq!(left, ["app.example.localhost", "mcp.example.localhost"]);
    assert!(
        answer["left"][0]["why"].as_str().unwrap().contains(
            "replacing it moves app.example.localhost to this server, and was not chosen"
        ),
        "{answer}"
    );

    // At the provider: the new records DNS only with the automatic time to live; the CNAME and
    // the proxied record still there; every other record as it was.
    let records = world.cloudflare.records();
    for name in ["www.example.localhost", "ops.example.localhost"] {
        let made = records.iter().find(|record| record.name == name).unwrap();
        assert_eq!(
            (made.kind.as_str(), made.content.as_str()),
            ("A", "203.0.113.7")
        );
        assert!(!made.proxied && made.ttl == 1, "{made:?}");
    }
    assert_eq!(
        world.cloudflare.at("auth.example.localhost"),
        ["A 203.0.113.7"]
    );
    assert_eq!(
        world.cloudflare.at("app.example.localhost"),
        ["CNAME preview.example.net, proxied"]
    );
    assert_eq!(
        world.cloudflare.at("mcp.example.localhost"),
        ["A 203.0.113.7, proxied"]
    );
    for (name, before) in &untouched {
        assert_eq!(&world.cloudflare.at(name), before, "{name} is not touched");
    }
    assert!(
        world
            .cloudflare
            .writes()
            .iter()
            .all(|call| !call.starts_with("DELETE")),
        "nothing was deleted: {:?}",
        world.cloudflare.writes()
    );

    // The answer after, as the provider holds it now.
    let after = &answer["answer"];
    for (name, state) in [
        ("www.example.localhost", "right"),
        ("auth.example.localhost", "right"),
        ("ops.example.localhost", "right"),
        ("app.example.localhost", "elsewhere"),
    ] {
        assert_eq!(host(after, name)["state"], state, "{name}");
    }

    // Each change on the home tenant's chain, by the operator, with what it was.
    let events = chain(&world).await;
    let dns: Vec<&(String, String, String)> = events
        .iter()
        .filter(|(_, event, _)| event.starts_with("dns."))
        .collect();
    assert_eq!(dns.len(), 3, "{events:?}");
    assert_eq!(
        dns[1],
        &(
            me.clone(),
            "dns.update".to_string(),
            "auth.example.localhost: update A 198.51.100.4 to A 203.0.113.7 at Cloudflare"
                .to_string()
        )
    );
    assert!(dns.iter().all(|(actor, _, _)| *actor == me));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cname_or_a_proxied_record_is_replaced_only_at_the_host_named() {
    let world = or_skip!(world());
    by_hand(&world);
    let (_, cookie) = operator(&world).await;

    // The app named to be set and replaced: its CNAME goes, its A comes; MCP stays proxied.
    let (status, answer) = fix(
        &world,
        &cookie,
        json!({ "hosts": ["app.example.localhost"], "replace": ["App.Example.Localhost."] }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(
        changed(&answer),
        [
            "app.example.localhost: delete CNAME preview.example.net",
            "app.example.localhost: create A 203.0.113.7",
        ]
    );
    assert_eq!(answer["left"], json!([]));
    assert_eq!(
        world.cloudflare.at("app.example.localhost"),
        ["A 203.0.113.7"]
    );
    assert_eq!(
        world.cloudflare.at("mcp.example.localhost"),
        ["A 203.0.113.7, proxied"]
    );
    assert!(
        world.cloudflare.at("www.example.localhost").is_empty(),
        "a host the fix does not name is not set"
    );
    let events = chain(&world).await;
    assert!(
        events.iter().any(|(_, event, detail)| event == "dns.delete"
            && detail
                == "app.example.localhost: delete CNAME preview.example.net (proxied) at Cloudflare"),
        "{events:?}"
    );

    // The proxied record, named: it is made DNS only in place.
    let (status, answer) = fix(
        &world,
        &cookie,
        json!({ "hosts": [], "replace": ["mcp.example.localhost"] }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert!(
        changed(&answer).contains(&"mcp.example.localhost: update A 203.0.113.7".to_string()),
        "{answer}"
    );
    assert_eq!(
        world.cloudflare.at("mcp.example.localhost"),
        ["A 203.0.113.7"]
    );
    let after = &answer["answer"];
    assert!(
        after["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|host| host["state"] == "right"),
        "{after}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_fix_changes_nothing() {
    let world = or_skip!(world());
    by_hand(&world);
    let (_, cookie) = operator(&world).await;
    let all = json!({ "hosts": [], "replace": [
        "app.example.localhost", "mcp.example.localhost"
    ] });
    let (status, first) = fix(&world, &cookie, all.clone()).await;
    assert_eq!(status, 200, "{first}");
    let writes = world.cloudflare.writes().len();
    let events = chain(&world).await.len();

    let (status, again) = fix(&world, &cookie, all).await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(again["changed"], json!([]));
    assert_eq!(again["left"], json!([]));
    assert_eq!(
        world.cloudflare.writes().len(),
        writes,
        "no call changed anything"
    );
    assert_eq!(
        chain(&world).await.len(),
        events,
        "nothing more on the chain"
    );
    assert!(
        again["answer"]["message"]
            .as_str()
            .unwrap()
            .starts_with("Every host points at this server"),
        "{again}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fix_sets_only_the_service_s_hosts_and_says_what_a_failure_left() {
    let world = or_skip!(world());
    by_hand(&world);
    let (_, cookie) = operator(&world).await;

    for body in [
        json!({ "hosts": ["blog.example.localhost"], "replace": [] }),
        json!({ "hosts": [], "replace": ["example.net"] }),
        json!({ "hosts": ["www.example.localhost"], "replace": ["app.example.localhost"] }),
    ] {
        refused(
            &fix(&world, &cookie, body.clone()).await,
            400,
            "unknown_host",
            DNS_PATH,
        );
    }
    refused(
        &fix(
            &world,
            &cookie,
            json!({ "hosts": [], "replace": [], "delete": true }),
        )
        .await,
        400,
        "invalid_request",
        DNS_PATH,
    );
    assert!(world.cloudflare.writes().is_empty(), "nothing was changed");

    // Cloudflare refuses a write part-way: what was made is said and on the chain, nothing after.
    world.cloudflare.fail_writes_to("auth.example.localhost");
    let (status, answer) = fix(&world, &cookie, json!({ "hosts": [], "replace": [] })).await;
    assert_eq!(status, 502, "{answer}");
    assert_eq!(answer["error"]["code"], "dns_failed");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with("Made 1 change (www.example.localhost: create A 203.0.113.7)."),
        "{message}"
    );
    assert!(message.contains("1004 DNS Validation Error"), "{message}");
    assert!(
        world.cloudflare.at("ops.example.localhost").is_empty(),
        "nothing after the failure"
    );
    let events = chain(&world).await;
    let dns: Vec<&String> = events
        .iter()
        .filter(|(_, event, _)| event.starts_with("dns."))
        .map(|(_, _, detail)| detail)
        .collect();
    assert_eq!(
        dns,
        ["www.example.localhost: create A 203.0.113.7 at Cloudflare"]
    );
}
