//! Sign-up over HTTP (ADR 0020): every field every account says, the age a plan asks for, sign-ups
//! closed with only an invite letting someone in, Cloud Admin's invites, and the profile gate an
//! older account passes.

use serde_json::json;

use super::{code, get, person, post};
use crate::commercial::tenancy::tests::tenants::hosted_with;
use crate::commercial::tenancy::web::tests::operator::{hub_on, operator_cookie};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_signs_up_with_every_field_and_the_age_their_plan_asks() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let rule = get(&hub, "/api/v1/identity/sign-up", None).await;
    assert_eq!(rule.status, 200, "{}", rule.body);
    assert_eq!(rule.body["mode"], "open");
    assert_eq!(rule.body["age"], 16, "the default plan is the free one");

    let child = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("ada", "ada@example.com", "under_sixteen") }),
        None,
    )
    .await;
    assert_eq!((child.status, code(&child)), (400, "too_young"));
    assert!(
        child.body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("16 or older"),
        "{}",
        child.body
    );

    let made = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("ada", "ada@example.com", "sixteen_or_seventeen") }),
        None,
    )
    .await;
    assert_eq!(made.status, 200, "{}", made.body);
    assert_eq!(made.body["waiting"], false);
    let session = get(&hub, "/api/v1/identity/session", Some(&made.cookies)).await;
    assert_eq!(session.body["signed_in"], true);
    assert_eq!(session.body["needs_profile"], false);
    let taken = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("ada", "other@example.com", "eighteen_or_older") }),
        None,
    )
    .await;
    assert_eq!((taken.status, code(&taken)), (409, "username_taken"));

    // Closed: nobody new without an invite.
    hub.sign_up("invite_only").await;
    assert_eq!(
        get(&hub, "/api/v1/identity/sign-up", None).await.body["mode"],
        "closed"
    );
    let closed = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("grace", "grace@example.com", "eighteen_or_older") }),
        None,
    )
    .await;
    assert_eq!((closed.status, code(&closed)), (403, "sign_up_closed"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_invite_from_cloud_admin_lets_one_person_in_while_sign_ups_are_closed() {
    let hub = or_skip!(hub_on(None, None));
    let operator = operator_cookie(&hub).await;
    hub.sign_up("invite_only").await;

    let customer = post(
        &hub,
        "/api/v1/tenancy/invites",
        json!({ "label": "Grace", "uses": 1, "days": 7, "plan": null, "grant": null }),
        None,
    )
    .await;
    assert_eq!(customer.status, 404, "nobody but staff sees invites");
    let bad = post(
        &hub,
        "/api/v1/tenancy/invites",
        json!({ "label": "", "uses": 1, "days": 0, "plan": null, "grant": null }),
        Some(&operator),
    )
    .await;
    assert_eq!((bad.status, code(&bad)), (400, "invalid_invite"));
    let made = post(
        &hub,
        "/api/v1/tenancy/invites",
        json!({ "label": "Grace", "uses": 1, "days": 7, "plan": "pro",
                "grant": { "cohort": "early-adopters", "ends": "" } }),
        Some(&operator),
    )
    .await;
    assert_eq!(made.status, 200, "{}", made.body);
    let invite = made.body["code"].as_str().unwrap().to_string();
    let link = made.body["link"].as_str().unwrap();
    assert!(
        link.ends_with(&format!("/signup#invite={invite}")),
        "{link}"
    );
    assert_eq!(made.body["invite"]["state"], "live");

    let check = post(
        &hub,
        "/api/v1/identity/sign-up/invite",
        json!({ "code": invite }),
        None,
    )
    .await;
    assert_eq!(check.body["live"], true, "{}", check.body);
    assert_eq!(check.body["plan_name"], "Pro");
    assert_eq!(check.body["cohort"], "early-adopters");

    let grace = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("grace", "grace@example.com", "eighteen_or_older"),
                "invite": invite }),
        None,
    )
    .await;
    assert_eq!(grace.status, 200, "{}", grace.body);
    assert_eq!(
        grace.body["waiting"], false,
        "the invite lets her in at once"
    );
    let spent = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("alan", "alan@example.com", "eighteen_or_older"),
                "invite": invite }),
        None,
    )
    .await;
    assert_eq!((spent.status, code(&spent)), (400, "invite_invalid"));

    let listed = get(&hub, "/api/v1/tenancy/invites", Some(&operator)).await;
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert_eq!(listed.body["sign_up"], "closed");
    let row = &listed.body["invites"][0];
    assert_eq!(row["state"], "used_up");
    assert_eq!(row["used_by"][0]["username"], "grace");
    assert_eq!(row["hint"].as_str().unwrap().len(), 4);
    assert!(
        !listed.body.to_string().contains(&invite.replace('-', "")),
        "the code is never shown again"
    );

    let another = post(
        &hub,
        "/api/v1/tenancy/invites",
        json!({ "label": "", "uses": null, "days": 30, "plan": null, "grant": null }),
        Some(&operator),
    )
    .await;
    let id = another.body["invite"]["id"].as_str().unwrap().to_string();
    let revoked = post(
        &hub,
        "/api/v1/tenancy/invites/revoke",
        json!({ "id": id }),
        Some(&operator),
    )
    .await;
    assert_eq!(revoked.status, 200, "{}", revoked.body);
    // Found by its id: two invites made in the same second list in either order.
    let revoked_row = revoked.body["invites"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id.as_str())
        .unwrap();
    assert_eq!(revoked_row["state"], "revoked");
    let twice = post(
        &hub,
        "/api/v1/tenancy/invites/revoke",
        json!({ "id": id }),
        Some(&operator),
    )
    .await;
    assert_eq!((twice.status, code(&twice)), (400, "unknown_invite"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_older_account_is_sent_to_finish_and_finishes_with_every_field() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let old = hub
        .accounts
        .sign_up_password("old@example.com", "a long and unusual passphrase")
        .await
        .unwrap();
    let cookie = format!(
        "dg_session={}",
        hub.accounts.open_session(&old.id, None).await.unwrap()
    );
    let session = get(&hub, "/api/v1/identity/session", Some(&cookie)).await;
    assert_eq!(session.body["needs_profile"], true);
    let profile = get(&hub, "/api/v1/identity/profile", Some(&cookie)).await;
    assert_eq!(profile.body["age_required"], 16);
    assert_eq!(profile.body["age_attested"], false);

    let finish = |age: &str| {
        json!({ "username": "old-timer", "first_name": "Old", "last_name": "Timer",
                "email": null, "age": age })
    };
    let child = post(
        &hub,
        "/api/v1/identity/profile",
        finish("under_sixteen"),
        Some(&cookie),
    )
    .await;
    assert_eq!((child.status, code(&child)), (400, "too_young"));
    let done = post(
        &hub,
        "/api/v1/identity/profile",
        finish("sixteen_or_seventeen"),
        Some(&cookie),
    )
    .await;
    assert_eq!(done.status, 200, "{}", done.body);
    assert_eq!(done.body["first_name"], "Old");
    assert_eq!(done.body["age_attested"], true);
    let session = get(&hub, "/api/v1/identity/session", Some(&cookie)).await;
    assert_eq!(session.body["needs_profile"], false);
}
