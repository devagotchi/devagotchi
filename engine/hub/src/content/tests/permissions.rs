//! Who may see and change the site's content: its operator; staff by their roles' permissions
//! (`content:read` sees, `content:manage` changes); a customer finds nothing, a signed-out browser
//! is asked to sign in, and nothing changes from another site.

use serde_json::json;

use super::{holding, list, new_post, operator, post, post_from, refused, world};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_see_the_content_by_their_roles_and_only_content_manage_changes_it() {
    let world = or_skip!(world());
    // Read-only holds content:read and not content:manage: it sees, drafts too, and changes nothing.
    let (_, reader) = holding(&world, "reader@example.com", "read-only").await;
    let (status, answer) = list(&world, Some(&reader)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["can_change"], false);
    assert!(
        answer["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["status"] == "draft")
    );
    for (path, body) in [
        ("save", json!({ "item": new_post("by-reader") })),
        ("publish", json!({ "section": "blog", "slug": "not-yet" })),
        ("delete", json!({ "section": "blog", "slug": "hello" })),
    ] {
        let answer = post(&world, path, &reader, body).await;
        refused(&answer, 403, "not_permitted");
        assert!(
            answer.1["error"]["message"]
                .as_str()
                .unwrap()
                .contains("content:manage")
        );
    }

    // Billing holds neither: it is told which permission it lacks.
    let (_, billing) = holding(&world, "billing@example.com", "billing").await;
    let (status, answer) = list(&world, Some(&billing)).await;
    assert_eq!(status, 403, "{answer}");
    assert!(
        answer["error"]["message"]
            .as_str()
            .unwrap()
            .contains("content:read")
    );

    // Admin holds content:manage: it changes it.
    let (_, admin) = holding(&world, "admin@example.com", "admin").await;
    let (_, answer) = list(&world, Some(&admin)).await;
    assert_eq!(answer["can_change"], true, "{answer}");
    let (status, answer) = post(
        &world,
        "save",
        &admin,
        json!({ "item": new_post("by-admin") }),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_customer_finds_nothing_a_stranger_is_asked_to_sign_in_and_another_site_changes_nothing()
{
    let world = or_skip!(world());
    let accounts = &world.hub.accounts;
    let customer = accounts
        .sign_up_password("customer@example.com", "a long enough password")
        .await
        .unwrap();
    let customer = format!(
        "dg_session={}",
        accounts.open_session(&customer.id, None).await.unwrap()
    );
    let (status, answer) = list(&world, Some(&customer)).await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["error"]["code"], "not_found");
    let (status, _) = post(
        &world,
        "save",
        &customer,
        json!({ "item": new_post("by-customer") }),
    )
    .await;
    assert_eq!(status, 404);

    let (status, answer) = list(&world, None).await;
    assert_eq!(status, 401, "{answer}");
    assert_eq!(answer["error"]["code"], "sign_in_required");

    let (_, operator) = operator(&world).await;
    let elsewhere = post_from(
        &world,
        "save",
        &operator,
        "https://elsewhere.example",
        json!({ "item": new_post("from-elsewhere") }),
    )
    .await;
    refused(&elsewhere, 403, "not_from_this_hub");
    let (_, answer) = list(&world, Some(&operator)).await;
    assert!(
        !answer["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["item"]["slug"] == "from-elsewhere"),
        "nothing was changed"
    );
}
