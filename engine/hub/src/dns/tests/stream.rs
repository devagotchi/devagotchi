//! `dns_fix` watched (`Accept: text/event-stream`): each step a server-sent `step` event as it is
//! taken, in order, then one `done` with the same answer a plain fix gives (its steps the ones
//! streamed); a fix refused part-way ends with one `refused` carrying the refusal and its
//! status; and the stream is the same call, under the same origin check and permission.

use reqwest::header;
use serde_json::{Value, json};

use super::answer::by_hand;
use super::{World, chain, holding, operator, world};

/// The events of a watched fix, `(event, data)`, in order, once the stream has ended.
async fn watch(
    world: &World,
    cookie: &str,
    origin: &str,
    body: Value,
) -> (u16, Vec<(String, Value)>) {
    let response = world
        .hub
        .http
        .post(format!("{}/api/v1/dns/fix", world.hub.url))
        .header(
            header::HOST,
            format!("ops.example.localhost:{}", world.port),
        )
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .header(header::ACCEPT, "text/event-stream")
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    let text = response.text().await.unwrap();
    let events = text
        .split("\n\n")
        .filter_map(|block| {
            let mut event = None;
            let mut data = String::new();
            for line in block.lines() {
                if let Some(name) = line.strip_prefix("event: ") {
                    event = Some(name.to_string());
                } else if let Some(more) = line.strip_prefix("data: ") {
                    data.push_str(more);
                }
            }
            Some((event?, serde_json::from_str(&data).unwrap_or(Value::Null)))
        })
        .collect();
    (status, events)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_watched_fix_streams_each_step_as_it_is_taken_then_its_answer() {
    let world = or_skip!(world());
    by_hand(&world);
    let (_, cookie) = operator(&world).await;
    let all = json!({ "hosts": [], "replace": ["app.example.localhost"] });
    let (status, events) = watch(&world, &cookie, &world.ops_origin(), all).await;
    assert_eq!(status, 200);
    let (last, answer) = events.last().unwrap().clone();
    assert_eq!(last, "done", "{events:?}");
    let steps: Vec<&Value> = events
        .iter()
        .filter(|(event, _)| event == "step")
        .map(|(_, data)| data)
        .collect();
    assert_eq!(
        events.len(),
        steps.len() + 1,
        "steps, then the answer, and nothing else"
    );
    assert_eq!(
        Value::Array(steps.iter().map(|step| (*step).clone()).collect()),
        answer["steps"],
        "the answer keeps the steps streamed"
    );
    let kinds: Vec<&str> = steps
        .iter()
        .map(|step| step["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds[0], "zone");
    assert_eq!(kinds[1..8], ["read"; 7]);
    assert_eq!(kinds.last(), Some(&"check"), "{kinds:?}");
    assert!(
        steps[0]["words"]
            .as_str()
            .unwrap()
            .starts_with("Found the zone example.localhost at Cloudflare"),
        "{:?}",
        steps[0]
    );
    let made: Vec<&str> = steps
        .iter()
        .filter(|step| step["kind"] == "change")
        .map(|step| step["words"].as_str().unwrap())
        .collect();
    assert!(
        made.contains(
            &"Removed CNAME preview.example.net (proxied) at app.example.localhost, at Cloudflare."
        ),
        "{made:?}"
    );
    assert_eq!(made.len(), answer["changed"].as_array().unwrap().len());
    let audited = steps.iter().filter(|step| step["kind"] == "audit").count();
    let on_chain = chain(&world)
        .await
        .iter()
        .filter(|(_, event, _)| event.starts_with("dns."))
        .count();
    assert_eq!(
        (audited, on_chain),
        (made.len(), made.len()),
        "each change on the chain once"
    );
    assert_eq!(world.vendor.at("app.example.localhost"), ["A 203.0.113.7"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_watched_fix_refused_part_way_ends_with_the_refusal_after_its_steps() {
    let world = or_skip!(world());
    by_hand(&world);
    let (_, cookie) = operator(&world).await;
    world.vendor.fail_writes_to("auth.example.localhost");
    let all = json!({ "hosts": [], "replace": [] });
    let (status, events) = watch(&world, &cookie, &world.ops_origin(), all).await;
    assert_eq!(status, 200, "the stream opened before the refusal");
    let (last, refusal) = events.last().unwrap().clone();
    assert_eq!(last, "refused", "{events:?}");
    assert_eq!(refusal["status"], 502);
    assert_eq!(refusal["error"]["code"], "dns_failed");
    assert!(
        refusal["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("Made 1 change (www.example.localhost: create A 203.0.113.7)."),
        "{refusal}"
    );
    let failed = &events[events.len() - 2].1;
    assert_eq!(
        (failed["kind"].as_str(), failed["outcome"].as_str()),
        (Some("change"), Some("failed"))
    );
    assert!(
        failed["words"]
            .as_str()
            .unwrap()
            .contains("1004 DNS Validation Error"),
        "{failed}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_watched_fix_is_refused_as_a_plain_one_is_from_another_site_or_without_the_permission() {
    let world = or_skip!(world());
    by_hand(&world);
    let (_, operator) = operator(&world).await;
    let all = json!({ "hosts": [], "replace": [] });
    let response = world
        .hub
        .http
        .post(format!("{}/api/v1/dns/fix", world.hub.url))
        .header(header::ORIGIN, "https://elsewhere.example")
        .header(header::COOKIE, &operator)
        .header(header::ACCEPT, "text/event-stream")
        .json(&all)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
    let (_, support) = holding(&world, "support@example.com", "support").await;
    let (status, events) = watch(&world, &support, &world.ops_origin(), all).await;
    assert_eq!(status, 403, "{events:?}");
    assert!(world.vendor.writes().is_empty(), "nothing was changed");
}
