//! The About and Talk to an expert pages (POA&M 317), and the way to them: the site's header in
//! every page's bar for someone signed out (its links, Sign in, and the sign-up button in the
//! words of who may sign up), the landing's hero with Start for free and Talk to an expert side by
//! side, and its footer. A hub that takes no requests sends its visitors on to the site's experts.

use reqwest::{StatusCode, header};

use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};
use crate::identity::web::tests::passkeys::{world, world_with_site};
use crate::site::tests::neutral_dir;

async fn hosted() -> Option<Hosted> {
    hosted_with(None, |_, _| serde_json::json!({})).await
}

/// The part of `html` from `from` to the next `to`.
fn between<'a>(html: &'a str, from: &str, to: &str) -> &'a str {
    let start = html
        .find(from)
        .unwrap_or_else(|| panic!("{from} in {html}"));
    let rest = &html[start..];
    &rest[..rest.find(to).unwrap_or(rest.len())]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_about_page_says_what_the_product_does_and_leads_on() {
    let hub = or_skip!(hosted());
    let response = hub.get("/about", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()[header::CONTENT_SECURITY_POLICY]
            .to_str()
            .unwrap()
            .starts_with("default-src 'none'"),
        "the plain pages' policy"
    );
    let page = response.text().await.unwrap();
    assert!(page.contains("<h1>About Devagotchi</h1>"), "{page}");
    assert!(page.contains("<title>About Devagotchi · Devagotchi</title>"));
    assert!(page.contains("What it does today"));
    assert!(page.contains("AngryVibes LLC"), "who runs it");
    assert!(!page.contains("<script"), "no script");
    // It leads to a person, and its footer to every other page.
    assert!(
        page.contains("<a href=\"/expert\">talk to an expert</a>"),
        "{page}"
    );
    let footer = between(&page, "<p class=\"meta\">Last updated", "</p>");
    for link in [
        "/about", "/expert", "/docs", "/privacy", "/terms", "/support",
    ] {
        assert!(
            footer.contains(&format!("href=\"{link}\"")),
            "{link}: {footer}"
        );
    }
    // Search engines find both pages.
    let sitemap = hub.get("/sitemap.xml", None).await.text().await.unwrap();
    for page in ["/about<", "/expert<"] {
        assert!(sitemap.contains(page), "{page}: {sitemap}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_landing_offers_start_for_free_and_talk_to_an_expert_side_by_side() {
    let hub = or_skip!(hosted());
    hub.sign_up("open").await;
    let (_, home) = Hosted::text(hub.get("/", None).await).await;
    // The header: the site's links, Sign in, and Start for free beside it.
    let bar = between(&home, "<header class=\"bar\">", "</header>");
    assert!(
        bar.contains("<a class=\"bar-link\" href=\"/about\">About</a>"),
        "{bar}"
    );
    assert!(
        bar.contains("<a class=\"bar-link\" href=\"/expert\">Talk to an expert</a>"),
        "{bar}"
    );
    assert!(
        bar.contains("<a class=\"button\" href=\"/auth/login?return_to=%2F\">Sign in</a>"),
        "{bar}"
    );
    assert!(
        bar.contains("<a class=\"button primary\" href=\"/auth/login?tab=up\">Start for free</a>"),
        "{bar}"
    );
    // The hero: Start for free, then Talk to an expert.
    let cta = between(&home, "<p class=\"cta\">", "</p>");
    let free = cta.find(">Start for free</a>").expect(cta);
    let expert = cta
        .find("href=\"/expert\">Talk to an expert</a>")
        .expect(cta);
    assert!(free < expert, "{cta}");
    // The footer: About, Talk to an expert, the blog and the changelog beside the legal pages.
    let footer = between(&home, "<footer class=\"foot\">", "</footer>");
    for link in [
        "/about",
        "/expert",
        "/blog",
        "/changelog",
        "/docs",
        "/privacy",
        "/terms",
        "/support",
    ] {
        assert!(
            footer.contains(&format!("href=\"{link}\"")),
            "{link}: {footer}"
        );
    }
    // Every public page carries the header, signed out.
    let (_, docs) = Hosted::text(hub.get("/docs", None).await).await;
    assert!(docs.contains(">Start for free</a>"), "{docs}");

    // Where only an invite lets anyone in, the button says so; where nobody may, there is none.
    hub.sign_up("invite_only").await;
    let (_, home) = Hosted::text(hub.get("/about", None).await).await;
    let bar = between(&home, "<header class=\"bar\">", "</header>");
    assert!(
        bar.contains("href=\"/auth/login?tab=up\">Have an invite?</a>"),
        "{bar}"
    );
    hub.sign_up("nobody").await;
    let (_, home) = Hosted::text(hub.get("/about", None).await).await;
    let bar = between(&home, "<header class=\"bar\">", "</header>");
    assert!(!bar.contains("tab=up"), "{bar}");
    assert!(
        bar.contains("<a class=\"button primary\" href=\"/auth/login"),
        "{bar}"
    );
    assert!(
        bar.contains("href=\"/expert\">Talk to an expert</a>"),
        "{bar}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_expert_page_speaks_plainly_and_names_its_choices() {
    let hub = or_skip!(hosted());
    let response = hub.get("/expert?kind=managed", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let page = response.text().await.unwrap();
    assert!(
        page.contains("<title>Talk to an expert · Devagotchi</title>"),
        "{page}"
    );
    assert!(
        page.contains("You do not need any technical words."),
        "{page}"
    );
    // The kinds of help, each a choice with what it means; the one the address names is chosen.
    for label in [
        "Getting set up",
        "A hub we run for you",
        "Help with your own server",
        "Just a question",
    ] {
        assert!(page.contains(label), "{label}");
    }
    assert!(
        page.contains("value=\"managed\" required checked"),
        "{page}"
    );
    assert!(!page.contains("value=\"setup\" required checked"));
    // Every field labelled; the optional ones say so; the one people never see is hidden.
    for id in ["name", "email", "message", "company", "builds"] {
        assert!(
            page.contains(&format!("<label for=\"expert-{id}\">")),
            "{id}"
        );
    }
    assert!(page.contains("Company or project <span class=\"optional\">(optional)</span>"));
    assert!(page.contains("class=\"expert-trap\" aria-hidden=\"true\""));
    assert!(page.contains("tabindex=\"-1\""));
    assert!(
        page.contains("<a href=\"/privacy\">How we keep them</a>"),
        "{page}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hub_that_takes_no_requests_sends_its_visitors_to_the_sites_experts() {
    // A one-owner hub with the built-in site: its staff are not the site's, so the site's page.
    let one = or_skip!(world());
    let response = one.get("/expert", None).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        response.headers()[header::LOCATION],
        "https://devagotchi.com/expert"
    );
    let posted = one
        .http
        .post(format!("{}/expert", one.url))
        .header(header::ORIGIN, &one.url)
        .form(&[("kind", "setup")])
        .send()
        .await
        .unwrap();
    assert_eq!(
        posted.status(),
        StatusCode::SEE_OTHER,
        "nothing is kept here"
    );
    // A site that names no experts has no such page; its About page is the built-in one, in its
    // own name.
    let neutral = or_skip!(world_with_site(&neutral_dir()));
    assert_eq!(
        neutral.get("/expert", None).await.status(),
        StatusCode::NOT_FOUND
    );
    let about = neutral.get("/about", None).await.text().await.unwrap();
    assert!(about.contains("<h1>About Lumen Relay</h1>"), "{about}");
    crate::site::tests::assert_no_brand("/about", &about);
}
