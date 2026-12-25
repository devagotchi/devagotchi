//! The account page (`account.rs`): what it shows, every name from a sign-in escaped.

use crate::identity::web::account::{Viewer, page};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn names_from_nomen_are_escaped_on_the_page() {
    let response = page(
        &Viewer {
            subject: "owner",
            name: Some("<img src=x onerror=alert(1)>"),
            owner: false,
            hub_account: false,
            unsecured_until: None,
            events: &[],
            ways: "",
            linked: &[],
            access: None,
            plan: None,
            operator: false,
            passkeys: "",
            adding: false,
        },
        &[],
    );
    let body = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let html = String::from_utf8(body.to_vec()).unwrap();
    assert!(
        html.contains("&lt;img src=x onerror=alert(1)&gt;") && !html.contains("<img"),
        "{html}"
    );
    assert!(html.contains("No machines yet"));
}
