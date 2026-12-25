use std::sync::Arc;

use super::*;

/// The fixture's service worker, as the build carries one (`apps/web/src/service-worker/`).
pub(crate) const WORKER_MARK: &str = "// the app's service worker, from the build";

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

/// A build of `apps/web/` as the hub reads one: a public page (`/connect`), six private ones
/// (`/app/boards`, `/account/move-guest`, the approval screen `/oauth/authorize`, the home
/// dashboard `/home`, Cloud Admin `/cloud` and finishing an account `/welcome`), an immutable
/// asset, the service worker and the shell.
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
    write("home.html", &page("Home", ""));
    write("cloud.html", &page("Cloud Admin", ""));
    write("welcome.html", &page("Finish your account", ""));
    write("signup.html", &page("Make your account", ""));
    write("oauth/authorize.html", &page("Connect an app", ""));
    write(
        "account/move-guest.html",
        &page("Move your guest account into yours", ""),
    );
    write("_app/immutable/entry/start.js", "export {};");
    write("service-worker.js", WORKER_MARK);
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
    assert_eq!(build.len(), 11);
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
    // A page for everyone may be kept by the app's worker; the approval screen, answered for
    // one request and leading on to its client, never is.
    assert_eq!(http::cache(None), "no-cache");
    assert_eq!(http::cache(Some("http://127.0.0.1:9")), "no-store");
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
fn the_environment_then_the_config_then_the_build_in_the_binary() {
    assert_eq!(
        choose(Some("/c".into()), Some("/e".into())).as_deref(),
        Some("/e")
    );
    assert_eq!(
        choose(Some("/c".into()), Some("  ".into())).as_deref(),
        Some("/c")
    );
    // Neither: the build embedded in the binary, when it has one (`load`).
    assert_eq!(choose(None, None), None);
    let missing = tempfile::tempdir().unwrap();
    let fallen_back = load(Some(&missing.path().display().to_string()));
    assert_eq!(
        fallen_back.is_some(),
        UiBuild::embedded().unwrap().is_some(),
        "a directory that is not a build falls back to the embedded one"
    );
}

/// A build as `build.rs` embeds it: its files by served path, held to what a directory is.
#[test]
fn an_embedded_build_serves_its_pages_and_refuses_what_a_directory_would() {
    let shell = b"<!doctype html>".as_slice();
    let page = format!("<title>Connect an app</title><script>{START}</script>");
    let table: [(&str, &[u8]); 3] = [
        ("/shell.html", shell),
        ("/oauth/authorize.html", page.as_bytes()),
        ("/_app/immutable/entry/start.js", b"export {};"),
    ];
    let build = UiBuild::from_table(&table).unwrap();
    let (key, approval) = build.find("/oauth/authorize").unwrap();
    assert_eq!(key, "/oauth/authorize.html");
    assert_eq!(approval.content_type, "text/html; charset=utf-8");
    assert_eq!(
        approval.script_hashes.len(),
        1,
        "its start-up script is hashed for its CSP"
    );
    for odd in [
        &[("/shell.html", shell), ("/.env", b"SECRET=1".as_slice())][..],
        &[("/connect.html", shell)][..],
        &[("relative.html", shell), ("/shell.html", shell)][..],
    ] {
        assert_eq!(
            UiBuild::from_table(odd).err().unwrap().code,
            "invalid_ui_build"
        );
    }
}

/// When the hub crate was built with `DEVAGOTCHI_UI_EMBED` (the release, the image, CI's e2e),
/// what it carries is a whole build: the approval screen and `/connect` among it.
#[test]
fn the_embedded_build_when_there_is_one_holds_the_approval_screen() {
    match UiBuild::embedded().unwrap() {
        Some(build) => {
            assert!(build.find("/oauth/authorize").is_some());
            assert!(build.find("/connect").is_some());
        }
        None => eprintln!("SKIPPED: this build embeds no UI (DEVAGOTCHI_UI_EMBED unset)"),
    }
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
        crate::commercial::tenancy::address::model::ADDRESS_PATH,
        crate::ops::model::TOKENS_PATH,
        crate::identity::model::APPS_PATH,
        "/machines/add",
        crate::connections::model::ADD_PATH,
        crate::agenticff::input::model::PAGE_PATH,
        "/oauth/authorize",
        "/agenticff",
        crate::agenticff::model::APPROVALS_PATH,
    ] {
        assert!(http::private(path), "{path}");
    }
    for path in [
        "/connect",
        "/docs",
        "/accounts",
        "/application",
        "/apps-guide",
        "/inputs",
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
    // The same for everyone, so the app's worker may keep it for offline.
    let answer = hub
        .http
        .get(format!("{}{path}", hub.url))
        .send()
        .await
        .unwrap();
    assert_eq!(answer.headers()["cache-control"], "no-cache");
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

#[test]
fn a_person_signed_in_lands_on_their_home_when_the_build_has_it_else_their_account() {
    let shell = format!("/{}", super::SHELL);
    let page: &[u8] = b"<!doctype html><html><head></head><body></body></html>";
    let with_home = UiBuild::from_table(&[(shell.as_str(), page), ("/home.html", page)]).unwrap();
    let without = UiBuild::from_table(&[(shell.as_str(), page)]).unwrap();
    assert_eq!(super::landing_in(Some(&with_home)), "/home");
    assert_eq!(super::landing_in(Some(&without)), "/account");
    assert_eq!(super::landing_in(None), "/account");
}
