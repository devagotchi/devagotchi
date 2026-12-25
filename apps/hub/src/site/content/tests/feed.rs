//! The Atom feed and the sitemap: what the site serves now and nothing else, each with the
//! elements RFC 4287 and sitemaps.org ask for.

use super::{page, world};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_feed_carries_what_is_served_newest_first_and_no_draft() {
    let world = or_skip!(world());
    let response = world
        .hub
        .http
        .get(format!("{}/feed.xml", world.hub.url))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let kind = response.headers()["content-type"]
        .to_str()
        .unwrap()
        .to_string();
    assert!(kind.starts_with("application/atom+xml"), "{kind}");
    let feed = response.text().await.unwrap();
    let root = roxmltree::Document::parse(&feed).expect("the feed is XML");
    let top = root.root_element();
    assert_eq!(top.tag_name().name(), "feed");
    for required in ["id", "title", "updated", "author"] {
        assert!(
            top.children().any(|n| n.tag_name().name() == required),
            "the feed's {required}"
        );
    }
    let entries: Vec<_> = top
        .children()
        .filter(|n| n.tag_name().name() == "entry")
        .collect();
    let ids: Vec<String> = entries
        .iter()
        .map(|entry| {
            for required in ["id", "title", "updated"] {
                assert!(
                    entry.children().any(|n| n.tag_name().name() == required),
                    "{required}"
                );
            }
            entry
                .children()
                .find(|n| n.tag_name().name() == "id")
                .unwrap()
                .text()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(ids.len(), 6, "{ids:?}");
    assert!(ids[0].ends_with("/help/sign-in"), "newest first: {ids:?}");
    assert!(ids.last().unwrap().ends_with("/blog/due"));
    assert!(
        !feed.contains("not-yet")
            && !feed.contains("Secret words")
            && !feed.contains("/blog/later")
    );
    // The body travels escaped, never as markup of the feed's own.
    assert!(
        feed.contains("&lt;strong&gt;first&lt;/strong&gt;"),
        "{feed}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_sitemap_lists_each_section_and_item_served_with_the_day_it_changed() {
    let world = or_skip!(world());
    let (status, _, sitemap) = page(&world, "/sitemap.xml").await;
    assert_eq!(status, 200);
    roxmltree::Document::parse(&sitemap).expect("the sitemap is XML");
    let base =
        &crate::site::discovery::site_base(&world.hub.config.site(), &world.hub.config.public_url);
    for (path, day) in [
        ("/blog/hello", "2026-12-01"),
        ("/guides/connect-an-ai", "2026-12-02"),
        ("/videos/tour", "2026-12-03"),
        ("/changelog/v1-2-0", "2026-12-04"),
        ("/help/sign-in", "2026-12-05"),
        ("/blog", "2026-12-01"),
    ] {
        let line = format!("<url><loc>{base}{path}</loc><lastmod>{day}</lastmod></url>");
        assert!(sitemap.contains(&line), "{line} not in {sitemap}");
    }
    assert!(
        sitemap.contains(&format!("<loc>{base}/docs</loc>")),
        "the site's pages stay"
    );
    assert!(!sitemap.contains("not-yet") && !sitemap.contains("/blog/later"));
}
