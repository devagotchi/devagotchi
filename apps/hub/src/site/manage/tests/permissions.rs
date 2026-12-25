//! Who may see and change the site's search presence: the people who edit the site's words
//! (`content:read` sees, `content:manage` changes); a customer finds nothing, nothing changes
//! from another site; and what a page's words are held to (the limits, the site's own pictures).

use serde_json::json;

use super::{holding, meta, operator, page, post, post_from, read, refused, title, world};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_see_it_by_content_read_and_only_content_manage_changes_it() {
    let hub = or_skip!(world());
    // Read-only holds content:read and not content:manage: it sees, and changes nothing.
    let reader = holding(&hub, "reader@example.com", "read-only").await;
    for path in ["pages", "search"] {
        let (status, answer) = read(&hub, path, &reader).await;
        assert_eq!(status, 200, "{answer}");
        assert_eq!(answer["can_change"], false);
    }
    for (path, body) in [
        (
            "pages/save",
            json!({ "page": "about", "title": "By a reader", "indexed": true }),
        ),
        ("pages/restore", json!({ "page": "about" })),
        (
            "search/verification",
            json!({ "google": null, "bing": null }),
        ),
    ] {
        let answer = post(&hub, path, &reader, body).await;
        refused(&answer, 403, "not_permitted");
        assert!(
            answer.1["error"]["message"]
                .as_str()
                .unwrap()
                .contains("content:manage")
        );
    }
    assert_ne!(title(&page(&hub, "/about").await), "By a reader");

    // Billing holds neither: it is told which permission it lacks.
    let billing = holding(&hub, "billing@example.com", "billing").await;
    let answer = read(&hub, "pages", &billing).await;
    refused(&answer, 403, "not_permitted");
    assert!(
        answer.1["error"]["message"]
            .as_str()
            .unwrap()
            .contains("content:read")
    );

    // Admin holds content:manage: it changes it.
    let admin = holding(&hub, "admin@example.com", "admin").await;
    let (status, answer) = post(
        &hub,
        "pages/save",
        &admin,
        json!({ "page": "about", "title": "By an admin", "indexed": true }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(title(&page(&hub, "/about").await), "By an admin");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_customer_finds_nothing_and_another_site_changes_nothing() {
    let hub = or_skip!(world());
    let accounts = &hub.accounts;
    let customer = accounts
        .sign_up_password("customer@example.com", "a long enough password")
        .await
        .unwrap();
    let customer = format!(
        "dg_session={}",
        accounts.open_session(&customer.id, None).await.unwrap()
    );
    let answer = read(&hub, "pages", &customer).await;
    refused(&answer, 404, "not_found");
    let answer = post(
        &hub,
        "pages/save",
        &customer,
        json!({ "page": "about", "indexed": false }),
    )
    .await;
    refused(&answer, 404, "not_found");

    let operator = operator(&hub).await;
    let elsewhere = post_from(
        &hub,
        "pages/save",
        &operator,
        "https://elsewhere.example",
        json!({ "page": "about", "indexed": false }),
    )
    .await;
    assert_eq!(elsewhere.0, 403, "{}", elsewhere.1);
    assert_eq!(elsewhere.1["error"]["code"], "not_from_this_hub");
    assert_eq!(meta(&page(&hub, "/about").await, "name", "robots"), None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pages_words_are_held_to_their_limits_and_its_picture_to_the_sites_own() {
    let hub = or_skip!(world());
    let cookie = operator(&hub).await;
    let before = title(&page(&hub, "/docs").await).to_string();
    for (body, code) in [
        (
            json!({ "page": "docs", "title": "t".repeat(61), "indexed": true }),
            "title_too_long",
        ),
        (
            json!({ "page": "docs", "description": "d".repeat(161), "indexed": true }),
            "description_too_long",
        ),
        (
            json!({ "page": "docs", "image": "https://elsewhere.example/a.png", "indexed": true }),
            "unknown_picture",
        ),
        (
            json!({ "page": "docs", "image": "logo-of-someone-else.png", "indexed": true }),
            "unknown_picture",
        ),
        (
            json!({ "page": "nowhere", "indexed": true }),
            "invalid_request",
        ),
        (
            json!({ "page": "docs", "indexed": true, "robots": "all" }),
            "invalid_request",
        ),
    ] {
        let answer = post(&hub, "pages/save", &cookie, body).await;
        refused(&answer, 400, code);
    }
    assert_eq!(
        title(&page(&hub, "/docs").await),
        before,
        "nothing was changed"
    );
    // At the limits, it is kept.
    let (status, answer) = post(
        &hub,
        "pages/save",
        &cookie,
        json!({ "page": "docs", "title": "t".repeat(60), "description": "d".repeat(160), "indexed": true }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    let docs = page(&hub, "/docs").await;
    assert_eq!(title(&docs), "t".repeat(60));
    assert_eq!(
        meta(&docs, "name", "description"),
        Some("d".repeat(160).as_str())
    );
}
