use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::page::{COOKIE, Page};
use crate::{
    plan::{Plan, links::ProviderCatalog},
    run::{desk::Desk, model::Driver},
};

const PLAN: &str = r#"{"schema": "devagotchi.setup/v1", "inputs": [],
  "steps": [{"id": "only", "kind": "operator", "title": "Only"}]}"#;

/// One HTTP/1.1 request: the status, the headers and the body.
async fn http(port: u16, request: &str) -> (u16, String, String) {
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await.unwrap();
    let answer = String::from_utf8_lossy(&answer).into_owned();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((&answer, ""));
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    (status, head.to_string(), body.to_string())
}

fn get(_port: u16, path: &str, host: &str, cookie: Option<&str>) -> String {
    let cookie = cookie
        .map(|c| format!("Cookie: {COOKIE}={c}\r\n"))
        .unwrap_or_default();
    format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n{cookie}Connection: close\r\n\r\n")
}

fn post(port: u16, path: &str, cookie: &str, origin: Option<&str>, body: &str) -> String {
    let origin = origin
        .map(|o| format!("Origin: {o}\r\n"))
        .unwrap_or_default();
    format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nCookie: {COOKIE}={cookie}\r\n{origin}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

async fn opened() -> (tempfile::TempDir, Arc<Desk>, Page, String) {
    let dir = tempfile::tempdir().unwrap();
    let desk = Arc::new(Desk::new(
        dir.path(),
        Plan::read(PLAN),
        "test",
        Arc::new(ProviderCatalog),
    ));
    let driver = Driver {
        client: "test-client".to_string(),
        client_title: None,
        client_version: "1".to_string(),
        model: None,
        renders_views: false,
        seen_at: 0,
    };
    let run = desk.start(driver).await.unwrap().run;
    let page = Page::open(desk.clone()).await.unwrap();
    (dir, desk, page, run)
}

fn port(page: &Page) -> u16 {
    page.origin.rsplit(':').next().unwrap().parse().unwrap()
}

#[tokio::test]
async fn a_link_opens_its_runs_page_once_and_leaves_a_session_scoped_to_it() {
    let (_dir, _desk, page, run) = opened().await;
    let port = port(&page);
    let link = page.link(&run).unwrap();
    let path = link.strip_prefix(&page.origin).unwrap();
    let (status, head, _) = http(port, &get(port, path, &format!("127.0.0.1:{port}"), None)).await;
    assert_eq!(status, 303, "{head}");
    assert!(
        head.contains(&format!("Location: /deploy/{run}"))
            || head.contains(&format!("location: /deploy/{run}")),
        "{head}"
    );
    let cookie = head
        .lines()
        .find_map(|line| {
            line.to_ascii_lowercase()
                .starts_with("set-cookie:")
                .then(|| line.to_string())
        })
        .unwrap();
    assert!(
        cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"),
        "{cookie}"
    );
    assert!(cookie.contains(&format!("Path=/deploy/{run}")), "{cookie}");
    let session = cookie
        .split_once(&format!("{COOKIE}="))
        .unwrap()
        .1
        .split(';')
        .next()
        .unwrap()
        .to_string();
    // Spent: the same link again opens nothing.
    let (status, _, _) = http(port, &get(port, path, &format!("127.0.0.1:{port}"), None)).await;
    assert_eq!(status, 403);
    // The session reads the run; no session, or another run, reads nothing.
    let state = format!("/deploy/{run}/state");
    let (status, _, body) = http(
        port,
        &get(port, &state, &format!("127.0.0.1:{port}"), Some(&session)),
    )
    .await;
    assert_eq!(status, 200);
    let view: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(view["run"], run.as_str());
    assert_eq!(view["driver"]["client"], "test-client");
    let (status, _, _) = http(port, &get(port, &state, &format!("127.0.0.1:{port}"), None)).await;
    assert_eq!(status, 403);
    let (status, _, _) = http(
        port,
        &get(
            port,
            "/deploy/rnope/state",
            &format!("127.0.0.1:{port}"),
            Some(&session),
        ),
    )
    .await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn a_request_for_another_name_or_from_another_origin_is_refused() {
    let (_dir, _desk, page, run) = opened().await;
    let port = port(&page);
    let link = page.link(&run).unwrap();
    let path = link.strip_prefix(&page.origin).unwrap();
    // A name another site points at 127.0.0.1 (DNS rebinding) gets nothing, not even the code spent.
    let (status, _, _) = http(
        port,
        &get(port, path, &format!("rebind.example:{port}"), None),
    )
    .await;
    assert_eq!(status, 421);
    let (_, head, _) = http(port, &get(port, path, &format!("127.0.0.1:{port}"), None)).await;
    let session = head
        .split_once(&format!("{COOKIE}="))
        .unwrap()
        .1
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let act = format!("/deploy/{run}/act");
    let body = r#"{"action": "pause"}"#;
    let (status, _, _) = http(port, &post(port, &act, &session, None, body)).await;
    assert_eq!(status, 403, "no origin");
    let (status, _, _) = http(
        port,
        &post(port, &act, &session, Some("https://evil.example"), body),
    )
    .await;
    assert_eq!(status, 403, "another origin");
    let (status, _, answer) =
        http(port, &post(port, &act, &session, Some(&page.origin), body)).await;
    assert_eq!(status, 200, "{answer}");
    let view: serde_json::Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(view["state"], "paused");
    assert!(
        view["events"].as_array().unwrap().iter().any(|e| e["words"]
            .as_str()
            .unwrap()
            .contains("on this computer's page")),
        "{view}"
    );
    let (status, _, answer) =
        http(port, &post(port, &act, &session, Some(&page.origin), body)).await;
    assert_eq!(status, 409, "pausing a paused run is refused: {answer}");
    let refusal: serde_json::Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(refusal["error"]["code"], "deploy_act_not_now");
    assert!(refusal["error"]["next"].is_string());
}

#[tokio::test]
async fn the_record_holds_every_event_the_page_showed() {
    let (_dir, desk, page, run) = opened().await;
    let port = port(&page);
    desk.change(&run, |r| {
        r.act(crate::run::model::Act::Stop, None, "test", 2)
    })
    .await
    .unwrap()
    .unwrap();
    let link = page.link(&run).unwrap();
    let (_, head, _) = http(
        port,
        &get(
            port,
            link.strip_prefix(&page.origin).unwrap(),
            &format!("127.0.0.1:{port}"),
            None,
        ),
    )
    .await;
    let session = head
        .split_once(&format!("{COOKIE}="))
        .unwrap()
        .1
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let (status, _, record) = http(
        port,
        &get(
            port,
            &format!("/deploy/{run}/record"),
            &format!("127.0.0.1:{port}"),
            Some(&session),
        ),
    )
    .await;
    assert_eq!(status, 200);
    let lines: Vec<serde_json::Value> = record
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines[0]["type"], "run");
    let view = desk.view(&run).await.unwrap();
    let recorded: Vec<u64> = lines
        .iter()
        .filter(|l| l["type"] == "event")
        .map(|l| l["seq"].as_u64().unwrap())
        .collect();
    let shown: Vec<u64> = view.events.iter().map(|e| e.seq).collect();
    assert_eq!(recorded, shown);
}

/// A runner that only counts what it is asked to run.
struct Counter(std::sync::atomic::AtomicUsize);

impl crate::run::desk::Runner for Counter {
    fn run(
        &self,
        _run: String,
        _step: String,
        commands: Vec<crate::plan::command::Command>,
        _upload: Option<crate::run::desk::Upload>,
    ) {
        self.0
            .fetch_add(commands.len(), std::sync::atomic::Ordering::SeqCst);
    }
}

#[tokio::test]
async fn run_it_on_the_page_hands_the_step_to_the_machine_engine() {
    let dir = tempfile::tempdir().unwrap();
    let plan = r#"{"schema": "devagotchi.setup/v1", "inputs": [],
      "steps": [{"id": "here", "kind": "ai", "title": "Here", "where": "here", "run": "true", "show_first": true}]}"#;
    let desk = Arc::new(Desk::new(
        dir.path(),
        Plan::read(plan),
        "test",
        Arc::new(ProviderCatalog),
    ));
    let counter = Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));
    desk.set_runner(counter.clone());
    let driver = Driver {
        client: "test-client".to_string(),
        client_title: None,
        client_version: "1".to_string(),
        model: None,
        renders_views: false,
        seen_at: 0,
    };
    let run = desk.start(driver).await.unwrap().run;
    let page = Page::open(desk.clone()).await.unwrap();
    let port = port(&page);
    let link = page.link(&run).unwrap();
    let (_, head, _) = http(
        port,
        &get(
            port,
            link.strip_prefix(&page.origin).unwrap(),
            &format!("127.0.0.1:{port}"),
            None,
        ),
    )
    .await;
    let session = head
        .split_once(&format!("{COOKIE}="))
        .unwrap()
        .1
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let act = format!("/deploy/{run}/act");
    let (status, _, _) = http(
        port,
        &post(
            port,
            &act,
            &session,
            Some(&page.origin),
            r#"{"action": "approve_plan"}"#,
        ),
    )
    .await;
    assert_eq!(status, 200);
    desk.change(&run, |r| r.begin("here", 3))
        .await
        .unwrap()
        .unwrap();
    let (status, _, answer) = http(
        port,
        &post(
            port,
            &act,
            &session,
            Some(&page.origin),
            r#"{"action": "run", "step": "here"}"#,
        ),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(
        counter.0.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the step's command went to the runner"
    );
}
