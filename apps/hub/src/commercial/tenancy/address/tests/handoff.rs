//! Signing in on a space's own domain: a signed-out visitor is sent to the hub's sign-in address
//! and back with a one-time code bound to the space, the domain and the browser; the session it
//! opens is good on that domain only, and no session of one space's address works on another's.

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::dns::StandIn;
use super::{EDGE, address, change, get, hub, starter, token};
use crate::commercial::tenancy::tests::hosted::{Hosted, query_param, set_cookie};
use crate::ui::web::tests::location;

/// `name` live for `cookie`'s space.
async fn live(hub: &Hosted, dns: &StandIn, cookie: &str, name: &str) {
    let (_, added) = change(hub, cookie, "/domains", json!({"domain": name})).await;
    dns.a(name, &[EDGE]);
    dns.txt(
        &format!("_hub-verify.{name}"),
        &[&token(&added["address"], name)],
    );
    let (_, checked) = change(hub, cookie, "/domains/check", json!({"domain": name})).await;
    assert_eq!(checked["recorded"], format!("{name}: live"), "{checked}");
}

/// The path and query of `url` on any host.
fn path_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.find('/')
        .map_or("/".to_string(), |at| rest[at..].to_string())
}

/// A visitor of `host` with no session: where `/` sends them, and their hand-off cookie.
async fn arrive(hub: &Hosted, host: &str) -> (String, String) {
    let response = get(hub, "/", None, Some(host)).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let cookie = set_cookie(&response, "dg_handoff").expect("the hand-off cookie");
    (location(&response), cookie)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_space_s_domain_signs_in_through_the_hub_and_its_session_stays_on_that_domain() {
    let dns = StandIn::start().await;
    let Some(hub) = hub(&dns).await else { return };
    let alice = hub.first_connect("Claude").await;
    let bob = hub.first_connect("Codex").await;
    starter(&hub, &alice).await;
    starter(&hub, &bob).await;
    live(&hub, &dns, &alice.cookie, "spare-domain.com").await;
    live(&hub, &dns, &bob.cookie, "bob-domain.com").await;

    // Signed out, the domain goes straight to sign-in, at the hub's own sign-in address.
    let (to, handoff) = arrive(&hub, "spare-domain.com").await;
    assert!(
        to.starts_with(&format!(
            "{}/auth/handoff?host=spare-domain.com&state=",
            hub.url
        )),
        "{to}"
    );
    let state = query_param(&to, "state").unwrap();
    assert_eq!(state.len(), 64);
    let login = get(
        &hub,
        "/auth/login?return_to=/home",
        None,
        Some("spare-domain.com"),
    )
    .await;
    assert!(
        location(&login).contains("return_to=%2Fhome"),
        "{}",
        location(&login)
    );

    // There, signed out: sign in first, then on.
    let response = get(&hub, &path_of(&to), None, None).await;
    let next = location(&response);
    assert!(
        next.starts_with("/auth/login?return_to=%2Fauth%2Fhandoff"),
        "{next}"
    );

    // Bob, signed in at the hub, gets no code for Alice's domain.
    let response = get(&hub, &path_of(&to), Some(&bob.cookie), None).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // Alice does: back to her domain with a code, which opens a session there.
    let response = get(&hub, &path_of(&to), Some(&alice.cookie), None).await;
    let back = location(&response);
    let port = hub.url.rsplit_once(':').unwrap().1;
    assert!(
        back.starts_with(&format!(
            "http://spare-domain.com:{port}/auth/handoff/finish?code=dgh_"
        )),
        "{back}"
    );
    let finish = get(
        &hub,
        &path_of(&back),
        Some(&handoff),
        Some("spare-domain.com"),
    )
    .await;
    assert_eq!(finish.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&finish), "/");
    let raw = (finish.headers().get_all(header::SET_COOKIE).iter())
        .map(|value| value.to_str().unwrap().to_string())
        .find(|value| value.starts_with("dg_session="))
        .unwrap();
    assert!(!raw.contains("Domain="), "the domain's own: {raw}");
    let session = set_cookie(&finish, "dg_session").unwrap();

    // The code works once.
    let again = get(
        &hub,
        &path_of(&back),
        Some(&handoff),
        Some("spare-domain.com"),
    )
    .await;
    assert_eq!(again.status(), StatusCode::BAD_REQUEST);

    // On her domain the session is hers; on the hub's own address, and on Bob's domain, it is
    // nobody's. Her hub session is nobody's on her domain either.
    let (status, page) = address(&hub, &session, Some("spare-domain.com")).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let (status, _) = address(&hub, &session, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = address(&hub, &session, Some("bob-domain.com")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = address(&hub, &alice.cookie, Some("spare-domain.com")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = address(&hub, &bob.cookie, Some("spare-domain.com")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Signed in on her domain, its root opens her space.
    let home = get(&hub, "/", Some(&session), Some("spare-domain.com")).await;
    assert_eq!(home.status(), StatusCode::SEE_OTHER);
    assert!(!location(&home).contains("/auth/"), "{}", location(&home));

    // A code started in another browser does not open a session in this one.
    let (to, _) = arrive(&hub, "spare-domain.com").await;
    let response = get(&hub, &path_of(&to), Some(&alice.cookie), None).await;
    let back = location(&response);
    let (_, stranger) = arrive(&hub, "spare-domain.com").await;
    let stolen = get(
        &hub,
        &path_of(&back),
        Some(&stranger),
        Some("spare-domain.com"),
    )
    .await;
    assert_eq!(stolen.status(), StatusCode::BAD_REQUEST);
    assert!(set_cookie(&stolen, "dg_session").is_none());

    // Removing the domain ends its sessions.
    change(
        &hub,
        &alice.cookie,
        "/domains/remove",
        json!({"domain": "spare-domain.com"}),
    )
    .await;
    let gone = get(
        &hub,
        "/api/v1/tenancy/address",
        Some(&session),
        Some("spare-domain.com"),
    )
    .await;
    assert_eq!(gone.status(), StatusCode::NOT_FOUND);
    let body: Value = serde_json::from_str(&gone.text().await.unwrap()).unwrap_or(Value::Null);
    assert!(body.is_null(), "no hub at this address: {body}");
}
