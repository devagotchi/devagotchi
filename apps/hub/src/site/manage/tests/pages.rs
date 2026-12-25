//! A page's search words as the live site serves them: a page edited reads back in its head (its
//! title, description and share picture), a page set not to be indexed carries `noindex` and
//! leaves `/sitemap.xml`, and restoring brings back the site's own words; each change is on the
//! audit chain.

use serde_json::json;

use super::{SITE, chain, meta, operator, page, post, read, refused, title, world};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_page_edited_reads_back_in_its_head_and_restoring_brings_back_the_sites_words() {
    let hub = or_skip!(world());
    let cookie = operator(&hub).await;
    let before = page(&hub, "/about").await;
    let (own_title, own_description) = (
        title(&before).to_string(),
        meta(&before, "name", "description").unwrap().to_string(),
    );
    assert!(own_title.ends_with(" · Devagotchi"), "{own_title}");

    let (status, answer) = read(&hub, "pages", &cookie).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["title_max"], 60);
    assert_eq!(answer["description_max"], 160);
    assert_eq!(answer["can_change"], true);
    let about = answer["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["page"] == "about")
        .unwrap()
        .clone();
    assert_eq!(about["url"], format!("{SITE}/about"));
    assert_eq!(
        about["own"]["title"],
        own_title.as_str(),
        "the site's words as served"
    );
    assert_eq!(about["served"], about["own"]);
    assert_eq!(about["indexed"], true);
    assert!(about["edit"].is_null());
    let pictures: Vec<&str> = answer["pictures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|picture| picture["name"].as_str().unwrap())
        .collect();
    assert!(pictures.contains(&"icon-512.png"), "{pictures:?}");

    let (status, changed) = post(
        &hub,
        "pages/save",
        &cookie,
        json!({
            "page": "about",
            "title": "  Who runs   your servers ",
            "description": "The people behind the service, and what it does for you today.",
            "image": "icon-512.png",
            "indexed": true
        }),
    )
    .await;
    assert_eq!(status, 200, "{changed}");
    assert!(changed["recorded"].as_str().unwrap().contains("/about"));
    let row = changed["answer"]["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["page"] == "about")
        .unwrap()
        .clone();
    assert_eq!(row["served"]["title"], "Who runs your servers");
    assert_eq!(row["served"]["image"], "icon-512.png");
    assert_eq!(row["own"]["title"], own_title.as_str());
    assert_eq!(row["changed_by_name"], "Jesse");

    // The live page says it, its cards too, and the site's name is not added to a title of its own.
    let after = page(&hub, "/about").await;
    assert_eq!(title(&after), "Who runs your servers");
    assert_eq!(
        meta(&after, "property", "og:title"),
        Some("Who runs your servers")
    );
    assert_eq!(
        meta(&after, "name", "twitter:title"),
        Some("Who runs your servers")
    );
    let description = "The people behind the service, and what it does for you today.";
    assert_eq!(meta(&after, "name", "description"), Some(description));
    assert_eq!(
        meta(&after, "property", "og:description"),
        Some(description)
    );
    let image = meta(&after, "property", "og:image").unwrap();
    assert!(image.contains("/assets/icon-512.png?v="), "{image}");
    assert_eq!(meta(&after, "name", "robots"), None);
    // Its words on the page itself are the site's still.
    assert!(after.contains("<h1>About Devagotchi</h1>"), "{after}");
    // Another page is untouched.
    let terms = page(&hub, "/terms").await;
    assert!(title(&terms).ends_with(" · Devagotchi"));

    // A section's index takes its own words too.
    let (status, _) = post(
        &hub,
        "pages/save",
        &cookie,
        json!({ "page": "guides", "title": "Guides: step by step", "indexed": true }),
    )
    .await;
    assert_eq!(status, 200);
    let guides = page(&hub, "/guides").await;
    assert_eq!(title(&guides), "Guides: step by step");
    assert_eq!(
        meta(&guides, "property", "og:title"),
        Some("Guides: step by step")
    );

    // Back to the site's words: the head says what it said before.
    let (status, restored) = post(&hub, "pages/restore", &cookie, json!({ "page": "about" })).await;
    assert_eq!(status, 200, "{restored}");
    let again = page(&hub, "/about").await;
    assert_eq!(title(&again), own_title);
    assert_eq!(
        meta(&again, "name", "description"),
        Some(own_description.as_str())
    );
    let image = meta(&again, "property", "og:image").unwrap();
    assert!(image.contains("/assets/preview.png?v="), "{image}");
    let nothing = post(&hub, "pages/restore", &cookie, json!({ "page": "about" })).await;
    refused(&nothing, 409, "nothing_to_restore");

    let events = chain(&hub).await;
    let saved = events
        .iter()
        .find(|(event, detail)| event == "site.page_saved" && detail.contains("/about"))
        .unwrap_or_else(|| panic!("{events:?}"));
    assert!(saved.1.contains("Who runs your servers"), "{saved:?}");
    assert!(
        events
            .iter()
            .any(|(event, detail)| event == "site.page_restored" && detail.contains("/about")),
        "{events:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_page_set_not_to_be_indexed_carries_noindex_and_leaves_the_sitemap() {
    let hub = or_skip!(world());
    let cookie = operator(&hub).await;
    let sitemap = page(&hub, "/sitemap.xml").await;
    for loc in ["/", "/privacy", "/blog", "/terms"] {
        assert!(
            sitemap.contains(&format!("<loc>{SITE}{loc}</loc>")),
            "{loc}: {sitemap}"
        );
    }
    for page_name in ["privacy", "blog", "landing"] {
        let (status, answer) = post(
            &hub,
            "pages/save",
            &cookie,
            json!({ "page": page_name, "indexed": false }),
        )
        .await;
        assert_eq!(status, 200, "{answer}");
    }
    for path in ["/privacy", "/blog", "/"] {
        let html = page(&hub, path).await;
        assert_eq!(meta(&html, "name", "robots"), Some("noindex"), "{path}");
    }
    assert_eq!(meta(&page(&hub, "/terms").await, "name", "robots"), None);
    // A blog's index set aside leaves its posts to be found.
    let sitemap = page(&hub, "/sitemap.xml").await;
    for gone in ["/", "/privacy", "/blog"] {
        assert!(
            !sitemap.contains(&format!("<loc>{SITE}{gone}</loc>")),
            "{gone}: {sitemap}"
        );
    }
    assert!(sitemap.contains(&format!("<loc>{SITE}/terms</loc>")));
    assert!(
        sitemap.contains(&format!("<loc>{SITE}/blog/welcome</loc>")),
        "{sitemap}"
    );

    // Cloud Admin › Site › Search lists the sitemap's pages as `/sitemap.xml` serves them.
    let (status, search) = read(&hub, "search", &cookie).await;
    assert_eq!(status, 200, "{search}");
    let listed: Vec<String> = search["sitemap"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| format!("<loc>{}</loc>", line["loc"].as_str().unwrap()))
        .collect();
    let served: Vec<String> = sitemap
        .lines()
        .filter_map(|line| line.split("<loc>").nth(1))
        .map(|rest| format!("<loc>{}</loc>", rest.split("</loc>").next().unwrap()))
        .collect();
    assert_eq!(listed, served);

    // Indexed again, back in.
    let (status, _) = post(&hub, "pages/restore", &cookie, json!({ "page": "privacy" })).await;
    assert_eq!(status, 200);
    assert!(
        page(&hub, "/sitemap.xml")
            .await
            .contains(&format!("<loc>{SITE}/privacy</loc>"))
    );
    assert_eq!(meta(&page(&hub, "/privacy").await, "name", "robots"), None);
}
