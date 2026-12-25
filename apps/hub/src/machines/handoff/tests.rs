//! Hand-off: which link is sent and which is refused, a hand-off kept for its account alone and
//! for its time, and the page putting the site's host first, escaped.

use devagotchi_contracts::OfferedLink;

use super::service::{HandOffs, KEPT_FOR, choose, host_of};

fn link(url: &str, code: Option<&str>, local: bool) -> OfferedLink {
    OfferedLink {
        url: url.into(),
        code: code.map(str::to_owned),
        local,
    }
}

#[test]
fn the_newest_link_is_sent_unless_another_is_named_and_a_local_one_never() {
    let links = [
        link("https://example.com/a", None, false),
        link("https://github.com/login/device", Some("ABCD-1234"), false),
        link("http://localhost:8085/callback", None, true),
    ];
    assert_eq!(
        choose(&links[..2], None).unwrap().url,
        "https://github.com/login/device"
    );
    assert_eq!(
        choose(&links, Some(0)).unwrap().url,
        "https://example.com/a"
    );
    assert_eq!(choose(&links, None).unwrap_err().code, "link_on_machine");
    assert_eq!(choose(&links, Some(7)).unwrap_err().code, "no_link");
    assert_eq!(choose(&[], None).unwrap_err().code, "no_link");
}

#[test]
fn the_host_is_the_sites_own_name() {
    assert_eq!(host_of("https://GitHub.com/login/device"), "github.com");
    assert_eq!(
        host_of("https://user:pw@evil.example:8443/x?y#z"),
        "evil.example"
    );
    assert_eq!(host_of("http://[::1]:9/x"), "::1");
}

#[test]
fn a_hand_off_is_its_accounts_alone_and_ends_after_its_time() {
    let handoffs = HandOffs::default();
    let sent = handoffs.keep(
        "acct_a",
        "server-1",
        "op-1",
        &link("https://github.com/login/device", Some("ABCD-1234"), false),
        1_000,
    );
    assert!(
        sent.id.starts_with("ho_") && sent.id.len() == 35,
        "{}",
        sent.id
    );
    assert_eq!(sent.host, "github.com");
    assert_eq!(handoffs.of(&sent.id, "acct_a", 1_001).as_ref(), Some(&sent));
    assert!(
        handoffs.of(&sent.id, "acct_b", 1_001).is_none(),
        "another account's"
    );
    assert!(handoffs.refuse(&sent.id, "acct_b", 1_001).is_none());
    assert!(handoffs.refuse(&sent.id, "acct_a", 1_002).unwrap().refused);
    assert!(handoffs.of(&sent.id, "acct_a", 1_003).unwrap().refused);
    let ended = 1_000 + KEPT_FOR.as_secs();
    assert!(
        handoffs.of(&sent.id, "acct_a", ended).is_none(),
        "past its time"
    );
}

#[test]
fn the_page_shows_the_host_first_and_escapes_what_the_output_said() {
    let handoffs = HandOffs::default();
    let sent = handoffs.keep(
        "acct_a",
        "server-1",
        "op-1",
        &link(
            "https://evil.example/\"><script>alert(1)</script>",
            Some("ABCD-1234"),
            false,
        ),
        1_000,
    );
    let page = super::web::body(&sent);
    assert!(!page.contains("<script>"), "{page}");
    let host = page.find("id=\"host\"").unwrap();
    let open = page.find("id=\"open\"").unwrap();
    let code = page.find("ABCD-1234").unwrap();
    assert!(
        host < code && code < open,
        "host, then code, then Open: {page}"
    );
    assert!(page.contains("rel=\"noopener noreferrer\""));
    let refused = handoffs.refuse(&sent.id, "acct_a", 1_001).unwrap();
    let page = super::web::body(&refused);
    assert!(
        page.contains("id=\"refused\"") && !page.contains("id=\"open\""),
        "{page}"
    );
}
