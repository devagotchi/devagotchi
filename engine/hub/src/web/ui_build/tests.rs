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

/// A build of `ui/` as the hub reads one: a public page (`/connect`), a private one
/// (`/app/boards`), an immutable asset and the shell.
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
    assert_eq!(build.len(), 4);
    assert_eq!(build.find("/connect").unwrap().0, "/connect.html");
    assert_eq!(build.find("/connect/").unwrap().0, "/connect.html");
    assert_eq!(build.find("/app/boards").unwrap().0, "/app/boards.html");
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
    let policy = http::policy(page);
    assert!(
        policy.contains(&format!("script-src 'self' 'sha256-{expected}'")),
        "{policy}"
    );
    assert!(!policy.contains("unsafe-inline"), "{policy}");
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
