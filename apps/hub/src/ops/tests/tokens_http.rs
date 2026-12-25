//! `GET /api/v1/ops/tokens`, `/tool-lists` and `/calls/{seq}` over HTTP, as the token page
//! calls them: a browser signed in sees its own calls' cost, by tool and by session, and the
//! detail of each; another person's call answers as one not kept; each refusal names its
//! `next`. On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use axum::http::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with, refused};
use crate::ops::http::{OPS_CALL_GET, OPS_TOKENS_GET, OPS_TOOL_LISTS_GET};
use crate::ops::model::{CallDetail, Surface, TOKENS_PATH, TokensAnswer, ToolListsAnswer};

/// A read as the page makes it: a same-origin `GET` with the browser's session.
async fn read(hub: &Hosted, path: &str, cookie: Option<&str>) -> reqwest::Response {
    let mut request = hub
        .http
        .get(format!("{}{path}", hub.url))
        .header(header::ACCEPT, "application/json")
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request.send().await.unwrap()
}

/// A refusal's status, code and `next`; the code is one its endpoint declares.
async fn refusal(response: reqwest::Response, declared: &[&str]) -> (u16, String, String) {
    let status = response.status().as_u16();
    assert_eq!(response.headers()["cache-control"], "no-store");
    let body: Value = response.json().await.unwrap();
    let code = body["error"]["code"].as_str().unwrap().to_string();
    assert!(declared.contains(&code.as_str()), "{code} is declared");
    let next = body["error"]["next"].as_str().unwrap().to_string();
    assert!(!next.is_empty(), "{code} says what to do next");
    (status, code, next)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_signed_in_person_sees_what_their_own_calls_cost_and_never_anothers() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let mut sam = hub.first_connect("Claude").await;
    let added = hub
        .call(&mut sam, "machine_add", json!({ "name": "laptop" }))
        .await;
    assert!(!refused(&added), "{added}");

    let answer = read(&hub, OPS_TOKENS_GET.path, Some(&sam.cookie)).await;
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.headers()["cache-control"], "no-store");
    let tokens: TokensAnswer = answer.json().await.unwrap();
    assert_eq!(tokens.hours, 24);
    let add = tokens
        .tools
        .iter()
        .find(|tool| tool.tool == "machine_add")
        .expect("the call is counted under its tool");
    assert_eq!((add.calls, add.failed), (1, 0));
    assert!(
        add.cost.answer_bytes > 0 && add.cost.text_tokens > 0,
        "{add:?}"
    );
    let session = tokens
        .sessions
        .iter()
        .find(|session| session.session.is_some())
        .expect("the call's session");
    let id = sam.session.as_deref().unwrap();
    assert_eq!(
        session.session.as_deref(),
        Some(crate::ops::audit::details::session_label(id).as_str())
    );
    assert!(
        !serde_json::to_string(&tokens).unwrap().contains(id),
        "never the session's id"
    );

    let seq = tokens.recent[0].seq;
    let path = OPS_CALL_GET.path.replace("{seq}", &seq.to_string());
    let detail: CallDetail = read(&hub, &path, Some(&sam.cookie))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!((detail.seq, detail.tool.as_str()), (seq, "machine_add"));
    assert!(detail.arguments.unwrap().contains("laptop"));
    assert!(detail.output.is_some());

    // Another person: none of Sam's calls, and Sam's call is not theirs to read.
    let other = hub.first_connect("Claude").await;
    let theirs: TokensAnswer = read(&hub, OPS_TOKENS_GET.path, Some(&other.cookie))
        .await
        .json()
        .await
        .unwrap();
    assert!(theirs.recent.iter().all(|call| call.seq != seq));
    let (status, code, next) = refusal(
        read(&hub, &path, Some(&other.cookie)).await,
        OPS_CALL_GET.refusals,
    )
    .await;
    assert_eq!(
        (status, code.as_str(), next.as_str()),
        (404, "call_not_kept", TOKENS_PATH)
    );

    let lists: ToolListsAnswer = read(&hub, OPS_TOOL_LISTS_GET.path, Some(&sam.cookie))
        .await
        .json()
        .await
        .unwrap();
    let surfaces: Vec<Surface> = lists.surfaces.iter().map(|s| s.surface).collect();
    assert_eq!(surfaces, [Surface::Hub, Surface::Local]);
    assert_eq!(
        lists.surfaces[1].tools as usize,
        devagotchi_mcp::local_tools().len()
    );
    assert!(
        lists
            .surfaces
            .iter()
            .all(|s| s.tools_bytes > 0 && s.text_tokens > 0)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_refusal_says_what_to_do_next() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let sam = hub.first_connect("Claude").await;
    for endpoint in [OPS_TOKENS_GET, OPS_TOOL_LISTS_GET] {
        let (status, code, next) =
            refusal(read(&hub, endpoint.path, None).await, endpoint.refusals).await;
        assert_eq!((status, code.as_str()), (401, "sign_in_required"));
        assert!(next.starts_with("/auth/login?return_to="), "{next}");
    }
    let (status, code, _) = refusal(
        read(
            &hub,
            &format!("{}?hours=5", OPS_TOKENS_GET.path),
            Some(&sam.cookie),
        )
        .await,
        OPS_TOKENS_GET.refusals,
    )
    .await;
    assert_eq!((status, code.as_str()), (400, "invalid_request"));
    let (status, code, _) = refusal(
        read(&hub, "/api/v1/ops/calls/not-a-number", Some(&sam.cookie)).await,
        OPS_CALL_GET.refusals,
    )
    .await;
    assert_eq!((status, code.as_str()), (400, "invalid_request"));
    let cross_site = hub
        .http
        .get(format!("{}{}", hub.url, OPS_TOKENS_GET.path))
        .header(header::COOKIE, &sam.cookie)
        .header("sec-fetch-site", "cross-site")
        .send()
        .await
        .unwrap();
    let (status, code, _) = refusal(cross_site, OPS_TOKENS_GET.refusals).await;
    assert_eq!((status, code.as_str()), (403, "not_from_this_hub"));
}
