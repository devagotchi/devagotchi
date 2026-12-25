//! The UI built into the binary (B7, as the font pack, DOC1c): a hub run from this binary
//! alone, with no UI directory named anywhere, serves the approval screen at `/oauth/authorize`
//! and `/connect` from what it carries. The binary carries a UI only when it was built with
//! `DEVAGOTCHI_UI_EMBED` (CI's e2e job builds `apps/web/` first); `hub serve` needs Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`). Without either the test says SKIPPED, and CI's e2e step
//! sets `DEVAGOTCHI_TEST_REQUIRE_UI=1`, where a binary without its UI is a failure.

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

/// Set to `1` where the binary must carry its UI (CI's e2e job).
const REQUIRE_UI: &str = "DEVAGOTCHI_TEST_REQUIRE_UI";

struct Hub(Child);

impl Drop for Hub {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// One HTTP/1.1 request to `port`: the status and the body.
fn http(port: u16, method: &str, path: &str, json: Option<&str>) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    let body = json.unwrap_or("");
    let kind = if json.is_some() {
        "Content-Type: application/json\r\n"
    } else {
        ""
    };
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{kind}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).unwrap();
    let answer = String::from_utf8_lossy(&answer).into_owned();
    let status = answer
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let body = answer.split_once("\r\n\r\n").map_or("", |(_, body)| body);
    (status, body.to_string())
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[test]
fn the_binary_alone_serves_the_approval_screen_and_connect_from_its_own_ui() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let Some(storage) = runtime.block_on(devagotchi_store::testing::empty_postgres()) else {
        eprintln!("{}", devagotchi_store::testing::SKIPPED);
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let port = free_port();
    let url = format!("http://127.0.0.1:{port}");
    let config = dir.path().join("hub.json");
    std::fs::write(
        &config,
        serde_json::json!({
            "listen": format!("127.0.0.1:{port}"), "public_url": url,
            "auth": {"mode": "hub"},
            // Connect makes the account of someone with no session: the screen with no sign-in.
            "tenancy": {"mode": "multi", "starts_per_hour": 100, "anonymous_connect": true},
            "brokers": [], "grants": []
        })
        .to_string(),
    )
    .unwrap();
    let log = dir.path().join("hub.log");
    let hub = Hub(Command::new(env!("CARGO_BIN_EXE_devagotchi"))
        .args(["hub", "serve", "--state-dir"])
        .arg(dir.path().join("state"))
        .arg("--config")
        .arg(&config)
        .env("DEVAGOTCHI_HUB_STORAGE_URL", &storage)
        .env_remove("DEVAGOTCHI_HUB_UI")
        .env_remove("DEVAGOTCHI_HUB_STORAGE_SCHEMA")
        .env_remove("DEVAGOTCHI_HUB_TENANCY")
        .env_remove("DEVAGOTCHI_HUB_OPERATORS")
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(&log).unwrap())
        .spawn()
        .unwrap());
    let began = Instant::now();
    while TcpStream::connect(("127.0.0.1", port)).is_err()
        || http(port, "GET", "/healthz", None).0 != 200
    {
        assert!(
            began.elapsed() < Duration::from_secs(60),
            "the hub did not start: {}",
            std::fs::read_to_string(&log).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    let started = std::fs::read_to_string(&log).unwrap_or_default();
    if !started.contains("serving the UI built into this binary") {
        assert_ne!(
            std::env::var(REQUIRE_UI).as_deref(),
            Ok("1"),
            "this binary carries no UI: {started}"
        );
        eprintln!("SKIPPED: this binary embeds no UI (built without DEVAGOTCHI_UI_EMBED)");
        return;
    }

    // `/connect`, the public page, from the build the binary carries.
    let (status, page) = http(port, "GET", "/connect", None);
    assert_eq!(status, 200, "{page}");
    assert!(
        page.contains("<title>Connect your AI to your own servers"),
        "{page}"
    );

    // An app registers and asks; the approval screen, not the 503 a hub without it answers.
    let redirect = "http://127.0.0.1:9/callback";
    let (status, registered) = http(
        port,
        "POST",
        "/oauth/register",
        Some(
            &serde_json::json!({"client_name": "Claude", "redirect_uris": [redirect]}).to_string(),
        ),
    );
    assert_eq!(status, 201, "{registered}");
    let registered: serde_json::Value = serde_json::from_str(&registered).unwrap();
    let client = registered["client_id"].as_str().unwrap();
    let challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
    let (status, screen) = http(
        port,
        "GET",
        &format!(
            "/oauth/authorize?response_type=code&client_id={client}&redirect_uri=http%3A%2F%2F127.0.0.1%3A9%2Fcallback&code_challenge={challenge}&code_challenge_method=S256&state=s1"
        ),
        None,
    );
    assert_eq!(status, 200, "{screen}");
    assert!(screen.contains("<title>Connect an app</title>"), "{screen}");
    drop(hub);
}
