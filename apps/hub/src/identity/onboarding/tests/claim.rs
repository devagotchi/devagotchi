//! The claim over HTTP (ADR 0020): the code and the built-in account's password, then the master
//! account (what staff need, no customer field, landing in Cloud Admin's setup guide), then each
//! signs in; the code works once and the built-in account's sign-ins are shown to Cloud Admin.

use serde_json::json;

use super::{code, get, operator, person, post};
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};

const BUILTIN_PASSWORD: &str = "correct horse battery staple";

async fn fresh() -> Option<Hosted> {
    hosted_with(None, |_, _| json!({})).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_claim_sets_the_built_in_password_then_the_master_account_signs_in_both_ways() {
    let hub = or_skip!(fresh());
    let open = get(&hub, "/api/v1/identity/claim", None).await;
    assert_eq!(open.status, 200, "{}", open.body);
    assert_eq!(open.body["state"], "open");
    assert_eq!(open.body["builtin_username"], "admin");

    let wrong = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": "0000-0000-0000-0000-0000-0000", "password": BUILTIN_PASSWORD }),
        None,
    )
    .await;
    assert_eq!((wrong.status, code(&wrong)), (403, "wrong_code"));

    let live = hub.accounts.issue_claim_code().await.unwrap().unwrap().code;
    let weak = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": live, "password": "password123" }),
        None,
    )
    .await;
    assert_eq!((weak.status, code(&weak)), (400, "password_weak"));

    let claimed = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": live, "password": BUILTIN_PASSWORD }),
        None,
    )
    .await;
    assert_eq!(claimed.status, 200, "{}", claimed.body);
    assert_eq!(claimed.body["state"], "master");
    let builtin = claimed.cookies.clone();
    assert!(
        builtin.contains("dg_session="),
        "signed in as the built-in account"
    );
    let session = get(&hub, "/api/v1/identity/session", Some(&builtin)).await;
    assert_eq!(session.body["builtin"], true);
    assert_eq!(session.body["needs_profile"], false);
    assert_eq!(
        get(&hub, "/api/v1/identity/claim", Some(&builtin))
            .await
            .body["state"],
        "master"
    );

    // The code worked once.
    let again = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": live, "password": BUILTIN_PASSWORD }),
        None,
    )
    .await;
    assert_eq!((again.status, code(&again)), (409, "claimed"));

    // The master account, signed in as the built-in account: what staff need and no customer
    // field (ADR 0020, amended 2026-12-25); a form that sends an age is refused.
    let signed_out = post(
        &hub,
        "/api/v1/identity/master",
        operator("ada", "ada@example.com"),
        None,
    )
    .await;
    assert_eq!(
        (signed_out.status, code(&signed_out)),
        (401, "sign_in_required")
    );
    let with_age = post(
        &hub,
        "/api/v1/identity/master",
        person("ada", "ada@example.com", "eighteen_or_older"),
        Some(&builtin),
    )
    .await;
    assert_eq!(
        (with_age.status, code(&with_age)),
        (400, "invalid_request"),
        "the claim asks no age: {}",
        with_age.body
    );
    let made = post(
        &hub,
        "/api/v1/identity/master",
        operator("ada", "ada@example.com"),
        Some(&builtin),
    )
    .await;
    assert_eq!(made.status, 200, "{}", made.body);
    assert_eq!(made.body["username"], "ada");
    assert_eq!(
        made.body["next"], "/cloud/overview/setup",
        "the claim lands in Cloud Admin's setup guide"
    );
    let master = made.cookies.clone();
    let session = get(&hub, "/api/v1/identity/session", Some(&master)).await;
    assert_eq!(session.body["signed_in"], true);
    assert_eq!(session.body["builtin"], false);
    assert_eq!(session.body["needs_profile"], false);
    assert_eq!(
        session.body["staff"], true,
        "the master account runs the hub"
    );
    assert_eq!(
        get(&hub, "/api/v1/identity/claim", Some(&master))
            .await
            .body["state"],
        "done"
    );
    assert_eq!(
        get(&hub, "/api/v1/identity/session", Some(&builtin))
            .await
            .body["signed_in"],
        false,
        "the built-in account's session in that browser ended"
    );
    let not_builtin = post(
        &hub,
        "/api/v1/identity/master",
        operator("grace", "grace@example.com"),
        Some(&master),
    )
    .await;
    assert_eq!(
        (not_builtin.status, code(&not_builtin)),
        (403, "not_builtin")
    );

    // Each signs in with the password: the master by its username or its email, the built-in
    // account by `admin`.
    for login in ["ada", "ADA@example.com"] {
        let (status, _) = Hosted::text(
            hub.form(
                "/auth/password",
                None,
                &[
                    ("email", login),
                    ("password", "a long and unusual passphrase"),
                ],
            )
            .await,
        )
        .await;
        assert_eq!(status, 303, "{login} signs in");
    }
    let (status, _) = Hosted::text(
        hub.form(
            "/auth/password",
            None,
            &[("email", "admin"), ("password", BUILTIN_PASSWORD)],
        )
        .await,
    )
    .await;
    assert_eq!(status, 303, "the built-in account signs in");

    // Cloud Admin sees the built-in account's sign-ins: the claim's and the sign-in page's.
    let shown = get(&hub, "/api/v1/identity/builtin", Some(&master)).await;
    assert_eq!(shown.status, 200, "{}", shown.body);
    assert_eq!(shown.body["exists"], true);
    assert_eq!(shown.body["sign_ins"].as_array().unwrap().len(), 2);
    let customer = get(&hub, "/api/v1/identity/builtin", None).await;
    assert_eq!(customer.status, 404);
}
