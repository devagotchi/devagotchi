//! The account page's step-up over HTTP (`own_passkeys.rs`): `POST /account/confirm` confirms the
//! password of the session's own account, and is held to the password sign-in's limit: past it the
//! hub answers 429 and the session may change nothing. On the test Postgres.

use reqwest::{StatusCode, header};

use crate::commercial::tenancy::web::tests::operator::hub_on;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_confirm_past_the_sign_in_limit_is_refused_and_opens_nothing() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let password = "a long enough password for ada";
    let ada = hub
        .accounts
        .sign_up_password("ada@example.com", password)
        .await
        .unwrap();
    // A session opened a while ago: it may change no passkey until it confirms.
    let then =
        crate::engine::system::now_secs() - crate::identity::accounts::stepup::STEP_UP_SECS - 60;
    let token = hub
        .accounts
        .open_session_at(&ada.id, None, [6; 32], then)
        .await
        .unwrap();
    let cookie = format!("dg_session={token}");
    let confirm = |typed: &'static str| {
        hub.http
            .post(format!("{}/account/confirm", hub.url))
            .header(header::ORIGIN, &hub.url)
            .header(header::COOKIE, &cookie)
            .form(&[("password", typed)])
            .send()
    };
    for _ in 0..10 {
        let wrong = confirm("not ada's password").await.unwrap();
        assert_eq!(
            wrong.status(),
            StatusCode::SEE_OTHER,
            "back to the account page"
        );
        let location = wrong.headers()[header::LOCATION].to_str().unwrap();
        assert!(location.contains("passkeys=wrong_password"), "{location}");
    }
    // The eleventh, even with the right password, is refused unchecked, and opens nothing.
    let refused = confirm(password).await.unwrap();
    assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
    let location = refused.headers()[header::LOCATION]
        .to_str()
        .unwrap()
        .to_string();
    assert!(location.contains("passkeys=slow_down"), "{location}");
    assert!(!hub.accounts.stepped_up(&ada.id, &token).await.unwrap());
    let page = hub
        .get("/account", Some(&cookie))
        .await
        .text()
        .await
        .unwrap();
    assert!(
        page.contains("action=\"/account/confirm\""),
        "still asks to confirm"
    );
    assert!(
        !page.contains("id=\"passkey-add\""),
        "no passkey may be added"
    );
}
