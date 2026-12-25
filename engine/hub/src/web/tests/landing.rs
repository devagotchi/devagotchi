//! Each person lands in their own place (commercial-launch 1.4), over HTTP on the test
//! Postgres: a visitor reads the landing page, a customer goes to their Home, and the hosted
//! service's staff and its operator to Cloud Admin, which staff only read
//! (`tenancy/console/tests/endpoints.rs` checks that a change of theirs is refused). A sign-in
//! with nowhere else to go returns to `/`, which sends each person on.

use axum::http::{StatusCode, header};
use serde_json::json;

use crate::authz::links::Role;
use crate::tenancy::tests::hosted::{Hosted, hosted_with, set_cookie};

const PASSWORD: &str = "a long enough password";

fn location(response: &reqwest::Response) -> String {
    response.headers()[header::LOCATION]
        .to_str()
        .unwrap()
        .to_string()
}

/// `email`'s new account, holding `role` when one is given, signed in through the sign-in
/// page's own form without naming where to return: its session cookie, once the form has sent
/// the browser to `/`.
async fn signed_in(hub: &Hosted, email: &str, role: Option<Role>) -> String {
    let account = hub
        .accounts
        .sign_up_password(email, PASSWORD)
        .await
        .unwrap();
    if let Some(role) = role {
        let session = format!(
            "dg_session={}",
            hub.accounts.open_session(&account.id, None).await.unwrap()
        );
        let token = hub
            .accounts
            .authz()
            .issue_role_link(role, "server")
            .await
            .unwrap();
        let taken = hub
            .form("/account/role", Some(&session), &[("token", &token)])
            .await;
        assert_eq!(
            taken.status(),
            StatusCode::SEE_OTHER,
            "{email} takes {role:?}"
        );
    }
    let answer = hub
        .form(
            "/auth/password",
            None,
            &[("email", email), ("password", PASSWORD)],
        )
        .await;
    assert_eq!(answer.status(), StatusCode::SEE_OTHER, "{email}");
    assert_eq!(location(&answer), "/", "{email}: nowhere named, back to /");
    set_cookie(&answer, "dg_session").unwrap()
}

#[tokio::test]
async fn each_person_signs_in_and_lands_in_their_own_place() {
    let Some(hub) = hosted_with(None, |_, _| json!({})).await else {
        return;
    };
    let visitor = hub.get("/", None).await;
    assert_eq!(
        visitor.status(),
        StatusCode::OK,
        "a visitor reads the landing page"
    );

    for (email, role, place) in [
        ("customer@example.com", None, "/home"),
        ("staff@example.com", Some(Role::Staff), "/cloud"),
        ("operator@example.com", Some(Role::Operator), "/cloud"),
    ] {
        let cookie = signed_in(&hub, email, role).await;
        let landed = hub.get("/", Some(&cookie)).await;
        assert_eq!(landed.status(), StatusCode::SEE_OTHER, "{email}");
        assert_eq!(location(&landed), place, "{email}");
        let page = hub.get(place, Some(&cookie)).await;
        assert_eq!(page.status(), StatusCode::OK, "{email}: {place} is there");
    }
}

#[tokio::test]
async fn a_new_customer_finishes_their_account_first_and_is_greeted_by_no_stand_in_name() {
    let Some(hub) = hosted_with(None, |_, _| json!({})).await else {
        return;
    };
    let made = hub
        .form(
            "/auth/password/new",
            None,
            &[("email", "new@example.com"), ("password", PASSWORD)],
        )
        .await;
    assert_eq!(made.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        location(&made),
        "/welcome",
        "sign-up goes on to finishing the account"
    );
    let cookie = set_cookie(&made, "dg_session").unwrap();
    let session: serde_json::Value = hub
        .get("/api/v1/identity/session", Some(&cookie))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(session["signed_in"], true, "{session}");
    assert!(session["name"].is_null(), "no stand-in name: {session}");
}
