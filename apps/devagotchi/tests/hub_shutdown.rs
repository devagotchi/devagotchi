//! `devagotchi hub serve` stops gracefully on SIGTERM, as `docker stop` and `systemctl stop`
//! ask it to: `/readyz` turns 503 at the signal, the request in flight is answered in full,
//! and the process exits 0 within its drain. The real binary, on a fresh Postgres database
//! from `DEVAGOTCHI_TEST_POSTGRES_URL` (skipped without one). Unix only: SIGTERM is a Unix
//! signal.
#![cfg(unix)]

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

/// The drain the hub allows itself (`apps/hub/src/deployment/serve/service.rs` DRAIN), with the
/// margin a busy runner needs to start the process's exit.
const WITHIN: Duration = Duration::from_secs(10);

struct Hub(Child);

impl Drop for Hub {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// The status of a GET on a new connection, or 0 when nothing answers.
fn get(port: u16, path: &str) -> u16 {
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) else {
        return 0;
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    if write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )
    .is_err()
    {
        return 0;
    }
    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer);
    answer
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0)
}

fn until(what: &str, log: &std::path::Path, mut done: impl FnMut() -> bool) {
    let began = Instant::now();
    while !done() {
        assert!(
            began.elapsed() < Duration::from_secs(60),
            "{what}: {}",
            std::fs::read_to_string(log).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_hub_sent_sigterm_answers_the_request_in_flight_and_exits_0_within_its_drain() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let Some(storage) = runtime.block_on(devagotchi_store::testing::empty_postgres()) else {
        eprintln!("{}", devagotchi_store::testing::SKIPPED);
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let port = free_port();
    let config = dir.path().join("hub.json");
    std::fs::write(
        &config,
        serde_json::json!({
            "listen": format!("127.0.0.1:{port}"), "public_url": format!("http://127.0.0.1:{port}"),
            "auth": {"mode": "hub"},
            "tenancy": {"mode": "multi", "starts_per_hour": 100, "anonymous_connect": true},
            "brokers": [], "grants": []
        })
        .to_string(),
    )
    .unwrap();
    let log = dir.path().join("hub.log");
    let mut hub = Hub(Command::new(env!("CARGO_BIN_EXE_devagotchi"))
        .args(["hub", "serve", "--state-dir"])
        .arg(dir.path().join("state"))
        .arg("--config")
        .arg(&config)
        .env("DEVAGOTCHI_HUB_STORAGE_URL", &storage)
        .env_remove("DEVAGOTCHI_HUB_STORAGE_SCHEMA")
        .env_remove("DEVAGOTCHI_HUB_TENANCY")
        .env_remove("DEVAGOTCHI_HUB_OPERATORS")
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(&log).unwrap())
        .spawn()
        .unwrap());
    until("the hub is ready", &log, || get(port, "/readyz") == 200);

    // A request in flight: its headers sent, its body not yet. `100 Continue` says the hub
    // has begun to read it.
    let body = serde_json::json!({
        "client_name": "Drain test", "redirect_uris": ["http://127.0.0.1:9/callback"]
    })
    .to_string();
    let mut in_flight = TcpStream::connect(("127.0.0.1", port)).unwrap();
    in_flight
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    write!(
        in_flight,
        "POST /oauth/register HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nExpect: 100-continue\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .unwrap();
    let mut reader = BufReader::new(in_flight.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert!(line.starts_with("HTTP/1.1 100"), "{line}");
    reader.read_line(&mut line).unwrap();

    let signalled = Instant::now();
    let pid = hub.0.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .unwrap()
            .success()
    );
    until("readyz turns 503 at the signal", &log, || {
        get(port, "/readyz") == 503
    });
    assert!(
        hub.0.try_wait().unwrap().is_none(),
        "the hub waits for the request in flight"
    );

    in_flight.write_all(body.as_bytes()).unwrap();
    let mut answer = String::new();
    reader.read_to_string(&mut answer).unwrap();
    assert!(
        answer.starts_with("HTTP/1.1 201"),
        "answered in full: {answer}"
    );
    assert!(answer.contains("client_id"), "{answer}");

    let exited = loop {
        if let Some(status) = hub.0.try_wait().unwrap() {
            break status;
        }
        assert!(
            signalled.elapsed() < WITHIN,
            "the hub did not exit within its drain: {}",
            std::fs::read_to_string(&log).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    let said = std::fs::read_to_string(&log).unwrap_or_default();
    assert!(exited.success(), "{exited:?}: {said}");
    assert!(said.contains("stopping (SIGTERM)"), "{said}");
    assert!(said.contains("devagotchi hub stopped"), "{said}");
}
