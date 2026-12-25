//! `connect`: join a hub with no join code, as Desktop Commander's remote device does
//! (free-edition plan, D2). The link asks the hub for a device grant with the name it would
//! join as (`POST <hub>/join/device`), shows its person the code and where to approve it, and
//! polls (`POST <hub>/join/device/token`, RFC 8628 §3.4's answers) until they approve it in
//! the browser where they are signed in to the hub. The answer is a one-time join code issued
//! to their account and the name the machine is stored under; `enroll` then binds this
//! machine's key with it, as every machine binds. The link holds no person's token.
//!
//! Requests follow no redirect (the hub answers these itself), wait at most `REQUEST` each,
//! and the whole wait ends with the grant's own lifetime.

use std::{path::PathBuf, time::Duration};

use devagotchi_contracts::{BridgeError, BridgeResult};
use serde::Deserialize;

use crate::state::{self, LinkConfig};

/// How long one request to the hub may take.
const REQUEST: Duration = Duration::from_secs(30);
/// The most a hub may ask the link to wait between polls; a longer interval is capped.
const LONGEST_INTERVAL: u64 = 60;
/// Added to the interval on `slow_down` (RFC 8628 §3.5).
const SLOWER: u64 = 5;
/// The longest refusal text shown from the hub.
const MOST_SHOWN: usize = 300;

#[derive(Debug, Deserialize)]
struct Started {
    device_code: String,
    user_code: String,
    verification_uri: String,
    verification_uri_complete: Option<String>,
    expires_in: u64,
    interval: u64,
}

/// What the approval gave: the name the hub stores the machine under, and its join code.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct Approved {
    pub device: String,
    pub code: String,
}

#[derive(Debug, Deserialize)]
struct Refused {
    error: String,
    #[serde(default)]
    error_description: Option<String>,
}

/// Whether this state directory is already joined to `config.hub` with a key: then nothing
/// is asked, whatever name the machine was stored under, and only the broker endpoint moves.
fn already_joined(state_dir: &std::path::Path, config: &LinkConfig) -> BridgeResult<bool> {
    state::prepare(state_dir)?;
    let Ok(mut saved) = state::load_config(state_dir) else {
        return Ok(false);
    };
    if saved.hub != config.hub || !state::has_key(state_dir) {
        return Ok(false);
    }
    state::device_key(state_dir)?;
    if saved.broker != config.broker {
        saved.broker = config.broker.clone();
        state::save_config(state_dir, &saved)?;
    }
    eprintln!(
        "devagotchi link: this machine is already connected to {} as {}; nothing to do",
        saved.hub, saved.device
    );
    Ok(true)
}

pub(crate) async fn connect(state_dir: PathBuf, mut config: LinkConfig) -> BridgeResult<()> {
    if already_joined(&state_dir, &config)? {
        return Ok(());
    }
    let approved = approval(&config.hub, &config.device).await?;
    config.device = approved.device;
    config.validate()?;
    super::enroll(state_dir, config, approved.code).await
}

fn failed(what: &str, error: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("connect_failed", format!("{what}: {error}"))
}

/// The hub's own words for a refusal, bounded; never more than its coded fields.
fn refusal(status: u16, body: &[u8]) -> BridgeError {
    match serde_json::from_slice::<Refused>(body) {
        Ok(refused) => {
            let said: String = refused
                .error_description
                .unwrap_or_default()
                .chars()
                .take(MOST_SHOWN)
                .collect();
            BridgeError::new(&refused.error, said)
        }
        Err(_) => BridgeError::new(
            "connect_failed",
            format!("the hub answered {status} without saying why"),
        ),
    }
}

async fn post(
    client: &reqwest::Client,
    url: &str,
    body: &serde_json::Value,
) -> Result<(u16, Vec<u8>), reqwest::Error> {
    let response = client
        .post(url)
        .header("content-type", "application/json")
        .body(body.to_string())
        .send()
        .await?;
    let status = response.status().as_u16();
    Ok((status, response.bytes().await?.to_vec()))
}

/// Ask `hub` to let this machine join as `name`, show its person the code, and wait for
/// their approval: the join code their account was issued, and the stored name.
pub(crate) async fn approval(hub: &str, name: &str) -> BridgeResult<Approved> {
    let base = hub.trim_end_matches('/');
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(15))
        .timeout(REQUEST)
        .build()
        .map_err(|e| failed("http client", e))?;
    let (status, body) = post(
        &client,
        &format!("{base}/join/device"),
        &serde_json::json!({ "name": name }),
    )
    .await
    .map_err(|e| failed(&format!("could not reach {base}"), e))?;
    if status != 200 {
        return Err(refusal(status, &body));
    }
    let started: Started =
        serde_json::from_slice(&body).map_err(|e| failed("the hub's answer", e))?;
    let open = started
        .verification_uri_complete
        .as_deref()
        .unwrap_or(&started.verification_uri);
    eprintln!(
        "\ndevagotchi link: to add this machine as \"{name}\", open\n\n    {open}\n\n\
         in the browser where you are signed in to {base}, check it shows\n\n    {}\n\n\
         and approve it. Waiting {} minutes for you...\n",
        started.user_code,
        started.expires_in.div_ceil(60)
    );
    let deadline = tokio::time::Instant::now() + Duration::from_secs(started.expires_in);
    let mut interval = started.interval.min(LONGEST_INTERVAL);
    let poll = serde_json::json!({ "device_code": started.device_code });
    loop {
        tokio::time::sleep(Duration::from_secs(interval)).await;
        if tokio::time::Instant::now() >= deadline {
            return Err(BridgeError::new(
                "expired_token",
                "the code expired before it was approved; run the same line again",
            ));
        }
        let (status, body) = match post(&client, &format!("{base}/join/device/token"), &poll).await
        {
            Ok(answer) => answer,
            // The hub out of reach for a moment: the grant waits there; ask again.
            Err(error) => {
                eprintln!("devagotchi link: {base} did not answer ({error}); asking again");
                continue;
            }
        };
        if status == 200 {
            return serde_json::from_slice(&body).map_err(|e| failed("the hub's answer", e));
        }
        if status >= 500 {
            eprintln!("devagotchi link: {base} answered {status}; asking again");
            continue;
        }
        let refused = refusal(status, &body);
        match refused.code.as_str() {
            "authorization_pending" => {}
            "slow_down" => interval = (interval + SLOWER).min(LONGEST_INTERVAL),
            "access_denied" => {
                return Err(BridgeError::new(
                    "access_denied",
                    "the code was cancelled on the hub; nothing joined",
                ));
            }
            _ => return Err(refused),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    use super::*;

    type Seen = Arc<Mutex<Vec<(String, String)>>>;

    /// A stand-in hub on loopback: each request's path and body are kept, and the answers
    /// are given in order, one per connection.
    async fn hub(answers: Vec<(u16, &'static str)>) -> (String, Seen) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen: Seen = Arc::new(Mutex::new(Vec::new()));
        let kept = seen.clone();
        tokio::spawn(async move {
            for (status, body) in answers {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut read = Vec::new();
                let mut chunk = [0u8; 4096];
                let (head, start, length) = loop {
                    let n = socket.read(&mut chunk).await.unwrap();
                    read.extend_from_slice(&chunk[..n]);
                    if let Some(end) = read.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&read[..end]).into_owned();
                        let length = head
                            .lines()
                            .find_map(|l| {
                                l.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .map(|v| v.trim().parse::<usize>().unwrap())
                            })
                            .unwrap_or(0);
                        while read.len() < end + 4 + length {
                            let n = socket.read(&mut chunk).await.unwrap();
                            read.extend_from_slice(&chunk[..n]);
                        }
                        break (head, end + 4, length);
                    }
                };
                let path = head.split_whitespace().nth(1).unwrap().to_string();
                let sent = String::from_utf8_lossy(&read[start..start + length]).into_owned();
                kept.lock().unwrap().push((path, sent));
                let moved = if status == 302 {
                    "location: /join/elsewhere\r\n"
                } else {
                    ""
                };
                let reply = format!(
                    "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\n{moved}content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                socket.write_all(reply.as_bytes()).await.unwrap();
            }
        });
        (url, seen)
    }

    const STARTED: &str = r#"{"device_code":"dgd_x","user_code":"BCDF-GHJK","verification_uri":"http://h/device","verification_uri_complete":"http://h/device?code=BCDF-GHJK","expires_in":600,"interval":0}"#;
    const PENDING: &str = r#"{"error":"authorization_pending","error_description":"waiting"}"#;

    #[tokio::test]
    async fn an_approval_waits_for_the_person_then_returns_the_stored_name_and_code() {
        let (url, seen) = hub(vec![
            (200, STARTED),
            (400, PENDING),
            (400, PENDING),
            (
                200,
                r#"{"device":"t0123456789ab-web-1","name":"web-1","code":"dvg-0123456789abcdef0123456789abcdef"}"#,
            ),
        ])
        .await;
        let approved = approval(&url, "web-1").await.unwrap();
        assert_eq!(
            approved,
            Approved {
                device: "t0123456789ab-web-1".into(),
                code: "dvg-0123456789abcdef0123456789abcdef".into(),
            }
        );
        let seen = seen.lock().unwrap();
        assert_eq!(
            seen[0],
            ("/join/device".into(), r#"{"name":"web-1"}"#.into())
        );
        for (path, body) in &seen[1..] {
            assert_eq!(path, "/join/device/token");
            assert_eq!(body, r#"{"device_code":"dgd_x"}"#);
        }
        assert_eq!(seen.len(), 4);
    }

    #[tokio::test]
    async fn a_cancelled_code_or_a_refused_name_ends_the_wait_with_the_hubs_reason() {
        let (url, _) = hub(vec![
            (200, STARTED),
            (
                400,
                r#"{"error":"access_denied","error_description":"the person cancelled"}"#,
            ),
        ])
        .await;
        assert_eq!(
            approval(&url, "web-1").await.unwrap_err().code,
            "access_denied"
        );

        let (url, _) = hub(vec![(
            400,
            r#"{"error":"invalid_name","error_description":"a machine name is 1 to 63 lowercase letters"}"#,
        )])
        .await;
        assert_eq!(
            approval(&url, "web-1").await.unwrap_err().code,
            "invalid_name"
        );

        // A limit reached when the approval becomes a code is the hub's coded refusal too.
        let (url, _) = hub(vec![
            (200, STARTED),
            (
                409,
                r#"{"error":"machine_limit","error_description":"revoke one first"}"#,
            ),
        ])
        .await;
        assert_eq!(
            approval(&url, "web-1").await.unwrap_err().code,
            "machine_limit"
        );

        // A body that is not the hub's JSON is never shown.
        let (url, _) = hub(vec![(404, "<html>a proxy's page</html>")]).await;
        let refused = approval(&url, "web-1").await.unwrap_err();
        assert!(!refused.message.contains("proxy"), "{}", refused.message);
    }

    #[tokio::test]
    async fn a_redirect_is_not_followed() {
        let (url, seen) = hub(vec![(302, "")]).await;
        assert!(approval(&url, "web-1").await.is_err());
        assert_eq!(seen.lock().unwrap().len(), 1);
    }
}
