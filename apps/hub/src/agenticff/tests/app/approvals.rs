//! The person answers approvals from the app and ends what they approved ahead of time.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::{ok, read, refusal, send};
use crate::agenticff::{Actor, approval::Ask, model::approval_page};
use crate::ui::web::tests::{OWNER, world};

/// Where the asks list and a push send the person to answer one: the app's approvals screen,
/// at it (`/approvals`, the page the hub draws, stays for the hub's own phone pages).
#[test]
fn a_person_is_sent_to_the_apps_approvals_screen_at_the_approval() {
    assert_eq!(
        approval_page("estate", "esta-1f2e"),
        "/agenticff/approvals#estate-esta-1f2e"
    );
}

/// What waits for the person oldest first, with its what, why and undo; a deny, an approve that
/// also approves the step ahead of time, and ending that; deciding twice or a version it no
/// longer has, "always" for a step that cannot have it, another site and someone without the
/// board are refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_person_answers_approvals_and_ends_one_given_ahead_of_time() {
    let w = or_skip!(world());
    let board = w.hub.boards.open("estate").unwrap();
    let claude = Actor::agent("claude");
    let restart = Ask {
        title: "Restart the api on web-1",
        what: "systemctl restart api",
        why: "a new build",
        undo: "start the old build",
        kind: Some("restart"),
        target: Some("web-1"),
    };
    let (restart, _) = board.ask(&claude, &restart).unwrap();
    let deploy = board
        .request_approval(
            &claude,
            "Deploy",
            "deploy",
            "it is ready",
            "deploy the last one",
        )
        .unwrap();
    let owner = w.sign_in("tok-owner").await;
    let decide = |id: &str, version: i64, approve: bool, always: bool| json!({"project": "estate", "id": id, "approve": approve, "always": always, "version": version});

    let list = ok(read(&w, "/approvals", Some(&owner), "same-origin").await).await;
    let waiting = list["waiting"].as_array().unwrap();
    assert_eq!(
        waiting.iter().map(|a| a["id"].clone()).collect::<Vec<_>>(),
        [json!(restart.id), json!(deploy.id)],
        "the one asked longest ago first"
    );
    assert_eq!(
        (
            &waiting[0]["parts"]["what"],
            &waiting[0]["kind"],
            &waiting[0]["target"]
        ),
        (
            &json!("systemctl restart api"),
            &json!("restart"),
            &json!("web-1")
        )
    );
    assert_eq!(
        (
            &waiting[0]["can_always"],
            &waiting[1]["can_always"],
            &waiting[1]["asked_by"]
        ),
        (&json!(true), &json!(false), &json!("claude"))
    );
    assert_eq!(
        (&list["standing"], &list["suggestions"]),
        (&json!([]), &json!([]))
    );
    assert_eq!(
        (&waiting[0]["version"], &waiting[1]["version"]),
        (&json!(restart.version), &json!(deploy.version)),
        "the version an answer names"
    );

    // Refused, and nothing decided.
    refusal(
        read(&w, "/approvals", Some(&owner), "cross-site").await,
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
    )
    .await;
    refusal(
        read(&w, "/approvals", None, "same-origin").await,
        StatusCode::UNAUTHORIZED,
        "sign_in_required",
    )
    .await;
    refusal(
        send(
            &w,
            "/approvals/decide",
            &owner,
            "https://elsewhere.example",
            decide(&deploy.id, deploy.version, true, false),
        )
        .await,
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
    )
    .await;
    refusal(
        send(
            &w,
            "/approvals/decide",
            &owner,
            &w.url,
            decide(&deploy.id, deploy.version, true, true),
        )
        .await,
        StatusCode::CONFLICT,
        "cannot_always",
    )
    .await;
    refusal(
        send(
            &w,
            "/approvals/decide",
            &owner,
            &w.url,
            decide(&deploy.id, deploy.version, false, true),
        )
        .await,
        StatusCode::BAD_REQUEST,
        "invalid_request",
    )
    .await;
    refusal(
        send(
            &w,
            "/approvals/decide",
            &owner,
            &w.url,
            decide("estate-nope", 1, true, false),
        )
        .await,
        StatusCode::NOT_FOUND,
        "unknown_ticket",
    )
    .await;
    let other = w.sign_in("tok-other").await;
    assert_eq!(
        ok(read(&w, "/approvals", Some(&other), "same-origin").await).await["waiting"],
        json!([]),
        "nothing waits for someone without the board"
    );
    refusal(
        send(
            &w,
            "/approvals/decide",
            &other,
            &w.url,
            decide(&deploy.id, deploy.version, true, false),
        )
        .await,
        StatusCode::NOT_FOUND,
        "unknown_board",
    )
    .await;
    // An answer to a version it no longer has: the person sees it again first.
    refusal(
        send(
            &w,
            "/approvals/decide",
            &owner,
            &w.url,
            decide(&deploy.id, deploy.version + 1, true, false),
        )
        .await,
        StatusCode::CONFLICT,
        "version_conflict",
    )
    .await;
    assert_eq!(board.approval_status(&deploy.id).unwrap().status, "pending");

    // Denied; deciding it again is refused.
    let after = ok(send(
        &w,
        "/approvals/decide",
        &owner,
        &w.url,
        decide(&deploy.id, deploy.version, false, false),
    )
    .await)
    .await;
    assert_eq!(after["waiting"].as_array().unwrap().len(), 1);
    let denied = board.approval_status(&deploy.id).unwrap();
    assert_eq!(
        (denied.status.as_str(), denied.decided_by.as_deref()),
        ("denied", Some(OWNER))
    );
    refusal(
        send(
            &w,
            "/approvals/decide",
            &owner,
            &w.url,
            decide(&deploy.id, deploy.version, true, false),
        )
        .await,
        StatusCode::CONFLICT,
        "already_decided",
    )
    .await;

    // Approved, and this exact restart on web-1 approved ahead of time with it.
    let after = ok(send(
        &w,
        "/approvals/decide",
        &owner,
        &w.url,
        decide(&restart.id, restart.version, true, true),
    )
    .await)
    .await;
    assert_eq!(after["waiting"], json!([]));
    let standing = &after["standing"][0];
    assert_eq!(
        (
            &standing["project"],
            &standing["kind"],
            &standing["target"],
            &standing["what"],
            &standing["granted_by"]
        ),
        (
            &json!("estate"),
            &json!("restart"),
            &json!("web-1"),
            &json!("systemctl restart api"),
            &json!(OWNER)
        )
    );
    assert!(standing["expires_at"].as_i64().unwrap() > standing["granted_at"].as_i64().unwrap());
    assert_eq!(
        board.approval_status(&restart.id).unwrap().status,
        "approved"
    );

    // Ending it: from this hub only, by its id; once ended it is gone.
    let revoke = |id: &Value| json!({"project": "estate", "id": id});
    refusal(
        send(
            &w,
            "/approvals/standing/revoke",
            &owner,
            "https://elsewhere.example",
            revoke(&standing["id"]),
        )
        .await,
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
    )
    .await;
    refusal(
        send(
            &w,
            "/approvals/standing/revoke",
            &other,
            &w.url,
            revoke(&standing["id"]),
        )
        .await,
        StatusCode::NOT_FOUND,
        "unknown_board",
    )
    .await;
    let after = ok(send(
        &w,
        "/approvals/standing/revoke",
        &owner,
        &w.url,
        revoke(&standing["id"]),
    )
    .await)
    .await;
    assert_eq!(after["standing"], json!([]));
    refusal(
        send(
            &w,
            "/approvals/standing/revoke",
            &owner,
            &w.url,
            revoke(&standing["id"]),
        )
        .await,
        StatusCode::NOT_FOUND,
        "unknown_standing",
    )
    .await;
}
