//! The hub's pages' buttons and the app's write one audit line each, the same.

use axum::http::{StatusCode, header};
use serde_json::json;

use super::{ok, press, send, ticket};
use crate::agenticff::Actor;
use crate::ui::web::tests::{OWNER, world};

/// The ticket page's Comment and Close and the approvals page's Approve write the line the app's
/// note, close and approve write: the board tool's name, the board, what it touched, the
/// outcome and the person by their browser's session.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_pages_buttons_and_the_apps_write_the_same_audit_line() {
    let w = or_skip!(world());
    let board = w.hub.boards.open("estate").unwrap();
    let claude = Actor::agent("claude");
    let on_page = board
        .create(&claude, ticket("Pressed on the page", 1, &[]))
        .unwrap();
    let in_app = board
        .create(&claude, ticket("Tapped in the app", 1, &[]))
        .unwrap();
    let page_ask = board
        .request_approval(&claude, "From the page", "a", "b", "c")
        .unwrap();
    let app_ask = board
        .request_approval(&claude, "From the app", "a", "b", "c")
        .unwrap();
    let owner = w.sign_in("tok-owner").await;
    let start = w
        .hub
        .audit
        .after(0, 10_000)
        .await
        .unwrap()
        .last()
        .map_or(0, |entry| entry.seq);

    // The pages.
    let page = format!("/app/tickets/estate/{}", on_page.id);
    let pressed = press(
        &w,
        &format!("{page}/comment"),
        &owner,
        &[("body", "Looked"), ("kind", "note")],
    )
    .await;
    assert_eq!(pressed.status(), StatusCode::SEE_OTHER);
    let version = on_page.version.to_string();
    let pressed = press(
        &w,
        &format!("{page}/close"),
        &owner,
        &[("version", &version)],
    )
    .await;
    assert!(
        pressed.headers()[header::LOCATION]
            .to_str()
            .unwrap()
            .ends_with("?done=close&from=ready")
    );
    let version = page_ask.version.to_string();
    let pressed = press(
        &w,
        "/approvals/decide",
        &owner,
        &[
            ("project", "estate"),
            ("id", &page_ask.id),
            ("version", &version),
            ("verdict", "approved"),
        ],
    )
    .await;
    assert_eq!(pressed.status(), StatusCode::SEE_OTHER);

    // The app.
    let at = format!("/boards/estate/tickets/{}", in_app.id);
    let noted = ok(send(
        &w,
        &format!("{at}/note"),
        &owner,
        &w.url,
        json!({"project": "estate", "id": in_app.id, "kind": "note", "body": "Looked", "to": null}),
    )
    .await)
    .await;
    ok(send(&w, &format!("{at}/change"), &owner, &w.url,
        json!({"project": "estate", "id": in_app.id, "to": "close", "version": noted["ticket"]["version"]})).await).await;
    ok(send(
        &w,
        "/approvals/decide",
        &owner,
        &w.url,
        json!({"project": "estate", "id": app_ask.id, "approve": true, "always": false,
               "version": app_ask.version}),
    )
    .await)
    .await;

    let lines = w.hub.audit.after(start, 10_000).await.unwrap();
    let of = |touched: &[String]| -> Vec<(String, String, String, String, String)> {
        lines
            .iter()
            .filter(|line| touched.contains(&line.operation_id))
            .map(|line| {
                (
                    line.tool.clone(),
                    line.broker.clone(),
                    line.outcome.clone(),
                    line.subject.clone(),
                    line.via.clone(),
                )
            })
            .collect()
    };
    let by_page = of(&[on_page.id.clone(), format!("{} approved", page_ask.id)]);
    let by_app = of(&[in_app.id.clone(), format!("{} approved", app_ask.id)]);
    assert_eq!(by_page, by_app, "the same lines, each for what it touched");
    assert_eq!(
        by_app
            .iter()
            .map(|(tool, place, outcome, who, _)| (
                tool.as_str(),
                place.as_str(),
                outcome.as_str(),
                who.as_str()
            ))
            .collect::<Vec<_>>(),
        [
            ("board_note", "estate", "ok", OWNER),
            ("board_update", "estate", "ok", OWNER),
            ("approval_decide", "estate", "ok", OWNER),
        ]
    );
}
