use super::{access_ask, seconds};
use crate::agenticff::input::model::{AskAnswer, AskKind};

#[test]
fn a_store_time_in_seconds_or_milliseconds_is_seconds() {
    assert_eq!(seconds(1_797_000_000), Some(1_797_000_000));
    assert_eq!(seconds(1_797_000_000_123), Some(1_797_000_000));
    assert_eq!(seconds(-1), None);
}

#[test]
fn a_pending_access_request_is_an_ask_answered_on_its_page() {
    let row = serde_json::json!({
        "id": "ar_1", "principal": "Claude", "machine": "dabo", "reason": "build the site",
        "status": "pending", "created_at": 1_797_000_000_000_i64, "expires_at": 1_797_000_900_000_i64,
    });
    let ask = access_ask(&row).unwrap();
    assert_eq!(ask.id, "access:ar_1");
    assert_eq!(ask.kind, AskKind::Access);
    assert_eq!(ask.title, "Claude asks for access to dabo");
    assert_eq!(ask.detail.as_deref(), Some("build the site"));
    assert_eq!(ask.page, "/app/access/requests/ar_1");
    assert_eq!(ask.answer, AskAnswer::Page);
    assert_eq!(
        (ask.asked_at, ask.expires_at),
        (Some(1_797_000_000), Some(1_797_000_900))
    );
    assert!(access_ask(&serde_json::json!({ "machine": "dabo" })).is_none());
}
