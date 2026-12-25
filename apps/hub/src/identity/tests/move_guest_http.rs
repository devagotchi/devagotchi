//! `GET` and `POST /api/v1/identity/move-guest` over HTTP, as the move screen calls them: the
//! preview and the receipt for a browser signed in to the guest and holding the move cookie
//! its sign-in set, a new session for the account afterwards, and each refusal with its
//! `next`. On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use axum::http::header;
use serde_json::{Value, json};

use super::move_guest::{Moving, moving, state};
use crate::commercial::tenancy::tests::tenants::set_cookie;
use crate::identity::http::{IDENTITY_MOVE_GUEST_CONFIRM, IDENTITY_MOVE_GUEST_PREVIEW};
use crate::identity::model::{MoveCounts, MoveGuestPreview, MoveGuestReceipt};
use crate::identity::web::{move_guest, passkeys::HubSignIn};

/// The guest's session and the move cookie its sign-in of the account set, as one header.
fn cookies(m: &Moving) -> String {
    let hub = HubSignIn::new(m.hub.config.clone(), m.hub.accounts.clone()).unwrap();
    let sealed = move_guest::seal(&hub, &m.guest.id, &m.into.id);
    format!("{}; {}", m.ai.cookie, sealed.split(';').next().unwrap())
}

/// The preview as the move screen reads it: a same-origin `GET` from a page the hub served.
async fn preview(m: &Moving, cookie: Option<&str>) -> reqwest::Response {
    let mut request = m
        .hub
        .http
        .get(format!("{}{}", m.hub.url, IDENTITY_MOVE_GUEST_PREVIEW.path))
        .header(header::ACCEPT, "application/json")
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request.send().await.unwrap()
}

/// The confirm as the move screen sends it: `call()` in `apps/web/src/api/call.ts` posts JSON with
/// `credentials: "same-origin"` from a page the hub served, so the browser adds the page's
/// `Origin` (the hub's own) and `Sec-Fetch-Site: same-origin`. `from_page: false` is a request
/// from no page of this hub's: no `Origin`.
async fn confirm(m: &Moving, cookie: &str, from_page: bool, body: Value) -> reqwest::Response {
    let mut request = m
        .hub
        .http
        .post(format!("{}{}", m.hub.url, IDENTITY_MOVE_GUEST_CONFIRM.path))
        .header(header::COOKIE, cookie)
        .header(header::ACCEPT, "application/json")
        .json(&body);
    if from_page {
        request = request
            .header(header::ORIGIN, &m.hub.url)
            .header("sec-fetch-site", "same-origin");
    }
    request.send().await.unwrap()
}

/// A refusal's status and `{code, next}`; the code is one its endpoint declares.
async fn refusal(response: reqwest::Response) -> (u16, String, String) {
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap();
    let code = body["error"]["code"].as_str().unwrap().to_string();
    assert!(
        IDENTITY_MOVE_GUEST_PREVIEW
            .refusals
            .contains(&code.as_str()),
        "{code} is declared"
    );
    let next = body["error"]["next"].as_str().unwrap().to_string();
    assert!(!next.is_empty(), "{code} says what to do next");
    (status, code, next)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_guests_browser_previews_then_moves_and_is_signed_in_to_the_account_after() {
    let m = or_skip!(moving());
    let cookie = cookies(&m);
    let before = state(&m).await;
    let answer = preview(&m, Some(&cookie)).await;
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.headers()["cache-control"], "no-store");
    let shown: MoveGuestPreview = answer.json().await.unwrap();
    assert_eq!(
        (shown.guest.as_str(), shown.into.as_str()),
        ("New account", "Sam")
    );
    assert_eq!(
        shown.counts.machines + shown.counts.apps + shown.counts.boards,
        3
    );
    assert_eq!(state(&m).await, before, "the preview wrote nothing");

    let answer = confirm(&m, &cookie, true, json!({ "choices": [] })).await;
    assert_eq!(answer.status(), 200);
    let session = set_cookie(&answer, "dg_session").expect("a new session, the account's");
    let cleared = set_cookie(&answer, "dg_move").expect("the move cookie is cleared");
    assert_eq!(cleared, "dg_move=");
    let receipt: MoveGuestReceipt = answer.json().await.unwrap();
    assert_eq!(
        receipt.moved,
        MoveCounts {
            machines: 1,
            apps: 1,
            boards: 1,
            offers: 0
        }
    );
    assert_eq!(receipt.records.len(), 2);

    let token = session.split_once('=').unwrap().1;
    let signed_in = m.hub.accounts.session(token).await.unwrap().unwrap();
    assert_eq!(signed_in.account.id, m.into.id);
    // The guest's session is over: the same browser cookie moves nothing again.
    let (status, code, _) = refusal(preview(&m, Some(&cookie)).await).await;
    assert_eq!((status, code.as_str()), (401, "sign_in_required"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_move_refuses_with_a_code_and_what_to_do_next_and_writes_nothing() {
    let m = or_skip!(moving());
    let cookie = cookies(&m);
    let before = state(&m).await;
    // Signed out.
    let (status, code, _) = refusal(preview(&m, None).await).await;
    assert_eq!((status, code.as_str()), (401, "sign_in_required"));
    // Signed in to the guest, with no move cookie: its sign-in is to be proved again.
    let (status, code, next) = refusal(preview(&m, Some(&m.ai.cookie)).await).await;
    assert_eq!(
        (status, code.as_str(), next.as_str()),
        (409, "move_expired", "/account#secure")
    );
    // Another site's page.
    let answer = m
        .hub
        .http
        .get(format!("{}{}", m.hub.url, IDENTITY_MOVE_GUEST_PREVIEW.path))
        .header(header::COOKIE, &cookie)
        .header("sec-fetch-site", "cross-site")
        .send()
        .await
        .unwrap();
    let (status, code, _) = refusal(answer).await;
    assert_eq!((status, code.as_str()), (403, "not_from_this_hub"));
    // A confirm from no page of this hub's.
    let (status, code, _) =
        refusal(confirm(&m, &cookie, false, json!({ "choices": [] })).await).await;
    assert_eq!((status, code.as_str()), (403, "not_from_this_hub"));
    // A field it does not know.
    let body = json!({ "choices": [], "everything": true });
    let (status, code, _) = refusal(confirm(&m, &cookie, true, body).await).await;
    assert_eq!((status, code.as_str()), (400, "invalid_request"));
    // An answer to a clash there is not.
    let body = json!({ "choices": [{ "kind": "board", "name": "notes", "choice": "keep_yours" }] });
    let (status, code, next) = refusal(confirm(&m, &cookie, true, body).await).await;
    assert_eq!((status, code.as_str()), (400, "clash_unknown"));
    assert_eq!(next, crate::identity::model::MOVE_GUEST_PATH);
    assert_eq!(state(&m).await, before, "no refusal wrote a row");
}
