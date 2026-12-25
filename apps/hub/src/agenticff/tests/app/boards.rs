//! The app reads the person's boards, a board's tickets and a ticket's story; nobody else does,
//! and no crawler reads its screens.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::{ok, read, refusal, ticket};
use crate::agenticff::{Actor, Filter, Patch, welcome};
use crate::ui::web::tests::{OWNER, world};

/// The person's boards at a glance, one board's tickets open first, and a ticket's whole story;
/// another site, a signed-out browser and someone without the board read none of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_app_reads_the_persons_boards_tickets_and_their_story() {
    let w = or_skip!(world());
    let board = w.hub.boards.open("estate").unwrap();
    let claude = Actor::agent("claude");
    let first = board
        .create(&claude, ticket("Check the backups", 1, &[]))
        .unwrap();
    let waits = board
        .create(&claude, ticket("Restore one", 2, &[first.id.as_str()]))
        .unwrap();
    let held = board
        .create(&claude, ticket("Rotate the keys", 0, &[]))
        .unwrap();
    board.claim(&claude, &held.id, None).unwrap();
    let old = board.create(&claude, ticket("Old news", 3, &[])).unwrap();
    let closing = Patch {
        state: Some("cancelled".into()),
        ..Patch::default()
    };
    board
        .update(&Actor::human(OWNER), &old.id, old.version, closing)
        .unwrap();
    board
        .add_note(&claude, &first.id, "note", "Last night's ran.", None, None)
        .unwrap();
    let asked = board
        .request_approval(
            &claude,
            "Restart web-1",
            "systemctl restart hub",
            "a new build",
            "start the old one",
        )
        .unwrap();
    let owner = w.sign_in("tok-owner").await;
    // A new board's own "Getting started" ticket (`Board::welcome_if_new`): open, in its
    // attention state, so neither held, blocked nor ready.
    let welcome: Vec<String> = (board.list(&Filter {
        label: Some(welcome::LABEL.into()),
        ..Filter::default()
    }))
    .unwrap()
    .into_iter()
    .map(|ticket| ticket.id)
    .collect();

    // At a glance: what is open, held, blocked, ready, waiting for the person and done today.
    let boards = ok(read(&w, "/boards", Some(&owner), "same-origin").await).await;
    let estate = &boards["boards"][0];
    assert_eq!(boards["boards"].as_array().unwrap().len(), 1, "{boards}");
    assert_eq!(
        (&estate["project"], &estate["name"]),
        (&json!("estate"), &json!("estate"))
    );
    for (count, expected) in [
        ("open", 3 + welcome.len()),
        ("working", 1),
        ("blocked", 1),
        ("ready", 1),
        ("waiting_on_you", 1),
        ("done_today", 1),
    ] {
        assert_eq!(estate[count], expected, "{count}: {estate}");
    }
    let agents = estate["agents"].as_array().unwrap();
    assert_eq!(agents.len(), 1, "{estate}");
    assert_eq!(
        (
            &agents[0]["holder"],
            &agents[0]["ticket"],
            &agents[0]["lease_expired"]
        ),
        (&json!("claude"), &json!(held.id), &json!(false))
    );
    assert!(agents[0]["heartbeat_at"].is_i64() && estate["updated_at"].is_i64());

    // One board: open ones by priority, then the closed; no approval among them.
    let one = ok(read(&w, "/boards/estate", Some(&owner), "same-origin").await).await;
    let ids: Vec<&str> = one["tickets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    let mine: Vec<&str> = (ids.iter().copied())
        .filter(|id| !welcome.iter().any(|made| made == id))
        .collect();
    assert_eq!(mine, [&held.id, &first.id, &waits.id, &old.id]);
    assert_eq!(
        (ids.len(), ids.last()),
        (4 + welcome.len(), Some(&old.id.as_str())),
        "the closed one last"
    );
    let blocked = (one["tickets"].as_array().unwrap().iter())
        .find(|card| card["id"] == waits.id.as_str())
        .unwrap();
    assert_eq!(blocked["blocked_by"], json!([first.id]));
    assert!(one["head_seq"].as_i64().unwrap() > 0 && one["server_now"].is_i64());
    assert_eq!(one["board"], *estate, "the same glance");
    assert_eq!(one["you"], OWNER, "the person as the board names them");

    // A ticket's story: its note, its events newest first, what it blocks, what the person may do.
    let story = ok(read(
        &w,
        &format!("/boards/estate/tickets/{}", first.id),
        Some(&owner),
        "same-origin",
    )
    .await)
    .await;
    assert_eq!(story["ticket"]["card"]["title"], "Check the backups");
    assert_eq!(
        (&story["notes"][0]["body"], &story["notes"][0]["author"]),
        (&json!("Last night's ran."), &json!("claude"))
    );
    let events = story["events"].as_array().unwrap();
    assert_eq!(events[0]["action"], "note.added", "{story}");
    assert_eq!(events.last().unwrap()["action"], "ticket.created");
    assert_eq!(
        story["dependents"],
        json!([{"id": waits.id, "title": "Restore one", "state": "ready", "kind": "blocks"}])
    );
    assert_eq!(
        (&story["can_change"], &story["you"]),
        (&json!(true), &json!(OWNER))
    );
    assert_ne!(
        story["notes"][0]["author"], story["you"],
        "claude's note, not theirs"
    );
    assert_eq!(story["undo_until"], Value::Null);
    let waiting = ok(read(
        &w,
        &format!("/boards/estate/tickets/{}", waits.id),
        Some(&owner),
        "same-origin",
    )
    .await)
    .await;
    assert_eq!(waiting["depends_on"][0]["title"], "Check the backups");
    let approval = ok(read(
        &w,
        &format!("/boards/estate/tickets/{}", asked.id),
        Some(&owner),
        "same-origin",
    )
    .await)
    .await;
    assert_eq!(
        approval["ticket"]["approval"],
        json!({"what": "systemctl restart hub", "why": "a new build", "undo": "start the old one"})
    );

    // Refused: another site's page, a signed-out browser, a board or ticket that is not there.
    refusal(
        read(&w, "/boards", Some(&owner), "cross-site").await,
        StatusCode::FORBIDDEN,
        "not_from_this_hub",
    )
    .await;
    let signed_out = refusal(
        read(&w, "/boards/estate", None, "same-origin").await,
        StatusCode::UNAUTHORIZED,
        "sign_in_required",
    )
    .await;
    assert!(
        signed_out["error"]["next"]
            .as_str()
            .unwrap()
            .starts_with("/auth/login")
    );
    refusal(
        read(&w, "/boards/nowhere", Some(&owner), "same-origin").await,
        StatusCode::NOT_FOUND,
        "unknown_board",
    )
    .await;
    refusal(
        read(
            &w,
            "/boards/estate/tickets/estate-nope",
            Some(&owner),
            "same-origin",
        )
        .await,
        StatusCode::NOT_FOUND,
        "unknown_ticket",
    )
    .await;

    // Someone without the board: no board listed, nothing of it read.
    let other = w.sign_in("tok-other").await;
    let theirs = ok(read(&w, "/boards", Some(&other), "same-origin").await).await;
    assert_eq!(theirs["boards"], json!([]));
    for path in [
        "/boards/estate".to_string(),
        format!("/boards/estate/tickets/{}", first.id),
    ] {
        let body = refusal(
            read(&w, &path, Some(&other), "same-origin").await,
            StatusCode::NOT_FOUND,
            "unknown_board",
        )
        .await;
        assert!(!body.to_string().contains("Check the backups"), "{path}");
    }

    // The screens are private: no crawler reads them (their pages are served with noindex,
    // `web/ui_build`).
    let robots = w.get("/robots.txt", None).await.text().await.unwrap();
    assert!(robots.contains("\nDisallow: /agenticff\n"), "{robots}");
}
