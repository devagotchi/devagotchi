//! A person's note and changes to a ticket from the app, and what is refused.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::{ok, read, refusal, send, ticket};
use crate::agenticff::Actor;
use crate::ui::web::tests::{OWNER, world};

/// A note for an agent, a close with its undo, taking it on and letting it go, opening it again;
/// a change from another site, a stale version, a held ticket and someone without the board are
/// refused and change nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_person_notes_closes_undoes_and_reopens_a_ticket_from_the_app() {
    let w = or_skip!(world());
    let board = w.hub.boards.open("estate").unwrap();
    let claude = Actor::agent("claude");
    let id = board
        .create(&claude, ticket("Check the backups", 1, &[]))
        .unwrap()
        .id;
    let owner = w.sign_in("tok-owner").await;
    let at = format!("/boards/estate/tickets/{id}");
    let note = |kind: &str, body: &str| json!({"project": "estate", "id": id, "kind": kind, "body": body, "to": "claude"});
    let to = |to: &str, version: &Value| json!({"project": "estate", "id": id, "to": to, "version": version});

    // A question for claude, which reaches its inbox.
    let story = ok(send(
        &w,
        &format!("{at}/note"),
        &owner,
        &w.url,
        note("question", "Which night?"),
    )
    .await)
    .await;
    assert_eq!(
        story["notes"][0],
        json!({"seq": story["notes"][0]["seq"], "author": OWNER, "kind": "question",
               "body": "Which night?", "to": "claude", "at": story["notes"][0]["at"]})
    );
    assert_eq!(
        story["you"], story["notes"][0]["author"],
        "the person's own note reads as theirs"
    );
    for (body, code) in [
        (note("gossip", "x"), "invalid_request"),
        (note("note", "   "), "invalid_request"),
        (
            json!({"project": "estate", "id": "estate-other", "kind": "note", "body": "x", "to": null}),
            "invalid_request",
        ),
    ] {
        refusal(
            send(&w, &format!("{at}/note"), &owner, &w.url, body).await,
            StatusCode::BAD_REQUEST,
            code,
        )
        .await;
    }
    refusal(
        send(
            &w,
            &format!("{at}/note"),
            &owner,
            "https://elsewhere.example",
            note("note", "x"),
        )
        .await,
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
    )
    .await;
    let other = w.sign_in("tok-other").await;
    refusal(
        send(
            &w,
            &format!("{at}/note"),
            &other,
            &w.url,
            note("note", "B was here"),
        )
        .await,
        StatusCode::NOT_FOUND,
        "unknown_board",
    )
    .await;
    assert_eq!(
        board.get(&id).unwrap().notes.len(),
        1,
        "nothing refused was written"
    );

    // Close: a version it no longer has is refused; the one it has closes it, with 10 s to undo.
    let version = story["ticket"]["version"].clone();
    refusal(
        send(
            &w,
            &format!("{at}/change"),
            &owner,
            &w.url,
            to("close", &json!(version.as_i64().unwrap() + 7)),
        )
        .await,
        StatusCode::CONFLICT,
        "version_conflict",
    )
    .await;
    let closed = ok(send(
        &w,
        &format!("{at}/change"),
        &owner,
        &w.url,
        to("close", &version),
    )
    .await)
    .await;
    assert_eq!(
        closed["ticket"]["card"]["state"], "cancelled",
        "a ready ticket closes as cancelled"
    );
    let until = closed["undo_until"]
        .as_i64()
        .expect("undo while its window is open");
    assert!(until > closed["server_now"].as_i64().unwrap());
    assert!(
        until
            <= closed["ticket"]["card"]["closed_at"].as_i64().unwrap() + crate::agenticff::UNDO_MS
    );

    // Undo: back where it was, read from its chain.
    let undone = ok(send(
        &w,
        &format!("{at}/change"),
        &owner,
        &w.url,
        to("undo_close", &closed["ticket"]["version"]),
    )
    .await)
    .await;
    assert_eq!(undone["ticket"]["card"]["state"], "ready");
    assert_eq!(undone["undo_until"], Value::Null);

    // Taking it on, letting it go.
    let mine = ok(send(
        &w,
        &format!("{at}/change"),
        &owner,
        &w.url,
        to("assign_me", &undone["ticket"]["version"]),
    )
    .await)
    .await;
    assert_eq!(mine["ticket"]["assignee"], OWNER);
    assert_eq!(
        mine["ticket"]["assignee"], mine["you"],
        "assigned to the person"
    );
    let free = ok(send(
        &w,
        &format!("{at}/change"),
        &owner,
        &w.url,
        to("unassign", &mine["ticket"]["version"]),
    )
    .await)
    .await;
    assert_eq!(free["ticket"]["assignee"], Value::Null);

    // Opening it again, once closed; an open one does not open again.
    refusal(
        send(
            &w,
            &format!("{at}/change"),
            &owner,
            &w.url,
            to("reopen", &free["ticket"]["version"]),
        )
        .await,
        StatusCode::BAD_REQUEST,
        "invalid_request",
    )
    .await;
    let closed = ok(send(
        &w,
        &format!("{at}/change"),
        &owner,
        &w.url,
        to("close", &free["ticket"]["version"]),
    )
    .await)
    .await;
    let reopened = ok(send(
        &w,
        &format!("{at}/change"),
        &owner,
        &w.url,
        to("reopen", &closed["ticket"]["version"]),
    )
    .await)
    .await;
    assert_eq!(reopened["ticket"]["card"]["state"], "ready");
    refusal(
        send(
            &w,
            &format!("{at}/change"),
            &owner,
            &w.url,
            to("archive", &reopened["ticket"]["version"]),
        )
        .await,
        StatusCode::BAD_REQUEST,
        "invalid_request",
    )
    .await;

    // An agent holds it: closed only when the agent lets it go.
    board.claim(&claude, &id, None).unwrap();
    let held = board.get(&id).unwrap().ticket;
    refusal(
        send(
            &w,
            &format!("{at}/change"),
            &owner,
            &w.url,
            to("close", &json!(held.version)),
        )
        .await,
        StatusCode::CONFLICT,
        "held",
    )
    .await;
    assert_eq!(board.get(&id).unwrap().ticket.state, "in_progress");
    refusal(
        send(
            &w,
            "/boards/estate/tickets/estate-nope/change",
            &owner,
            &w.url,
            json!({"project": "estate", "id": "estate-nope", "to": "close", "version": 1}),
        )
        .await,
        StatusCode::NOT_FOUND,
        "unknown_ticket",
    )
    .await;
}

/// Undo lasts its ten seconds, by the store's clock; after them it is refused and says to open
/// the ticket again instead.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn undo_after_its_window_is_refused_from_the_app() {
    let w = or_skip!(world());
    let board = w.hub.boards.open("estate").unwrap();
    let ticket = board
        .create(&Actor::agent("claude"), ticket("Closed for good", 1, &[]))
        .unwrap();
    let owner = w.sign_in("tok-owner").await;
    let at = format!("/boards/estate/tickets/{}/change", ticket.id);
    let to = |to: &str, version: &Value| json!({"project": "estate", "id": ticket.id, "to": to, "version": version});
    let closed = ok(send(&w, &at, &owner, &w.url, to("close", &json!(ticket.version))).await).await;
    tokio::time::sleep(std::time::Duration::from_millis(
        crate::agenticff::UNDO_MS as u64 + 300,
    ))
    .await;
    let story = ok(read(
        &w,
        &format!("/boards/estate/tickets/{}", ticket.id),
        Some(&owner),
        "same-origin",
    )
    .await)
    .await;
    assert_eq!(
        story["undo_until"],
        Value::Null,
        "no undo once its time is up"
    );
    refusal(
        send(
            &w,
            &at,
            &owner,
            &w.url,
            to("undo_close", &closed["ticket"]["version"]),
        )
        .await,
        StatusCode::CONFLICT,
        "undo_too_late",
    )
    .await;
    assert_eq!(board.get(&ticket.id).unwrap().ticket.state, "cancelled");
}
