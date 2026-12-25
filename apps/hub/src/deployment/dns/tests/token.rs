//! The DNS provider's token goes to the provider and nowhere else: not in an answer, a refusal,
//! an audit line, an event on the chain or what the command line prints.

use serde_json::json;

use super::answer::by_hand;
use super::{TOKEN, chain, fix, get, operator, refused, world};
use crate::ops::providers::model::PROVIDERS_PATH;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_token_is_in_no_answer_refusal_audit_line_event_or_printout() {
    let world = or_skip!(world());
    by_hand(&world);
    let (_, cookie) = operator(&world).await;
    let mut seen = Vec::new();

    seen.push(get(&world, Some(&cookie)).await.1.to_string());
    let (status, fixed) = fix(
        &world,
        &cookie,
        json!({ "hosts": [], "replace": ["app.example.localhost"] }),
    )
    .await;
    assert_eq!(status, 200, "{fixed}");
    seen.push(fixed.to_string());
    let mut printed = Vec::new();
    crate::deployment::dns::cli::status(
        &mut printed,
        &world.hub.hub.dns,
        &world.hub.config,
        crate::deployment::dns::service::Reach {
            providers: world.providers(),
            untried: true,
        },
    )
    .await
    .unwrap();
    seen.push(String::from_utf8(printed).unwrap());

    // Cloudflare stops taking it: the refusal sends the operator to Providers, without it.
    world.vendor.take_only("a-token-made-later");
    let (_, answer) = get(&world, Some(&cookie)).await;
    assert_eq!(answer["reading"], "refused", "{answer}");
    seen.push(answer.to_string());
    let refusal = fix(&world, &cookie, json!({ "hosts": [], "replace": [] })).await;
    refused(&refusal, 502, "dns_refused", PROVIDERS_PATH);
    seen.push(refusal.1.to_string());

    for (actor, event, detail) in chain(&world).await {
        seen.push(format!("{actor} {event} {detail}"));
    }
    for line in world.hub.hub.audit.after(0, 10_000).await.unwrap() {
        seen.push(format!("{line:?}"));
    }
    assert!(seen.len() > 6, "{seen:?}");
    for text in &seen {
        assert!(!text.contains(TOKEN), "the token in: {text}");
    }
}
