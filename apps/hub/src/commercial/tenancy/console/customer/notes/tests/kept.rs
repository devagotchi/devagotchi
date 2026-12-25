//! Notes kept on a customer's page: each with its author and its time, the newest first, shown on
//! the page; deleted by its author alone; each add and delete on the hub's chain, never with the
//! note's words. Support reads them and writes none; a customer finds nothing there.

use serde_json::json;

use crate::commercial::tenancy::console::customer::tests::{
    call, code, customer, holding, hub, page, steps,
};
use crate::commercial::tenancy::web::tests::operator::operator_cookie;

const WORDS: &str = "Called about the invoice; she pays on Friday.";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_note_is_kept_with_its_author_and_only_its_author_deletes_it() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, tenant, _) = customer(&hub, "lin@example.com").await;
    let (admin_id, _, admin) = holding(&hub, "admin@example.com", "admin").await;

    let mine = json!({ "tenant": tenant, "text": format!("  {WORDS}  ") });
    let (status, notes) = call(&hub, "/api/v1/tenancy/notes", Some(mine), &owner).await;
    assert_eq!(status, 200, "{notes}");
    assert_eq!(notes["tenant"], tenant.as_str());
    let first = &notes["notes"][0];
    assert_eq!(
        (&first["text"], &first["author_name"], &first["own"]),
        (&json!(WORDS), &json!("Jesse"), &json!(true))
    );
    assert!(first["at"].as_u64().unwrap() > 0);
    let owners = first["id"].as_str().unwrap().to_string();
    assert!(owners.starts_with("note_"), "{owners}");

    let theirs = json!({ "tenant": tenant, "text": "Asked for a second machine." });
    let (status, notes) = call(&hub, "/api/v1/tenancy/notes", Some(theirs), &admin).await;
    assert_eq!(status, 200, "{notes}");
    let listed = notes["notes"].as_array().unwrap();
    assert_eq!(listed.len(), 2);
    // Each with its author; the viewer's own marked so (two in one second keep no order).
    let by = |author: &str| listed.iter().find(|note| note["author"] == author).unwrap();
    assert_eq!(by(&admin_id)["own"], true);
    let first_by_owner = listed
        .iter()
        .find(|note| note["id"] == owners.as_str())
        .unwrap();
    assert_eq!(first_by_owner["own"], false);
    // The page lists them too.
    assert_eq!(
        page(&hub, &tenant, &owner).await["notes"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Only its author deletes a note.
    let theirs = json!({ "tenant": tenant, "note": owners });
    let refused = call(
        &hub,
        "/api/v1/tenancy/notes/delete",
        Some(theirs.clone()),
        &admin,
    )
    .await;
    assert_eq!(code(&refused), (403, "not_your_note"));
    let (status, notes) = call(
        &hub,
        "/api/v1/tenancy/notes/delete",
        Some(theirs.clone()),
        &owner,
    )
    .await;
    assert_eq!(status, 200, "{notes}");
    assert_eq!(notes["notes"].as_array().unwrap().len(), 1);
    let gone = call(&hub, "/api/v1/tenancy/notes/delete", Some(theirs), &owner).await;
    assert_eq!(code(&gone), (404, "unknown_note"));

    // Each add and delete is on the hub's chain, by who did it, never with the note's words.
    let home = hub.accounts.home_tenant().await.unwrap();
    let added = steps(&hub, &home, "tenant.note_added").await;
    assert_eq!(added.len(), 2);
    let deleted = steps(&hub, &home, "tenant.note_deleted").await;
    assert_eq!(deleted.len(), 1);
    assert_eq!(deleted[0].detail, format!("{tenant}: {owners}"));
    let every = hub.accounts.events(&home, 200).await.unwrap();
    assert!(
        every.iter().all(|step| !step.detail.contains("invoice")),
        "{every:?}"
    );
    let space = hub.accounts.events(&tenant, 200).await.unwrap();
    assert!(
        space
            .iter()
            .all(|step| !step.event.starts_with("tenant.note")),
        "the customer's own chain holds none"
    );

    // A note says something, within its length, about a customer's space.
    for text in ["   ", &"x".repeat(2001)] {
        let refused = call(
            &hub,
            "/api/v1/tenancy/notes",
            Some(json!({ "tenant": tenant, "text": text })),
            &owner,
        );
        assert_eq!(code(&refused.await), (400, "invalid_note"));
    }
    for space in [home.as_str(), "t-00000000-0000-4000-8000-000000000000"] {
        let refused = call(
            &hub,
            "/api/v1/tenancy/notes",
            Some(json!({ "tenant": space, "text": "Hello" })),
            &owner,
        );
        assert_eq!(code(&refused.await), (404, "unknown_tenant"), "{space}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn support_reads_the_notes_and_writes_none_and_a_customer_finds_nothing() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (_, tenant, customer_cookie) = customer(&hub, "lin@example.com").await;
    let note = json!({ "tenant": tenant, "text": WORDS });
    let (status, _) = call(&hub, "/api/v1/tenancy/notes", Some(note.clone()), &owner).await;
    assert_eq!(status, 200);
    let (_, _, support) = holding(&hub, "support@example.com", "support").await;
    let seen = page(&hub, &tenant, &support).await;
    assert_eq!(seen["notes"][0]["text"], WORDS);
    let id = seen["notes"][0]["id"].clone();
    for (path, body) in [
        ("/api/v1/tenancy/notes", note.clone()),
        (
            "/api/v1/tenancy/notes/delete",
            json!({ "tenant": tenant, "note": id }),
        ),
    ] {
        let refused = call(&hub, path, Some(body.clone()), &support).await;
        assert_eq!(code(&refused), (403, "not_permitted"), "{path}");
        let message = refused.1["error"]["message"].as_str().unwrap();
        assert!(message.contains("customers:manage"), "{message}");
        let refused = call(&hub, path, Some(body), &customer_cookie).await;
        assert_eq!(code(&refused), (404, "not_found"), "{path}");
    }
    assert_eq!(
        page(&hub, &tenant, &owner).await["notes"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
