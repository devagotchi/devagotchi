//! The welcome page of a customer staff added over HTTP (POA&M 325): the link answers what it gives
//! (their address and first name, what they receive, the team's note, their offers, the shortest
//! password); a weak password is refused; their password signs the browser in and the profile gate
//! then asks their username and age attestation; the link works once, and an unknown, used or
//! expired one says only `invalid_link`.

use serde_json::json;

use super::{code, get, post};
use crate::commercial::tenancy::invites::model::{InviteMake, OfferDuration, OfferIn};
use crate::commercial::tenancy::web::tests::operator::hub_on;
use crate::identity::accounts::LinkPurpose;

/// The invite Cloud Admin makes for `email`: on Pro, with a note and an offer, live 7 days.
fn customer(email: &str) -> InviteMake {
    InviteMake {
        label: "Grace Hopper".into(),
        uses: Some(1),
        days: 7,
        plan: Some("pro".into()),
        grant: None,
        email: Some(email.into()),
        note: Some("Grace, this one is for you.".into()),
        offers: vec![OfferIn {
            percent_off: 20,
            duration: OfferDuration::Forever,
            months: None,
        }],
        address: None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_welcome_link_says_what_it_gives_then_signs_the_person_in_for_the_profile_gate() {
    let hub = or_skip!(hub_on(None, None));
    let made = hub
        .accounts
        .provision(
            &customer("grace@example.com"),
            "Grace",
            "Hopper",
            "acct_staff",
        )
        .await
        .unwrap();
    let token = made.token.clone();

    let check = post(
        &hub,
        "/api/v1/identity/join",
        json!({ "token": token }),
        None,
    )
    .await;
    assert_eq!(check.status, 200, "{}", check.body);
    let says = &check.body;
    assert_eq!(
        (&says["email"], &says["first_name"]),
        (&json!("grace@example.com"), &json!("Grace"))
    );
    assert_eq!(says["plan_name"], "Pro");
    assert_eq!(says["receives"][0], "The Pro plan (Ask)");
    assert_eq!(
        (&says["note"], &says["offers"]),
        (
            &json!("Grace, this one is for you."),
            &json!(["20% off for life"])
        )
    );
    assert_eq!(says["password_min"], 8);
    assert!(
        !says.to_string().contains(&token),
        "the link is never in an answer"
    );

    // Nothing but the link's own words for one that does not work.
    let unknown = post(
        &hub,
        "/api/v1/identity/join",
        json!({ "token": "dgl_nothing" }),
        None,
    )
    .await;
    assert_eq!((unknown.status, code(&unknown)), (400, "invalid_link"));
    assert!(
        unknown.body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Sign in")
    );

    let path = "/api/v1/identity/join/password";
    let weak = post(
        &hub,
        path,
        json!({ "token": token, "password": "password1" }),
        None,
    )
    .await;
    assert_eq!((weak.status, code(&weak)), (400, "password_weak"));
    let set = json!({ "token": token, "password": "the harbour lights at dawn" });
    let done = post(&hub, path, set.clone(), None).await;
    assert_eq!(done.status, 200, "{}", done.body);
    assert_eq!(done.body["next"], "/welcome");
    // Signed in as her, and the profile gate asks the rest of what every account says.
    let session = get(&hub, "/api/v1/identity/session", Some(&done.cookies)).await;
    assert_eq!(session.body["signed_in"], true, "{}", session.body);
    assert_eq!(session.body["needs_profile"], true, "{}", session.body);
    let profile = get(&hub, "/api/v1/identity/profile", Some(&done.cookies)).await;
    assert_eq!(profile.status, 200, "{}", profile.body);
    assert_eq!(profile.body["username"], serde_json::Value::Null);
    assert_eq!(profile.body["age_attested"], false);
    assert_eq!(
        (&profile.body["first_name"], &profile.body["last_name"]),
        (&json!("Grace"), &json!("Hopper"))
    );
    assert_eq!(profile.body["sign_in_email"], "grace@example.com");
    // Once.
    let again = post(&hub, path, set, None).await;
    assert_eq!((again.status, code(&again)), (400, "invalid_link"));
    let spent = post(
        &hub,
        "/api/v1/identity/join",
        json!({ "token": token }),
        None,
    )
    .await;
    assert_eq!((spent.status, code(&spent)), (400, "invalid_link"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_expired_welcome_link_is_refused_like_any_other() {
    let hub = or_skip!(hub_on(None, None));
    let made = hub
        .accounts
        .provision(
            &customer("ada@example.com"),
            "Ada",
            "Lovelace",
            "acct_staff",
        )
        .await
        .unwrap();
    // Seven days on, the link has ended: the store says so at its end, and the page the same.
    let ended = hub
        .accounts
        .check_link_at(LinkPurpose::Welcome, &made.token, made.expires_at)
        .await;
    assert_eq!(ended.unwrap_err().code, "invalid_link");
    // Its days run out: the link's end moved to the past, under the API.
    sqlx::query("UPDATE devagotchi.auth_links SET expires_at = 1 WHERE account = $1")
        .bind(&made.account.id)
        .execute(hub.accounts.store().admin())
        .await
        .unwrap();
    let check = post(
        &hub,
        "/api/v1/identity/join",
        json!({ "token": made.token }),
        None,
    )
    .await;
    assert_eq!((check.status, code(&check)), (400, "invalid_link"));
    let set = json!({ "token": made.token, "password": "the harbour lights at dawn" });
    let late = post(&hub, "/api/v1/identity/join/password", set, None).await;
    assert_eq!((late.status, code(&late)), (400, "invalid_link"));
}
