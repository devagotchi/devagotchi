//! The update gate (`updates.rs` `ask_update`): the hub sends `update` only to a machine
//! whose hello said its build, that is not on the hub's build already, from a hub that hands
//! one out with a download for its platform. Each refusal is asserted by its code, with nothing
//! sent.

use super::*;

#[tokio::test]
async fn a_link_too_old_to_say_its_build_is_never_sent_an_update() {
    let links = or_skip!(test_links()).offering(Some("main-bbbbbbb".into()));
    let (_, (_, mut frames)) = connect(&links, "gus", 1, None, false);
    let refused = links
        .request_update("gus", true, "jesse", "hub")
        .await
        .unwrap_err();
    assert_eq!(refused.code, "update_unsupported");
    assert!(
        refused.message.contains("install it once more by hand"),
        "{}",
        refused.message
    );
    assert!(frames.try_recv().is_err(), "nothing was sent");
    assert!(links.update_of("gus").is_none());
}

#[tokio::test]
async fn a_machine_on_the_hubs_build_is_already_on_it() {
    let links = or_skip!(test_links()).offering(Some("main-bbbbbbb".into()));
    let (_, (_, mut frames)) = connect(&links, "gus", 1, Some("main-bbbbbbb"), false);
    let asked = links
        .request_update("gus", false, "jesse", "hub")
        .await
        .unwrap();
    assert_eq!(asked, UpdateAsked::AlreadyOn("main-bbbbbbb".into()));
    assert!(frames.try_recv().is_err(), "nothing was sent");
    assert!(links.update_of("gus").is_none());
}

#[tokio::test]
async fn a_hub_with_no_build_to_hand_out_asks_nothing() {
    let links = or_skip!(test_links());
    let (_, (_, mut frames)) = connect(&links, "gus", 1, Some("main-aaaaaaa"), false);
    let refused = links
        .request_update("gus", false, "jesse", "hub")
        .await
        .unwrap_err();
    assert_eq!(refused.code, "no_build");
    assert!(frames.try_recv().is_err(), "nothing was sent");
}

/// A build with no download for a machine's platform (a run whose macOS builds never ran): the
/// machine is not asked, by hand or by the hourly round, and is told why; a machine on another
/// platform, or one too old to say its platform, is asked as ever.
#[tokio::test]
async fn a_mac_is_not_asked_to_update_to_a_build_with_no_mac_download() {
    let why = "this hub's build main-bbbbbbb has no macos-aarch64 download; get one from https://example.com/releases/latest";
    let links = or_skip!(test_links())
        .offering(Some("main-bbbbbbb".into()))
        .lacking([("macos-aarch64".to_string(), why.to_string())].into());
    let (_, (_, mut mac_frames)) = connect(&links, "gus", 1, Some("main-aaaaaaa"), false);
    let (_, (_, mut linux_frames)) = connect(&links, "lab", 2, Some("main-aaaaaaa"), false);
    let (_, (_, mut old_frames)) = connect(&links, "old", 3, Some("main-aaaaaaa"), false);
    {
        let mut sessions = links.sessions.lock().unwrap();
        sessions.get_mut("gus").unwrap().platform = Some("macos-aarch64".into());
        sessions.get_mut("lab").unwrap().platform = Some("linux-x86_64".into());
    }
    let refused = links
        .request_update("gus", true, "jesse", "hub")
        .await
        .unwrap_err();
    assert_eq!(refused.code, "no_build_for_machine");
    assert_eq!(refused.message, format!("gus stays on main-aaaaaaa: {why}"));
    assert!(mac_frames.try_recv().is_err(), "nothing was sent");
    assert!(links.update_of("gus").is_none());
    // The hourly round skips it and asks the others.
    links.auto_update_now().await;
    assert!(mac_frames.try_recv().is_err(), "the round asked the Mac");
    for frames in [&mut linux_frames, &mut old_frames] {
        assert!(matches!(
            frames.try_recv(),
            Ok(HubFrame::Update { ref version, force: false }) if version == "main-bbbbbbb"
        ));
    }
}

#[tokio::test]
async fn a_machine_that_said_its_build_gets_the_update_and_its_reports_are_recorded() {
    let links = or_skip!(test_links()).offering(Some("main-bbbbbbb".into()));
    let (_, (_, mut frames)) = connect(&links, "gus", 1, Some("main-aaaaaaa"), false);
    let asked = links
        .request_update("gus", true, "jesse", "hub")
        .await
        .unwrap();
    assert_eq!(asked, UpdateAsked::Sent);
    assert!(matches!(
        frames.try_recv(),
        Ok(HubFrame::Update { ref version, force: true }) if version == "main-bbbbbbb"
    ));
    assert_eq!(links.update_of("gus").unwrap().state, update::REQUESTED);
    // A state the contracts do not name is not taken.
    links.update_reported("gus", "exploding", None).await;
    assert_eq!(links.update_of("gus").unwrap().state, update::REQUESTED);
    links
        .update_reported("gus", UPDATE_FAILED, Some("no space".into()))
        .await;
    let failed = links.update_of("gus").unwrap();
    assert_eq!(
        (failed.state.as_str(), failed.detail.as_deref()),
        (UPDATE_FAILED, Some("no space"))
    );
}
