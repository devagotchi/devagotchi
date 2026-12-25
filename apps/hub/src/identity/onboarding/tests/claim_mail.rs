//! A fresh claim link by email over HTTP (ADR 0020, amended 2026-12-23): the claim page learns
//! whether it can offer one, the link goes to the install's owner address whatever the request
//! carries, the answer never holds it, the link the installing AI pasted keeps working when a
//! stranger asks, three live at most, any one claims the hub and spends the rest, and none once
//! claimed.

use reqwest::header;
use serde_json::{Value, json};

use super::{code, get, post};
use crate::clients::notify::mail::tests::stand_in::smtp;
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};

const OWNER: &str = "owner@example.com";
const MAIL: &str = "/api/v1/identity/claim/mail";

/// A hosted hub that sends mail through `smtp`, unclaimed, its install naming no owner address.
async fn mailing(smtp: &smtp::Stub) -> Option<Hosted> {
    // No user: the stand-in takes mail without signing in, and a user would need a password.
    let url = smtp.url.replace("hub@", "");
    hosted_with(None, move |_, _| {
        json!({ "auth": { "email": { "smtp_url": url, "from": "Hub <hub@hub.test>" } } })
    })
    .await
}

/// The install naming `email` as its owner's address (`identity.owner_email`).
fn owned_by(hub: &Hosted, email: &str) {
    let live = hub.config.live_handle();
    let mut settings = live.get();
    settings.owner_email = email.to_string();
    live.replace(settings);
}

async fn mails(smtp: &smtp::Stub, n: usize) -> Vec<smtp::Received> {
    for _ in 0..100 {
        let received = smtp.received.lock().unwrap().clone();
        if received.len() >= n {
            return received;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    smtp.received.lock().unwrap().clone()
}

/// The code in a mailed link, after `/claim#`.
fn code_in(mail: &str) -> String {
    let at = mail.find("/claim#").expect("the link in the mail") + "/claim#".len();
    mail[at..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect()
}

fn mail_state(answer: &Value) -> Value {
    answer["mail"].clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fresh_link_goes_only_to_the_owner_address_and_claims_the_hub() {
    let smtp = smtp::start("hub").await;
    let hub = or_skip!(mailing(&smtp));

    // No owner address: the page is told so before anyone asks, and the endpoint refuses.
    let open = get(&hub, "/api/v1/identity/claim", None).await;
    assert_eq!(open.body["state"], "open", "{}", open.body);
    assert_eq!(
        mail_state(&open.body),
        json!({ "owner_email": false, "mail": true, "minutes": 60 })
    );
    let none = post(&hub, MAIL, json!({}), None).await;
    assert_eq!((none.status, code(&none)), (409, "no_owner_email"));
    assert!(
        none.body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("--owner-email")
    );

    owned_by(&hub, OWNER);
    let ready = get(&hub, "/api/v1/identity/claim", None).await;
    assert_eq!(
        mail_state(&ready.body),
        json!({ "owner_email": true, "mail": true, "minutes": 60 })
    );
    assert!(
        !ready.body.to_string().contains(OWNER),
        "the owner's address is never in an answer"
    );

    // Only this hub's own page asks.
    let foreign = hub
        .http
        .post(format!("{}{MAIL}", hub.url))
        .header(header::ORIGIN, "https://elsewhere.example")
        .send()
        .await
        .unwrap();
    assert_eq!(foreign.status().as_u16(), 403);

    // The link the installing AI pasted to the owner, live.
    let pasted = hub.accounts.issue_claim_code().await.unwrap().unwrap().code;

    // A stranger asks; whatever address the request names, the link goes to the owner's.
    let mailed = post(
        &hub,
        MAIL,
        json!({ "to": "mallory@example.com", "email": "mallory@example.com" }),
        None,
    )
    .await;
    assert_eq!(mailed.status, 200, "{}", mailed.body);
    assert_eq!(
        mailed.body,
        json!({ "minutes": 60 }),
        "says only that one is on its way"
    );
    let received = mails(&smtp, 1).await;
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].to, OWNER);
    let emailed = code_in(&received[0].data);
    assert_eq!(emailed.len(), 29, "{}", received[0].data);
    assert_ne!(emailed, pasted);
    assert!(received[0].data.contains("60 minutes"));

    // The stranger ended nothing: the pasted link claims the hub, and spends the emailed one.
    let claimed = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": pasted, "password": "correct horse battery staple" }),
        None,
    )
    .await;
    assert_eq!(claimed.status, 200, "{}", claimed.body);
    assert_eq!(claimed.body["mail"], Value::Null, "only while it is open");
    let spent = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": emailed, "password": "correct horse battery staple" }),
        None,
    )
    .await;
    assert_eq!((spent.status, code(&spent)), (409, "claimed"));
    let after = post(&hub, MAIL, json!({}), None).await;
    assert_eq!((after.status, code(&after)), (409, "claimed"));
    assert_eq!(mails(&smtp, 2).await.len(), 1, "no mail once claimed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn three_asks_then_one_is_already_on_its_way_and_any_one_claims() {
    let smtp = smtp::start("hub").await;
    let hub = or_skip!(mailing(&smtp));
    owned_by(&hub, OWNER);
    // No link live (the pasted one expired): three asks, each its own link.
    for _ in 0..crate::identity::accounts::claim::service::LIVE_MAX {
        let mailed = post(&hub, MAIL, json!({}), None).await;
        assert_eq!(mailed.status, 200, "{}", mailed.body);
    }
    let refused = post(&hub, MAIL, json!({}), None).await;
    assert_eq!((refused.status, code(&refused)), (429, "already_sent"));
    assert!(
        refused.body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("already on its way")
    );
    let received = mails(&smtp, 3).await;
    assert_eq!(received.len(), 3, "the refused ask sent nothing");
    assert!(received.iter().all(|mail| mail.to == OWNER));
    // Any one claims the hub (the oldest here), and spends the others.
    let codes: Vec<String> = received.iter().map(|mail| code_in(&mail.data)).collect();
    let claimed = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": codes[0], "password": "correct horse battery staple" }),
        None,
    )
    .await;
    assert_eq!(claimed.status, 200, "{}", claimed.body);
    for other in &codes[1..] {
        let spent = post(
            &hub,
            "/api/v1/identity/claim",
            json!({ "code": other, "password": "correct horse battery staple" }),
            None,
        )
        .await;
        assert_eq!((spent.status, code(&spent)), (409, "claimed"));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_mail_the_page_says_what_it_needs() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    owned_by(&hub, OWNER);
    let open = get(&hub, "/api/v1/identity/claim", None).await;
    assert_eq!(
        mail_state(&open.body),
        json!({ "owner_email": true, "mail": false, "minutes": 60 })
    );
    let refused = post(&hub, MAIL, json!({}), None).await;
    assert_eq!((refused.status, code(&refused)), (409, "no_mail"));
}
