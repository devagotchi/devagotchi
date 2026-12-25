//! Staff roles through the hub's pages, the whole router as it serves (`tenancy/web/roles.rs`):
//! a person signs up with an email and a password; the server's role link, opened signed in,
//! makes that same account the operator, which then leads to the operator page and the hub's
//! settings and keeps its own space; an operator's staff link makes another account staff, who
//! sees the operator page, is told so, and changes nothing; taking the role away closes it
//! again. On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use super::operator::hub_on;
use crate::{commercial::tenancy::tests::tenants::Hosted, identity::accounts::roles::Role};

/// A person who signed up with an email and a password, as their browser's cookie.
async fn signed_up(hub: &Hosted, email: &str) -> (String, String) {
    let account = hub
        .accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    let token = hub.accounts.open_session(&account.id, None).await.unwrap();
    // The panel's own session beside it, as a staff member's sign-in opens it (ADR 0011).
    let staff = hub.accounts.open_staff_session(&account.id).await.unwrap();
    (account.id, format!("dg_session={token}; dg_staff={staff}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_role_link_makes_my_own_account_the_operator_and_staff_see_but_change_nothing() {
    let stores: Vec<Option<String>> = crate::engine::store::testing::empty_postgres()
        .await
        .into_iter()
        .map(Some)
        .collect();
    for store in stores {
        roles(or_skip!(hub_on(store.as_deref(), None))).await;
    }
}

async fn roles(hub: Hosted) {
    let (_, mine) = signed_up(&hub, "jesse@example.com").await;
    // Before: my account has no way to the operator page, which answers me as an unknown path.
    let (_, account) = Hosted::text(hub.get("/account", Some(&mine)).await).await;
    assert!(
        !account.contains("href=\"/cloud/customers/accounts\""),
        "{account}"
    );
    assert_eq!(
        hub.get("/operator", Some(&mine)).await.status().as_u16(),
        404
    );

    // The server's link (`devagotchi hub role-link`), opened signed in: the page asks, and the
    // post takes the role for this same account.
    let token = hub
        .accounts
        .issue_role_link(Role::Operator, "server")
        .await
        .unwrap();
    let (status, page) = Hosted::text(hub.get("/account/role", Some(&mine)).await).await;
    assert_eq!(status, 200, "{page}");
    assert!(
        page.contains("id=\"role-form\"") && page.contains("/assets/role.js"),
        "{page}"
    );
    let taken = hub
        .form("/account/role", Some(&mine), &[("token", &token)])
        .await;
    assert_eq!(taken.status().as_u16(), 303);
    assert_eq!(taken.headers()["location"], "/cloud/customers/accounts");

    // My own account now leads to the operator page and the hub's settings.
    let (_, account) = Hosted::text(hub.get("/account", Some(&mine)).await).await;
    assert!(
        account.contains("href=\"/cloud/customers/accounts\""),
        "{account}"
    );
    let (status, operator) = Hosted::text(hub.get("/operator", Some(&mine)).await).await;
    assert_eq!(status, 200, "{operator}");
    for expected in [
        "id=\"staff-title\"",
        "(you)",
        "id=\"make-staff\"",
        "id=\"make-operator\"",
    ] {
        assert!(operator.contains(expected), "{expected:?} in {operator}");
    }
    assert!(!operator.contains("id=\"staff-note\""), "{operator}");
    assert_eq!(hub.get("/admin", Some(&mine)).await.status().as_u16(), 200);

    // The link was spent.
    let (status, again) = Hosted::text(
        hub.form("/account/role", Some(&mine), &[("token", &token)])
            .await,
    )
    .await;
    assert_eq!(status, 409, "{again}");

    // A staff link from the operator page, shown once, taken by another account.
    let (status, made) = Hosted::text(
        hub.form("/operator/role-link", Some(&mine), &[("role", "staff")])
            .await,
    )
    .await;
    assert_eq!(status, 200, "{made}");
    let link = made
        .split("id=\"role-link\">")
        .nth(1)
        .and_then(|rest| rest.split('<').next())
        .unwrap_or_else(|| panic!("no link in {made}"));
    let staff_token = link.split('#').nth(1).unwrap().to_string();
    let (them, theirs) = signed_up(&hub, "staff@example.com").await;
    let taken = hub
        .form("/account/role", Some(&theirs), &[("token", &staff_token)])
        .await;
    assert_eq!(taken.status().as_u16(), 303);

    // Staff see the page and are told so; their account leads there; a change is refused.
    let (_, account) = Hosted::text(hub.get("/account", Some(&theirs)).await).await;
    assert!(
        account.contains("href=\"/cloud/customers/accounts\""),
        "{account}"
    );
    let (status, seen) = Hosted::text(hub.get("/operator", Some(&theirs)).await).await;
    assert_eq!(status, 200, "{seen}");
    assert!(
        seen.contains("id=\"staff-note\"") && !seen.contains("id=\"make-staff\""),
        "{seen}"
    );
    let (status, refused) = Hosted::text(
        hub.form(
            "/operator/role-link",
            Some(&theirs),
            &[("role", "operator")],
        )
        .await,
    )
    .await;
    assert_eq!(status, 403, "{refused}");
    assert!(refused.contains("Only an operator"), "{refused}");
    assert_ne!(
        hub.get("/admin", Some(&theirs)).await.status().as_u16(),
        200
    );
    // Reading changes nothing: staff read what everyone used, for the console's overview.
    assert_eq!(
        hub.get("/api/v1/tenancy/usage", Some(&theirs))
            .await
            .status()
            .as_u16(),
        200
    );

    // The operator takes the role away: the page is an unknown path to them again.
    let removed = hub
        .form(
            "/operator/role-remove",
            Some(&mine),
            &[("account", &them), ("role", "staff")],
        )
        .await;
    assert_eq!(removed.status().as_u16(), 303);
    assert_eq!(
        hub.get("/operator", Some(&theirs)).await.status().as_u16(),
        404
    );
    let (_, account) = Hosted::text(hub.get("/account", Some(&theirs)).await).await;
    assert!(
        !account.contains("href=\"/cloud/customers/accounts\""),
        "{account}"
    );

    // Signed out, the role link's page says to sign in or up first, and comes back.
    let (status, page) = Hosted::text(hub.get("/account/role", None).await).await;
    assert_eq!(status, 200, "{page}");
    assert!(
        page.contains("return_to=%2Faccount%2Frole") && !page.contains("id=\"role-form\""),
        "{page}"
    );
}
