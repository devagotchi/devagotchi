//! The PDF tools' refusals: each carries its next step. Through a hub with its own accounts
//! they are admitted as files are (pattern D10): `agenticff/http/tests/access_documents.rs`.

use devagotchi_contracts::{BridgeError, REFUSAL_RENDER_TIMEOUT};
use rmcp::Json;

use super::mcp::refused;

#[test]
fn every_refusal_says_what_to_do_next() {
    // The family's own codes keep the contracts' next step.
    let Json(timeout) = refused(Json(BridgeError::new(REFUSAL_RENDER_TIMEOUT, "late")));
    assert_eq!(timeout.code, REFUSAL_RENDER_TIMEOUT);
    assert!(
        timeout.next.as_deref().unwrap().contains("deadline_ms"),
        "{timeout:?}"
    );
    // A refusal keeps its code and words.
    let Json(denied) = refused(Json(BridgeError::new("not_granted", "no")));
    assert_eq!(denied.code, "not_granted");
    assert_eq!(denied.message, "no");
    // A code nobody names a step for stays without one.
    let Json(other) = refused(Json(BridgeError::new("broker_offline", "gone")));
    assert_eq!(other.next, None);
}
