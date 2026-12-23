//! A fresh claim link by email over HTTP (ADR 0020, amended 2026-12-23): the claim page learns
//! whether it can offer one, the link goes to the install's owner address whatever the request
//! carries, the answer never holds it, it claims the hub, a few an hour, and none once claimed.

use reqwest::header;
use serde_json::{Value, json};

use super::{code, get, post};
use crate::notify::mail::stub;
use crate::tenancy::tests::tenants::{Hosted, hosted_with};

const OWNER: &str = "owner@example.com";
const MAIL: &str = "/api/v1/identity/claim/mail";

/// A hosted hub that sends mail through `smtp`, unclaimed, its install naming no owner address.
async fn mailing(smtp: &stub::Stub) -> Option<Hosted> {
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

async fn mails(smtp: &stub::Stub, n: usize) -> Vec<stub::Received> {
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
    let smtp = stub::start("hub").await;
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

    // Whatever address the request names, the link goes to the owner's.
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
    let live = code_in(&received[0].data);
    assert_eq!(live.len(), 29, "{}", received[0].data);
    assert!(received[0].data.contains("60 minutes"));

    // The link from the email claims the hub; then nothing more is mailed.
    let claimed = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": live, "password": "correct horse battery staple" }),
        None,
    )
    .await;
    assert_eq!(claimed.status, 200, "{}", claimed.body);
    assert_eq!(claimed.body["mail"], Value::Null, "only while it is open");
    let after = post(&hub, MAIL, json!({}), None).await;
    assert_eq!((after.status, code(&after)), (409, "claimed"));
    assert_eq!(mails(&smtp, 2).await.len(), 1, "no mail once claimed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_few_an_hour_then_the_page_is_told_to_wait() {
    let smtp = stub::start("hub").await;
    let hub = or_skip!(mailing(&smtp));
    owned_by(&hub, OWNER);
    for _ in 0..crate::identity::accounts::claim::service::MAILS_PER_ADDRESS {
        let mailed = post(&hub, MAIL, json!({}), None).await;
        assert_eq!(mailed.status, 200, "{}", mailed.body);
    }
    let refused = post(&hub, MAIL, json!({}), None).await;
    assert_eq!((refused.status, code(&refused)), (429, "rate_limited"));
    assert!(
        refused.body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("newest email is the one that works")
    );
    let received = mails(&smtp, 3).await;
    assert_eq!(received.len(), 3);
    // Only the newest claims the hub.
    let oldest = code_in(&received[0].data);
    let newest = code_in(&received[2].data);
    let stale = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": oldest, "password": "correct horse battery staple" }),
        None,
    )
    .await;
    assert_eq!((stale.status, code(&stale)), (403, "wrong_code"));
    let claimed = post(
        &hub,
        "/api/v1/identity/claim",
        json!({ "code": newest, "password": "correct horse battery staple" }),
        None,
    )
    .await;
    assert_eq!(claimed.status, 200, "{}", claimed.body);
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
