//! The Security page over HTTP, as the page calls it (sign-in-and-sessions S1): where the person
//! is signed in, each place ended, every other one ended, and the password changed by its rule.
//! On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use axum::http::header;
use serde_json::{Value, json};

use super::http::{
    IDENTITY_PASSWORD_CHANGE, IDENTITY_SECURITY_GET, IDENTITY_SESSION_END,
    IDENTITY_SESSIONS_END_OTHERS,
};
use super::model::{SecurityAnswer, device_of};
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};
use crate::identity::accounts::sessions::{FRESH_SECS, Origin, from_origin};

const CHROME_WINDOWS: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
const SAFARI_IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 19_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/19.0 Mobile/15E148 Safari/604.1";

#[test]
fn a_user_agent_names_its_browser_system_and_kind_of_device() {
    for (agent, device, kind) in [
        (Some(CHROME_WINDOWS), "Chrome on Windows", "computer"),
        (Some(SAFARI_IPHONE), "Safari on iPhone", "phone"),
        (
            Some(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36 Edg/141.0.0.0",
            ),
            "Edge on Windows",
            "computer",
        ),
        (
            Some(
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_0; rv:140.0) Gecko/20100101 Firefox/140.0",
            ),
            "Firefox on macOS",
            "computer",
        ),
        (
            Some(
                "Mozilla/5.0 (Linux; Android 16; Pixel 10) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Mobile Safari/537.36",
            ),
            "Chrome on Android",
            "phone",
        ),
        (
            Some("Devagotchi/0.9 (Windows NT 10.0; Win64; x64)"),
            "The Devagotchi app on Windows",
            "computer",
        ),
        (Some("curl/8.11.0"), "A browser", "unknown"),
        (None, "A browser", "unknown"),
        (Some("  "), "A browser", "unknown"),
    ] {
        let (named, sort) = device_of(agent, "Devagotchi");
        assert_eq!((named.as_str(), sort), (device, kind), "{agent:?}");
    }
}

/// A request as the page sends it: same-origin, with the page's `Origin` on a change.
async fn send(hub: &Hosted, path: &str, token: &str, body: Option<Value>) -> reqwest::Response {
    let url = format!("{}{path}", hub.url);
    let request = match body {
        Some(body) => hub
            .http
            .post(url)
            .header(header::ORIGIN, &hub.url)
            .json(&body),
        None => hub.http.get(url),
    };
    request
        .header(header::COOKIE, format!("dg_session={token}"))
        .header(header::ACCEPT, "application/json")
        .header("sec-fetch-site", "same-origin")
        .send()
        .await
        .unwrap()
}

async fn page(response: reqwest::Response) -> SecurityAnswer {
    let status = response.status();
    let text = response.text().await.unwrap();
    assert!(status.is_success(), "{status}: {text}");
    serde_json::from_str(&text).unwrap()
}

/// The refusal's status and code, which its endpoint must declare.
async fn refused(response: reqwest::Response, declared: &[&str]) -> (u16, String) {
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap();
    let code = body["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(declared.contains(&code.as_str()), "{body}");
    assert!(
        body["error"]["next"]
            .as_str()
            .is_some_and(|next| !next.is_empty())
    );
    (status, code)
}

#[tokio::test]
async fn the_person_sees_where_they_are_signed_in_and_ends_any_of_it() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let accounts = &hub.accounts;
    let jesse = accounts
        .sign_up_password("jesse@example.com", "a long first password")
        .await
        .unwrap();
    let sam = accounts
        .sign_up_password("sam@example.com", "another long password")
        .await
        .unwrap();
    let from = |agent: &str, address: &str| Origin {
        user_agent: Some(agent.to_string()),
        address: Some(address.to_string()),
        name: None,
    };
    let desk = from_origin(
        from(CHROME_WINDOWS, "203.0.113.7"),
        accounts.open_session(&jesse.id, None),
    )
    .await
    .unwrap();
    let phone = from_origin(
        from(SAFARI_IPHONE, "198.51.100.20"),
        accounts.open_session(&jesse.id, None),
    )
    .await
    .unwrap();
    let theirs = accounts.open_session(&sam.id, None).await.unwrap();

    // Where Jesse is signed in, this browser first, as the page shows it; never Sam's.
    let shown = page(send(&hub, IDENTITY_SECURITY_GET.path, &desk, None).await).await;
    let devices: Vec<_> = shown
        .sessions
        .iter()
        .filter(|session| session.address.is_some())
        .map(|session| {
            (
                session.device.as_str(),
                session.kind.as_str(),
                session.current,
            )
        })
        .collect();
    assert_eq!(
        devices,
        [
            ("Chrome on Windows", "computer", true),
            ("Safari on iPhone", "phone", false)
        ]
    );
    assert_eq!(shown.sessions[0].address.as_deref(), Some("203.0.113.7"));
    assert!(shown.sessions[0].current);
    assert!(shown.password.set && !shown.password.needs_current);
    assert_eq!(shown.password.email.as_deref(), Some("jesse@example.com"));
    // From another site: refused.
    let foreign = hub
        .http
        .get(format!("{}{}", hub.url, IDENTITY_SECURITY_GET.path))
        .header(header::COOKIE, format!("dg_session={desk}"))
        .header("sec-fetch-site", "cross-site")
        .send()
        .await
        .unwrap();
    assert_eq!(
        refused(foreign, IDENTITY_SECURITY_GET.refusals).await,
        (403, "not_from_this_hub".to_string())
    );

    // The phone ended from the desk: its cookie no longer signs anyone in.
    let phone_id = shown
        .sessions
        .iter()
        .find(|session| session.device == "Safari on iPhone")
        .unwrap()
        .id
        .clone();
    let ended = page(
        send(
            &hub,
            IDENTITY_SESSION_END.path,
            &desk,
            Some(json!({ "id": phone_id })),
        )
        .await,
    )
    .await;
    assert!(
        ended
            .sessions
            .iter()
            .all(|session| session.device != "Safari on iPhone")
    );
    assert!(accounts.session(&phone).await.unwrap().is_none());
    // Sam's session is not Jesse's to end, and is not found.
    let sams = accounts.sessions_of(&sam.id, None).await.unwrap()[0]
        .id
        .clone();
    let response = send(
        &hub,
        IDENTITY_SESSION_END.path,
        &desk,
        Some(json!({ "id": sams })),
    )
    .await;
    assert_eq!(
        refused(response, IDENTITY_SESSION_END.refusals).await,
        (404, "session_not_found".to_string())
    );
    assert!(accounts.session(&theirs).await.unwrap().is_some());

    // Every other session ended, this one kept.
    let other = accounts.open_session(&jesse.id, None).await.unwrap();
    let alone = page(
        send(
            &hub,
            IDENTITY_SESSIONS_END_OTHERS.path,
            &desk,
            Some(json!({})),
        )
        .await,
    )
    .await;
    assert_eq!(
        alone.notice.as_deref(),
        Some("Signed out of 1 other session.")
    );
    assert_eq!(alone.sessions.len(), 1);
    assert!(alone.sessions[0].current);
    assert!(accounts.session(&other).await.unwrap().is_none());
    assert!(accounts.session(&desk).await.unwrap().is_some());
    assert!(accounts.session(&theirs).await.unwrap().is_some());
}

#[tokio::test]
async fn a_password_change_asks_for_the_current_one_unless_just_signed_in_and_ends_the_rest() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let accounts = &hub.accounts;
    let jesse = accounts
        .sign_up_password("jesse@example.com", "a long first password")
        .await
        .unwrap();
    let change = |current: Option<&str>, new: &str| json!({ "email": "jesse@example.com", "password": new, "current": current });
    // Just signed in: no current password needed, and the other session ends.
    let fresh = accounts.open_session(&jesse.id, None).await.unwrap();
    let elsewhere = accounts.open_session(&jesse.id, None).await.unwrap();
    let changed = page(
        send(
            &hub,
            IDENTITY_PASSWORD_CHANGE.path,
            &fresh,
            Some(change(None, "a long second password")),
        )
        .await,
    )
    .await;
    assert!(
        changed
            .notice
            .is_some_and(|notice| notice.starts_with("Password changed"))
    );
    assert!(accounts.session(&elsewhere).await.unwrap().is_none());
    assert!(accounts.session(&fresh).await.unwrap().is_some());
    assert!(
        accounts
            .sign_in_password("jesse@example.com", "a long second password")
            .await
            .is_ok()
    );

    // Signed in longer ago: the page asks for the current one, and checks it.
    let then = crate::engine::system::now_secs() - FRESH_SECS - 60;
    let old = accounts
        .open_session_at(&jesse.id, None, crate::engine::system::random::<32>(), then)
        .await
        .unwrap();
    let shown = page(send(&hub, IDENTITY_SECURITY_GET.path, &old, None).await).await;
    assert!(shown.password.needs_current);
    let declared = IDENTITY_PASSWORD_CHANGE.refusals;
    let bare = send(
        &hub,
        IDENTITY_PASSWORD_CHANGE.path,
        &old,
        Some(change(None, "a long third password")),
    )
    .await;
    assert_eq!(
        refused(bare, declared).await,
        (403, "reauth_required".to_string())
    );
    let wrong = send(
        &hub,
        IDENTITY_PASSWORD_CHANGE.path,
        &old,
        Some(change(Some("not the password"), "a long third password")),
    )
    .await;
    assert_eq!(
        refused(wrong, declared).await,
        (403, "password_wrong".to_string())
    );
    page(
        send(
            &hub,
            IDENTITY_PASSWORD_CHANGE.path,
            &old,
            Some(change(
                Some("a long second password"),
                "a long third password",
            )),
        )
        .await,
    )
    .await;
    assert!(
        accounts.session(&fresh).await.unwrap().is_none(),
        "the others end"
    );
    assert!(
        accounts
            .sign_in_password("jesse@example.com", "a long third password")
            .await
            .is_ok()
    );
}
