//! The rules a page's words and a verification code are held to, without a store: the limits a
//! search engine shows whole, words kept as one line, and a code that is only ever the short token
//! each engine gives (a meta tag pasted whole gives its `content`; markup never passes).

use crate::site::manage::model::{DESCRIPTION_MAX, SitePage, TITLE_MAX};
use crate::site::manage::service::{Engine, code, words};

#[test]
fn words_are_one_line_empty_is_the_sites_own_and_past_the_limit_is_refused() {
    let title = |text: &str| words(Some(text), TITLE_MAX, "title_too_long", "search title");
    assert_eq!(
        title("  Run   your\nservers  ").unwrap().as_deref(),
        Some("Run your servers")
    );
    assert_eq!(title("   \n ").unwrap(), None);
    assert_eq!(words(None, TITLE_MAX, "title_too_long", "t").unwrap(), None);
    // Characters, not bytes: 60 letters with accents fit, 61 do not.
    let sixty = "é".repeat(TITLE_MAX);
    assert_eq!(title(&sixty).unwrap().as_deref(), Some(sixty.as_str()));
    let refused = title(&format!("{sixty}e")).unwrap_err();
    assert_eq!(refused.code, "title_too_long");
    assert!(refused.message.contains("61 characters") && refused.message.contains("60"));
    let long = "a".repeat(DESCRIPTION_MAX + 1);
    let refused = words(
        Some(&long),
        DESCRIPTION_MAX,
        "description_too_long",
        "description",
    )
    .unwrap_err();
    assert_eq!(refused.code, "description_too_long");
}

#[test]
fn a_verification_code_is_the_token_alone_never_markup() {
    let google = "a1B2c3D4e5F6g7H8i9J0_k-LmNoPqRsTuVwXyZ01234";
    assert_eq!(
        code(Some(google), Engine::Google).unwrap().as_deref(),
        Some(google)
    );
    // The meta tag Search Console shows, pasted whole: its code is kept, nothing else.
    let tag = format!("<meta name=\"google-site-verification\" content=\"{google}\" />");
    assert_eq!(
        code(Some(&tag), Engine::Google).unwrap().as_deref(),
        Some(google)
    );
    let bing = "0123456789abcdef0123456789ABCDEF";
    assert_eq!(
        code(Some(bing), Engine::Bing).unwrap().as_deref(),
        Some("0123456789ABCDEF0123456789ABCDEF")
    );
    let tag = format!("<meta name='msvalidate.01' content='{bing}'>");
    assert!(code(Some(&tag), Engine::Bing).unwrap().is_some());
    assert_eq!(code(Some("  "), Engine::Google).unwrap(), None);
    assert_eq!(code(None, Engine::Bing).unwrap(), None);
    for bad in [
        "short",
        "\"><script>alert(1)</script>",
        "abc def ghi jkl mno",
        "<meta name=\"x\" content=\"\"><script>",
        &"a".repeat(101),
    ] {
        let refused = code(Some(bad), Engine::Google).unwrap_err();
        assert_eq!(refused.code, "invalid_code", "{bad}");
    }
    for bad in [
        "0123456789ABCDEF",
        "0123456789ABCDEF0123456789ABCDEZ",
        google,
    ] {
        let refused = code(Some(bad), Engine::Bing).unwrap_err();
        assert_eq!(refused.code, "invalid_code", "{bad}");
        assert!(refused.message.contains("Bing Webmaster Tools"));
    }
}

#[test]
fn every_page_has_one_address_and_one_name() {
    let paths: Vec<String> = SitePage::ALL.iter().map(|page| page.path()).collect();
    assert_eq!(
        paths,
        [
            "/",
            "/about",
            "/expert",
            "/docs",
            "/support",
            "/privacy",
            "/terms",
            "/blog",
            "/guides",
            "/help",
            "/videos",
            "/changelog"
        ]
    );
    for page in SitePage::ALL {
        assert_eq!(SitePage::parse(page.as_str()), Some(page));
    }
    // The site's own pages are its six; the content's indexes and the landing page are not.
    let own: Vec<&str> = crate::site::PAGES
        .iter()
        .filter(|name| SitePage::of_site_page(name).is_some())
        .copied()
        .collect();
    assert_eq!(own, crate::site::PAGES);
    assert_eq!(SitePage::of_site_page("blog"), None);
    assert_eq!(SitePage::of_site_page("landing"), None);
}
