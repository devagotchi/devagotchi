//! Sessions are host-only per name (ADR 0011): the cookie names no `Domain`, and a session opened
//! on one name is not good on another, the server's address included. The panel's session is its
//! own cookie (`SameSite=Strict`), opened beside a staff member's, and the panel reads it alone.

use axum::http::header;
use serde_json::Value;

use super::{IP, at, hub, operator, read};
use crate::commercial::tenancy::tests::hosted::set_cookie;

async fn signed_in(
    hub: &crate::commercial::tenancy::tests::hosted::Hosted,
    host: &str,
    cookie: &str,
) -> bool {
    let answer: Value = hub
        .http
        .get(format!("{}/api/v1/identity/session", hub.url))
        .header(header::HOST, host)
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    answer["signed_in"] == true
}

#[tokio::test]
async fn a_session_is_good_on_the_name_it_was_opened_on_alone() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let app = format!("app.example.localhost:{port}");
    hub.accounts
        .sign_up_password("customer@example.com", super::PASSWORD)
        .await
        .unwrap();
    let signed = hub
        .http
        .post(format!("{}/auth/password", hub.url))
        .header(header::HOST, &app)
        .header(header::ORIGIN, at("app.example.localhost", &port))
        .form(&[
            ("email", "customer@example.com"),
            ("password", super::PASSWORD),
            ("return_to", "/home"),
        ])
        .send()
        .await
        .unwrap();
    let set: Vec<String> = signed
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok().map(str::to_string))
        .collect();
    let session = set
        .iter()
        .find(|value| value.starts_with("dg_session="))
        .expect("a session");
    assert!(
        !session.to_ascii_lowercase().contains("domain="),
        "{session}"
    );
    assert!(session.contains("SameSite=Lax"), "{session}");
    // A customer has no panel session.
    assert!(
        set.iter().all(|value| !value.starts_with("dg_staff=")),
        "{set:?}"
    );
    let cookie = set_cookie(&signed, "dg_session").unwrap();
    assert!(signed_in(&hub, &app, &cookie).await);
    // The same cookie, carried to another of the service's names, the address included, is no
    // session there.
    for other in [
        format!("auth.example.localhost:{port}"),
        format!("example.localhost:{port}"),
        format!("ops.example.localhost:{port}"),
        format!("{IP}:{port}"),
    ] {
        assert!(!signed_in(&hub, &other, &cookie).await, "{other}");
    }
}

#[tokio::test]
async fn the_panel_reads_its_own_session_and_never_the_customer_one() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let app = format!("app.example.localhost:{port}");
    let origin = at("app.example.localhost", &port);
    let (_, both) = operator(&hub, &app, &origin).await;
    let mut parts = both.split("; ");
    let (session, staff) = (parts.next().unwrap(), parts.next().unwrap());
    // Both: the panel answers.
    let (status, console) = read(&hub, &app, &both, "/api/v1/tenancy/console").await;
    assert_eq!(status, 200, "{console}");
    // The customer session alone: the panel says to sign in for it.
    let (status, answer) = read(&hub, &app, session, "/api/v1/hosts").await;
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (401, Some("sign_in_required")),
        "{answer}"
    );
    let (status, _) = read(&hub, &app, session, "/api/v1/tenancy/console").await;
    assert_eq!(status, 404);
    // The panel's token where the customer session goes is no session at all.
    let token = staff.split_once('=').unwrap().1;
    assert!(!signed_in(&hub, &app, &format!("dg_session={token}")).await);
    // The panel's session alone is the panel's: it opens it, and is still the name's own.
    let (status, _) = read(&hub, &app, staff, "/api/v1/hosts").await;
    assert_eq!(status, 200);
    let (status, _) = read(&hub, &format!("{IP}:{port}"), staff, "/api/v1/hosts").await;
    assert_eq!(status, 401);
    // Its cookie is strict, short-lived and the name's own.
    let set = hub
        .http
        .post(format!("{}/auth/password", hub.url))
        .header(header::HOST, &app)
        .header(header::ORIGIN, &origin)
        .form(&[
            ("email", "operator@example.com"),
            ("password", super::PASSWORD),
            ("return_to", "/cloud"),
        ])
        .send()
        .await
        .unwrap();
    let cookie = set
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|value| value.starts_with("dg_staff="))
        .expect("the panel's session")
        .to_string();
    assert!(cookie.contains("SameSite=Strict"), "{cookie}");
    assert!(cookie.contains("Max-Age=43200"), "{cookie}");
    assert!(!cookie.to_ascii_lowercase().contains("domain="), "{cookie}");
}
