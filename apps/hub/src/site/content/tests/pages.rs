//! Each kind as the site serves it: its page with its card and structured data (`BlogPosting`,
//! `HowTo` with its steps, `VideoObject`), the indexes and tag pages, YouTube embedded only on a
//! press from its privacy-enhanced domain, drafts never served, scheduled items from their time,
//! and nothing a writer typed becoming HTML of its own.

use super::{json_ld, page, world};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_post_is_served_with_its_card_and_its_blog_posting() {
    let world = or_skip!(world());
    let (status, csp, html) = page(&world, "/blog/hello").await;
    assert_eq!(status, 200, "{html}");
    let name = world.hub.config.site().name().to_string();
    assert!(
        html.contains(&format!("<h1>Hello from {name}</h1>")),
        "placeholders filled: {html}"
    );
    assert!(
        html.contains("<meta property=\"og:type\" content=\"article\">"),
        "{html}"
    );
    assert!(
        html.contains(
            "<meta property=\"article:published_time\" content=\"2026-12-01T00:00:00Z\">"
        )
    );
    assert!(html.contains("<meta property=\"article:tag\" content=\"launch\">"));
    assert!(html.contains("rel=\"canonical\""));
    assert!(
        html.contains("type=\"application/atom+xml\""),
        "the feed is linked"
    );
    assert!(html.contains("<a href=\"/tags/news\">news</a>"));
    // What the writer typed is text: the code block's tags are escaped, its link kept.
    assert!(
        html.contains("echo &quot;&lt;b&gt;not bold&lt;/b&gt;&quot;")
            || html.contains("echo \"&lt;b&gt;not bold&lt;/b&gt;\""),
        "{html}"
    );
    assert!(!html.contains("<b>not bold</b>"));
    assert!(html.contains("<a href=\"https://example.org\">a link</a>"));
    let data = json_ld(&html);
    assert_eq!(data.len(), 1, "{data:?}");
    assert_eq!(data[0]["@type"], "BlogPosting");
    assert_eq!(data[0]["datePublished"], "2026-12-01T00:00:00Z");
    assert_eq!(data[0]["author"]["name"], "Ada");
    assert!(data[0]["url"].as_str().unwrap().ends_with("/blog/hello"));
    assert!(
        data[0]["image"]
            .as_str()
            .unwrap()
            .contains("/assets/preview.png?v=")
    );
    // A page with no video loads no script and frames nothing.
    assert!(
        !csp.contains("script-src") && !csp.contains("frame-src"),
        "{csp}"
    );
    assert!(csp.contains("img-src 'self'"), "{csp}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_how_to_is_served_with_its_steps_and_each_step_s_part_of_the_video() {
    let world = or_skip!(world());
    let (status, csp, html) = page(&world, "/guides/connect-an-ai").await;
    assert_eq!(status, 200, "{html}");
    assert!(html.contains("<li id=\"step-1\">") && html.contains("<li id=\"step-3\">"));
    assert!(
        html.contains("data-start=\"40\" data-end=\"60\" hidden"),
        "a step's button waits for the script"
    );
    // The player: a link to the video until pressed; nothing loads from YouTube before that.
    assert!(html.contains("data-youtube=\"dQw4w9WgXcQ\""));
    assert!(html.contains("href=\"https://www.youtube.com/watch?v=dQw4w9WgXcQ\""));
    assert!(!html.contains("<iframe"), "no frame until the press");
    assert!(html.contains("src=\"/assets/content.js\""));
    assert!(
        csp.contains("frame-src https://www.youtube-nocookie.com"),
        "{csp}"
    );
    assert!(csp.contains("script-src 'self'"), "{csp}");
    assert!(
        !csp.contains("youtube.com;") && !csp.contains("media-src"),
        "{csp}"
    );
    let data = json_ld(&html);
    let how = &data[0];
    assert_eq!(how["@type"], "HowTo");
    assert_eq!(how["totalTime"], "PT3M");
    let steps = how["step"].as_array().unwrap();
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0]["@type"], "HowToStep");
    assert_eq!(steps[0]["position"], 1);
    assert_eq!(steps[0]["text"], "Open Settings.", "markup dropped");
    assert!(
        steps[0]["url"]
            .as_str()
            .unwrap()
            .ends_with("/guides/connect-an-ai#step-1")
    );
    assert!(
        steps[0]["image"]
            .as_str()
            .unwrap()
            .contains("/assets/preview.png")
    );
    assert_eq!(steps[2]["video"]["@type"], "Clip");
    assert_eq!(steps[2]["video"]["startOffset"], 40);
    assert!(steps[1].get("video").is_none());
    assert_eq!(how["video"]["@type"], "VideoObject");
    assert_eq!(
        how["video"]["embedUrl"],
        "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ"
    );

    // The script loads YouTube's privacy-enhanced player, and only it.
    let (status, _, script) = page(&world, "/assets/content.js").await;
    assert_eq!(status, 200);
    assert!(script.contains("https://www.youtube-nocookie.com/embed/"));
    assert!(!script.contains("https://www.youtube.com/embed"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_video_a_changelog_entry_and_a_help_article_carry_their_own_data() {
    let world = or_skip!(world());
    let (status, _, html) = page(&world, "/videos/tour").await;
    assert_eq!(status, 200, "{html}");
    let video = &json_ld(&html)[0];
    assert_eq!(video["@type"], "VideoObject");
    assert_eq!(video["name"], "The tour");
    assert_eq!(video["uploadDate"], "2026-12-03T00:00:00Z");
    assert_eq!(video["duration"], "PT120S");
    assert!(
        video["thumbnailUrl"].as_str().is_some(),
        "Google asks for a thumbnail: {video}"
    );

    let (status, _, html) = page(&world, "/changelog/v1-2-0").await;
    assert_eq!(status, 200);
    assert!(html.contains("Version 1.2.0"));
    assert_eq!(json_ld(&html)[0]["@type"], "BlogPosting");

    let (status, _, html) = page(&world, "/help/sign-in").await;
    assert_eq!(status, 200);
    assert_eq!(json_ld(&html)[0]["@type"], "TechArticle");
    assert!(
        html.contains("<nav class=\"toc\""),
        "three headings make a contents list"
    );
    assert!(html.contains("<a href=\"#passkeys\">Passkeys</a>"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drafts_are_never_served_and_a_scheduled_item_is_served_from_its_time() {
    let world = or_skip!(world());
    for path in ["/blog/not-yet", "/blog/later"] {
        let (status, _, html) = page(&world, path).await;
        assert_eq!(status, 404, "{path}");
        assert!(!html.contains("Secret words"), "{path}");
    }
    let (status, _, _) = page(&world, "/blog/due").await;
    assert_eq!(status, 200, "scheduled for a time already past: out");
    let (status, _, index) = page(&world, "/blog").await;
    assert_eq!(status, 200);
    assert!(index.contains("/blog/hello") && index.contains("/blog/due"));
    assert!(!index.contains("/blog/not-yet") && !index.contains("/blog/later"));
    // Newest first: the post of December before the one of November.
    assert!(index.find("/blog/hello").unwrap() < index.find("/blog/due").unwrap());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_indexes_group_guides_and_help_and_a_tag_lists_what_carries_it() {
    let world = or_skip!(world());
    let (status, _, guides) = page(&world, "/guides").await;
    assert_eq!(status, 200);
    assert!(guides.contains("<h2>Getting started</h2>"), "{guides}");
    assert!(guides.contains("<h1>Guides</h1>"));
    let (status, _, help) = page(&world, "/help").await;
    assert_eq!(status, 200);
    assert!(help.contains("<h2>Accounts</h2>"));
    // The row of sections links each section that has items, and marks this one.
    assert!(
        help.contains("<a href=\"/help\" aria-current=\"page\">Help</a>"),
        "{help}"
    );
    assert!(help.contains("<a href=\"/videos\">"));

    let (status, _, tag) = page(&world, "/tags/news").await;
    assert_eq!(status, 200);
    assert!(tag.contains("/blog/hello") && tag.contains("/blog/due"));
    assert!(!tag.contains("/guides/connect-an-ai"));
    let (status, _, _) = page(&world, "/tags/nothing-has-this").await;
    assert_eq!(status, 404);
    let (status, _, _) = page(&world, "/guides/no-such-guide").await;
    assert_eq!(status, 404);
}
