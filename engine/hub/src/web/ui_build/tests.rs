use std::sync::Arc;

use super::*;

/// The inline start-up script the fixture's pages carry, as SvelteKit writes one.
pub(crate) const START: &str =
    "\n\t\t\t\t__sveltekit_x = { base: new URL(\".\", location).pathname.slice(0, -1) };\n\t\t\t";

fn page(title: &str, description: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">{HEAD_MARKER}\
<title>{title}</title><meta name=\"description\" content=\"{description}\"/>\
<link href=\"./_app/immutable/entry/start.js\" rel=\"modulepreload\"></head>\
<body><div class=\"app\"><h1>{title}</h1><script>{START}</script></div></body></html>"
    )
}

/// A build of `ui/` as the hub reads one: a public page (`/connect`), three private ones
/// (`/app/boards`, `/account/move-guest`, the approval screen `/oauth/authorize`), an
/// immutable asset and the shell.
pub(crate) fn lay_down() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| {
        let path = dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(SHELL, &page("Devagotchi", ""));
    write(
        "connect.html",
        &page(
            "Connect your AI to your own servers",
            "One address &amp; every client.",
        ),
    );
    write("app/boards.html", &page("Boards", ""));
    write("oauth/authorize.html", &page("Connect an app", ""));
    write(
        "account/move-guest.html",
        &page("Move your guest account into yours", ""),
    );
    write("_app/immutable/entry/start.js", "export {};");
    dir
}

/// The fixture's build, opened, for the hub tests that serve UI pages.
pub(crate) fn fixture() -> Arc<UiBuild> {
    let dir = lay_down();
    let build = UiBuild::open(dir.path()).unwrap();
    Arc::new(build)
}

#[test]
fn it_finds_a_page_by_its_route_and_an_asset_by_its_path_and_nothing_else() {
    let dir = lay_down();
    let build = UiBuild::open(dir.path()).unwrap();
    assert_eq!(build.len(), 6);
    assert_eq!(build.find("/connect").unwrap().0, "/connect.html");
    assert_eq!(build.find("/connect/").unwrap().0, "/connect.html");
    assert_eq!(build.find("/app/boards").unwrap().0, "/app/boards.html");
    assert_eq!(
        build.find("/account/move-guest").unwrap().0,
        "/account/move-guest.html"
    );
    let (key, asset) = build.find("/_app/immutable/entry/start.js").unwrap();
    assert_eq!(key, "/_app/immutable/entry/start.js");
    assert_eq!(asset.content_type, "text/javascript; charset=utf-8");
    for path in [
        "/",
        "/nowhere",
        "/../connect",
        "/.hidden",
        "connect",
        "/connect%2Ehtml",
    ] {
        assert!(build.find(path).is_none(), "{path}");
    }
}

#[test]
fn each_page_s_inline_script_is_hashed_for_its_policy_and_a_linked_one_is_not() {
    let html = format!(
        "<script src=\"/a.js\"></script><script type=\"application/ld+json\">{{\"@type\":\"Thing\"}}</script><script>{START}</script>"
    );
    let hashes = inline_script_hashes(&html);
    let expected =
        base64::engine::general_purpose::STANDARD.encode(Sha256::digest(START.as_bytes()));
    assert_eq!(hashes, [format!("'sha256-{expected}'")]);
    let build = fixture();
    let (_, page) = build.find("/connect").unwrap();
    let policy = http::policy(page, None);
    assert!(
        policy.contains(&format!("script-src 'self' 'sha256-{expected}'")),
        "{policy}"
    );
    assert!(!policy.contains("unsafe-inline"), "{policy}");
    assert!(policy.contains("form-action 'self';"), "{policy}");
    let leading = http::policy(page, Some("http://127.0.0.1:9"));
    assert!(
        leading.contains("form-action 'self' http://127.0.0.1:9;"),
        "{leading}"
    );
}

#[test]
fn a_directory_that_is_not_a_build_or_has_an_odd_name_is_refused() {
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(
        UiBuild::open(empty.path()).err().unwrap().code,
        "invalid_ui_build"
    );
    let odd = lay_down();
    std::fs::write(odd.path().join(".env"), "SECRET=1").unwrap();
    assert!(UiBuild::open(odd.path()).is_err());
}

#[test]
fn the_environment_then_the_config_then_the_image_s_own_build() {
    let image = lay_down();
    let built = Some(image.path());
    assert_eq!(
        choose(Some("/c".into()), Some("/e".into()), built).as_deref(),
        Some("/e")
    );
    assert_eq!(
        choose(Some("/c".into()), Some("  ".into()), built).as_deref(),
        Some("/c")
    );
    assert_eq!(
        choose(None, None, built),
        Some(image.path().display().to_string())
    );
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(choose(None, None, Some(empty.path())), None);
}

#[test]
fn a_page_s_own_description_is_read_whichever_way_its_tag_closes() {
    for html in [
        "<head><meta name=\"description\" content=\"One &amp; all.\"/><title>T</title>",
        "<head><meta name=\"description\" content=\"One &amp; all.\"><title>T</title>",
    ] {
        let (text, start, end) = http::description_tag(html).unwrap();
        assert_eq!(text, "One & all.");
        assert_eq!(&html[end..], "<title>T</title>", "{html}");
        assert_eq!(&html[..start], "<head>");
    }
}

#[test]
fn the_app_s_pages_and_the_account_s_own_screens_are_private_and_the_public_ones_are_not() {
    // The move screen (`identity::model::MOVE_GUEST_PATH`) is one of the account's own: served
    // with noindex and no discovery head, never as a public page with a canonical address.
    for path in [
        "/app/boards",
        crate::identity::model::MOVE_GUEST_PATH,
        "/account/move-guest/",
        crate::ops::model::TOKENS_PATH,
        crate::identity::model::APPS_PATH,
        "/machines/add",
        "/oauth/authorize",
    ] {
        assert!(http::private(path), "{path}");
    }
    for path in [
        "/connect",
        "/docs",
        "/accounts",
        "/application",
        "/apps-guide",
    ] {
        assert!(!http::private(path), "{path}");
    }
}

#[tokio::test]
async fn the_hub_serves_the_move_screen_with_noindex_and_no_discovery_head() {
    use crate::site::web::tests::discovery::{get, hosted};
    let hub = or_skip!(hosted());
    let path = crate::identity::model::MOVE_GUEST_PATH;
    let (status, kind, html) = get(&hub, path).await;
    assert_eq!((status, kind.as_str()), (200, "text/html; charset=utf-8"));
    let head = html.split("</head>").next().unwrap();
    assert!(
        head.contains("<meta name=\"robots\" content=\"noindex\">"),
        "{head}"
    );
    // No canonical address, no cards, and the page's own title as it is.
    assert!(!head.contains("rel=\"canonical\""), "{head}");
    assert!(!head.contains("og:url"), "{head}");
    assert!(
        head.contains("<title>Move your guest account into yours</title>"),
        "{head}"
    );
}
