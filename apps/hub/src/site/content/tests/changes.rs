//! Each change from Cloud Admin › Content: written, checked, served or not as its state says, and
//! on the audit chain in the same step; a site's own item edited, deleted and restored; and every
//! refusal with nothing changed.

use serde_json::json;

use super::{chain, list, new_post, operator, page, post, refused, world};

fn row<'a>(answer: &'a serde_json::Value, section: &str, slug: &str) -> &'a serde_json::Value {
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["section"] == section && row["item"]["slug"] == slug)
        .unwrap_or_else(|| panic!("{section}/{slug} not in {answer}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_post_is_a_draft_until_published_and_each_step_is_audited() {
    let world = or_skip!(world());
    let (me, cookie) = operator(&world).await;
    let (status, answer) = post(
        &world,
        "save",
        &cookie,
        json!({ "item": new_post("from-here"), "was": null }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert!(
        answer["recorded"]
            .as_str()
            .unwrap()
            .contains("blog/from-here"),
        "{answer}"
    );
    let made = row(&answer["answer"], "blog", "from-here");
    assert_eq!(made["status"], "draft");
    assert_eq!(made["origin"], "hub");
    assert_eq!(made["live"], false);
    assert_eq!(
        page(&world, "/blog/from-here").await.0,
        404,
        "a draft is not served"
    );

    let (status, answer) = post(
        &world,
        "publish",
        &cookie,
        json!({ "section": "blog", "slug": "from-here", "at": null }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(row(&answer["answer"], "blog", "from-here")["live"], true);
    let (status, _, html) = page(&world, "/blog/from-here").await;
    assert_eq!(status, 200);
    assert!(html.contains("Written in the hub."));

    let (status, answer) = post(
        &world,
        "unpublish",
        &cookie,
        json!({ "section": "blog", "slug": "from-here" }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(page(&world, "/blog/from-here").await.0, 404);

    let events = chain(&world).await;
    for event in ["content.saved", "content.published", "content.unpublished"] {
        assert!(
            events.iter().any(|(actor, name, detail)| actor == &me
                && name == event
                && detail.contains("blog/from-here")),
            "{event} not on the chain: {events:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_scheduled_item_waits_for_its_time_and_goes_out_when_it_comes() {
    let world = or_skip!(world());
    let (_, cookie) = operator(&world).await;
    post(&world, "save", &cookie, json!({ "item": new_post("soon") })).await;
    let (status, answer) = post(
        &world,
        "publish",
        &cookie,
        json!({ "section": "blog", "slug": "soon", "at": "2099-06-01T09:00:00Z" }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert!(
        answer["recorded"]
            .as_str()
            .unwrap()
            .contains("for 2099-06-01T09:00:00Z"),
        "{answer}"
    );
    let soon = row(&answer["answer"], "blog", "soon");
    assert_eq!(soon["status"], "scheduled");
    assert_eq!(soon["live"], false);
    assert_eq!(page(&world, "/blog/soon").await.0, 404);
    // Its time comes: the stored time moved back (G9: tests move the stored time, never sleep).
    sqlx::query("UPDATE content_items SET publish_at = 1700000000 WHERE slug = 'soon'")
        .execute(world.hub.accounts.store().pool())
        .await
        .unwrap();
    assert_eq!(
        page(&world, "/blog/soon").await.0,
        200,
        "served from its time"
    );
    let refusal = post(
        &world,
        "publish",
        &cookie,
        json!({ "section": "blog", "slug": "soon", "at": "next tuesday" }),
    )
    .await;
    refused(&refusal, 400, "invalid_time");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_site_s_item_edited_here_is_served_as_edited_and_restored_from_its_file() {
    let world = or_skip!(world());
    let (_, cookie) = operator(&world).await;
    let (_, before) = list(&world, Some(&cookie)).await;
    let mut item = row(&before, "blog", "hello")["item"].clone();
    assert_eq!(row(&before, "blog", "hello")["origin"], "site");
    item["title"] = json!("Hello, edited");
    let was = json!({ "section": "blog", "slug": "hello" });
    let (status, answer) = post(&world, "save", &cookie, json!({ "item": item, "was": was })).await;
    assert_eq!(status, 200, "{answer}");
    let edited = row(&answer["answer"], "blog", "hello");
    assert_eq!(edited["origin"], "edited");
    assert_eq!(edited["status"], "published", "an edit keeps its state");
    assert!(
        page(&world, "/blog/hello")
            .await
            .2
            .contains("<h1>Hello, edited</h1>")
    );

    let (status, answer) = post(&world, "delete", &cookie, was.clone()).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(row(&answer["answer"], "blog", "hello")["removed"], true);
    assert_eq!(
        page(&world, "/blog/hello").await.0,
        404,
        "a site's item deleted here is hidden"
    );
    let taken = post(
        &world,
        "save",
        &cookie,
        json!({ "item": new_post("hello") }),
    )
    .await;
    refused(&taken, 409, "slug_taken");

    let (status, answer) = post(&world, "restore", &cookie, was.clone()).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(row(&answer["answer"], "blog", "hello")["origin"], "site");
    assert!(
        page(&world, "/blog/hello")
            .await
            .2
            .contains("<h1>Hello from"),
        "the file's words again"
    );
    refused(
        &post(&world, "restore", &cookie, was).await,
        409,
        "nothing_to_restore",
    );
    let events = chain(&world).await;
    assert!(events.iter().any(|(_, name, _)| name == "content.deleted"));
    assert!(events.iter().any(|(_, name, _)| name == "content.restored"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bad_item_is_refused_with_each_problem_and_the_preview_shows_them_at_their_fields() {
    let world = or_skip!(world());
    let (_, cookie) = operator(&world).await;
    let mut item = new_post("bad");
    item["title"] = json!("");
    item["release"] = json!("1.0.0");
    item["body"] = json!("![Gone](no-such.png)\n\n```\nopen");
    let before = chain(&world).await.len();
    let refusal = post(&world, "save", &cookie, json!({ "item": item.clone() })).await;
    refused(&refusal, 400, "invalid_item");
    let message = refusal.1["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("title:") && message.contains("release:"),
        "{message}"
    );
    assert_eq!(chain(&world).await.len(), before, "nothing recorded");
    let (_, now) = list(&world, Some(&cookie)).await;
    assert!(
        !now["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["item"]["slug"] == "bad")
    );

    let (status, preview) = post(&world, "preview", &cookie, json!({ "item": item })).await;
    assert_eq!(status, 200, "{preview}");
    let fields: Vec<&str> = preview["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["field"].as_str().unwrap())
        .collect();
    assert!(
        fields.contains(&"title") && fields.contains(&"release") && fields.contains(&"body"),
        "{fields:?}"
    );
    assert!(
        preview["html"]
            .as_str()
            .unwrap()
            .contains("<article class=\"entry\">")
    );
    assert!(preview["url"].as_str().unwrap().ends_with("/blog/bad"));

    let unknown = post(
        &world,
        "save",
        &cookie,
        json!({ "item": new_post("x"), "colour": "red" }),
    )
    .await;
    refused(&unknown, 400, "invalid_request");
    let missing = post(
        &world,
        "publish",
        &cookie,
        json!({ "section": "blog", "slug": "nobody" }),
    )
    .await;
    refused(&missing, 404, "item_not_found");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_how_to_s_steps_are_given_to_the_video_composition_without_their_markup() {
    let world = or_skip!(world());
    let (_, cookie) = operator(&world).await;
    let response = world
        .hub
        .http
        .get(format!(
            "{}/api/v1/content/video-props?section=guides&slug=connect-an-ai",
            world.hub.url
        ))
        .header("sec-fetch-site", "same-origin")
        .header(reqwest::header::COOKIE, &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let props: serde_json::Value = response.json().await.unwrap();
    assert_eq!(props["brand"], world.hub.config.site().name());
    assert_eq!(props["steps"].as_array().unwrap().len(), 3);
    assert_eq!(props["steps"][0]["text"], "Open Settings.");
    assert_eq!(props["file"], "out/connect-an-ai.mp4");
    let post = world
        .hub
        .http
        .get(format!(
            "{}/api/v1/content/video-props?section=blog&slug=hello",
            world.hub.url
        ))
        .header("sec-fetch-site", "same-origin")
        .header(reqwest::header::COOKIE, &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(post.status(), 404, "a video is made from a how-to");
}
