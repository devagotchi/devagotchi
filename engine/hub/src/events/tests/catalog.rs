use crate::events::model::Kind;

#[test]
fn every_kind_has_one_id_and_its_words_name_the_subject() {
    for kind in Kind::ALL {
        assert_eq!(Kind::of(kind.id()), Some(kind));
        assert!(kind.id().contains('.'), "{}", kind.id());
    }
    assert_eq!(
        Kind::MachineResponded.words("dabo", None),
        "Machine dabo responded"
    );
    assert_eq!(
        Kind::MachineResponded.words("dabo", Some(" exit 0 ")),
        "Machine dabo responded: exit 0"
    );
    assert_eq!(
        Kind::MachineOffline.words("web-1", None),
        "Machine web-1 went offline"
    );
    assert_eq!(Kind::AiConnected.words("Claude", None), "Claude connected");
    assert_eq!(Kind::of("nothing.here"), None);
    assert_eq!(
        Kind::AskWaiting
            .words(&"x".repeat(900), None)
            .chars()
            .count(),
        500
    );
}
