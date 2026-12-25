//! What search engines read of the site: the verification codes as the landing page's meta tags
//! (and nowhere else), a code that is not one refused with nothing changed, the robots rules as
//! served, and each page's structured data checked as the hub writes it.

use serde_json::json;

use super::{SITE, chain, meta, operator, page, post, read, refused, world};

const GOOGLE: &str = "a1B2c3D4e5F6g7H8i9J0_k-LmNoPqRsTuVwXyZ01234";
const BING: &str = "0123456789ABCDEF0123456789ABCDEF";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_verification_codes_are_the_landing_pages_meta_tags_and_nowhere_else() {
    let hub = or_skip!(world());
    let cookie = operator(&hub).await;
    let landing = page(&hub, "/").await;
    assert_eq!(meta(&landing, "name", "google-site-verification"), None);

    let (status, changed) = post(
        &hub,
        "search/verification",
        &cookie,
        json!({
            "google": format!("<meta name=\"google-site-verification\" content=\"{GOOGLE}\" />"),
            "bing": BING.to_ascii_lowercase()
        }),
    )
    .await;
    assert_eq!(status, 200, "{changed}");
    assert_eq!(changed["answer"]["verification"]["google"], GOOGLE);
    assert_eq!(changed["answer"]["verification"]["bing"], BING);
    let landing = page(&hub, "/").await;
    assert_eq!(
        meta(&landing, "name", "google-site-verification"),
        Some(GOOGLE)
    );
    assert_eq!(meta(&landing, "name", "msvalidate.01"), Some(BING));
    for path in ["/about", "/docs", "/blog", "/privacy"] {
        let html = page(&hub, path).await;
        assert_eq!(
            meta(&html, "name", "google-site-verification"),
            None,
            "{path}"
        );
        assert_eq!(meta(&html, "name", "msvalidate.01"), None, "{path}");
    }

    // Markup is never a code: refused, and the codes stay as they were.
    let bad = post(
        &hub,
        "search/verification",
        &cookie,
        json!({ "google": "\"><script>alert(1)</script>", "bing": BING }),
    )
    .await;
    refused(&bad, 400, "invalid_code");
    let landing = page(&hub, "/").await;
    assert_eq!(
        meta(&landing, "name", "google-site-verification"),
        Some(GOOGLE)
    );
    assert!(!landing.contains("alert(1)"));

    // A code left empty is removed.
    let (status, changed) = post(
        &hub,
        "search/verification",
        &cookie,
        json!({ "google": "", "bing": BING }),
    )
    .await;
    assert_eq!(status, 200, "{changed}");
    assert!(changed["answer"]["verification"]["google"].is_null());
    let landing = page(&hub, "/").await;
    assert_eq!(meta(&landing, "name", "google-site-verification"), None);
    assert_eq!(meta(&landing, "name", "msvalidate.01"), Some(BING));
    let events = chain(&hub).await;
    assert!(
        events
            .iter()
            .any(|(event, detail)| event == "site.verification_changed"
                && detail.contains("the Bing Webmaster Tools code set")
                && !detail.contains(BING)),
        "{events:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_shows_the_robots_rules_and_each_pages_structured_data_as_served() {
    let hub = or_skip!(world());
    let cookie = operator(&hub).await;
    let (status, search) = read(&hub, "search", &cookie).await;
    assert_eq!(status, 200, "{search}");
    assert_eq!(search["sitemap_url"], format!("{SITE}/sitemap.xml"));
    assert_eq!(search["robots_url"], format!("{SITE}/robots.txt"));
    let robots = search["robots"].as_str().unwrap();
    assert!(
        robots.contains("User-agent: *") && robots.contains("Disallow: /cloud"),
        "{robots}"
    );
    assert!(
        robots.contains(&format!("Sitemap: {SITE}/sitemap.xml")),
        "{robots}"
    );
    assert_eq!(search["can_change"], true);

    let checks = search["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 12, "every public page: {search}");
    let landing = &checks[0];
    assert_eq!(landing["page"], "landing");
    assert_eq!(landing["passed"], true, "{landing}");
    let kinds: Vec<&str> = landing["found"]
        .as_array()
        .unwrap()
        .iter()
        .map(|data| data["kind"].as_str().unwrap())
        .collect();
    for kind in ["SoftwareApplication", "WebSite", "Organization"] {
        assert!(kinds.contains(&kind), "{kinds:?}");
    }
    assert!(landing["absent"].as_array().unwrap().is_empty());
    // A page that writes none has nothing missing.
    let about = checks
        .iter()
        .find(|check| check["page"] == "about")
        .unwrap();
    assert!(about["found"].as_array().unwrap().is_empty());
    assert_eq!(about["passed"], true);
}
