//! Password reset by email over HTTP (ADR 0020): the same answer for any address, the link mailed
//! through the hub's mail server (a stand-in here), spent once for a new password that signs in,
//! every session ended; no mail server, no link.

use serde_json::json;

use super::{code, get, person, post};
use crate::clients::notify::mail::tests::stand_in::smtp;
use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};

/// The token in the mailed link, after `/reset#`.
fn token_in(mail: &str) -> String {
    let at = mail.find("/reset#").expect("the link in the mail") + "/reset#".len();
    mail[at..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_link_mailed_to_the_address_sets_a_new_password_once_and_ends_every_session() {
    let smtp = smtp::start("hub").await;
    // No user: the stand-in takes mail without signing in, and a user would need a password.
    let url = smtp.url.replace("hub@", "");
    let hub = or_skip!(hosted_with(None, move |_, _| {
        json!({ "auth": { "email": { "smtp_url": url, "from": "Hub <hub@hub.test>" } } })
    }));
    let made = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("ada", "ada@example.com", "eighteen_or_older") }),
        None,
    )
    .await;
    assert_eq!(made.status, 200, "{}", made.body);
    let rule = get(&hub, "/api/v1/identity/password-reset", None).await;
    assert_eq!(rule.body["mail"], true, "{}", rule.body);

    // Nobody and somebody get the same answer; only somebody gets mail.
    let nobody = post(
        &hub,
        "/api/v1/identity/password-reset/ask",
        json!({ "login": "nobody@example.com" }),
        None,
    )
    .await;
    let ada = post(
        &hub,
        "/api/v1/identity/password-reset/ask",
        json!({ "login": "ada" }),
        None,
    )
    .await;
    assert_eq!((nobody.status, &nobody.body), (ada.status, &ada.body));
    assert_eq!(ada.body["minutes"], 30);
    let received = mails(&smtp, 1).await;
    assert_eq!(received.len(), 1, "one mail, to the account that exists");
    assert_eq!(received[0].to, "ada@example.com");
    let token = token_in(&received[0].data);
    assert!(token.starts_with("dgl_"), "{}", received[0].data);
    assert!(
        !ada.body.to_string().contains(&token),
        "the link is never in an answer"
    );

    let weak = post(
        &hub,
        "/api/v1/identity/password-reset",
        json!({ "token": token, "password": "password1" }),
        None,
    )
    .await;
    assert_eq!((weak.status, code(&weak)), (400, "password_weak"));
    let done = post(
        &hub,
        "/api/v1/identity/password-reset",
        json!({ "token": token, "password": "the harbour lights at dawn" }),
        None,
    )
    .await;
    assert_eq!(done.status, 200, "{}", done.body);
    let session = get(&hub, "/api/v1/identity/session", Some(&made.cookies)).await;
    assert_eq!(session.body["signed_in"], false, "every session ended");
    let again = post(
        &hub,
        "/api/v1/identity/password-reset",
        json!({ "token": token, "password": "another long passphrase" }),
        None,
    )
    .await;
    assert_eq!((again.status, code(&again)), (400, "invalid_link"));
    let (status, _) = Hosted::text(
        hub.form(
            "/auth/password",
            None,
            &[("email", "ada"), ("password", "the harbour lights at dawn")],
        )
        .await,
    )
    .await;
    assert_eq!(status, 303, "the new password signs in");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_a_mail_server_there_is_no_link_and_the_page_says_so() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let rule = get(&hub, "/api/v1/identity/password-reset", None).await;
    assert_eq!(rule.body["mail"], false);
    let asked = post(
        &hub,
        "/api/v1/identity/password-reset/ask",
        json!({ "login": "ada@example.com" }),
        None,
    )
    .await;
    assert_eq!((asked.status, code(&asked)), (409, "no_mail"));
    let bad = post(
        &hub,
        "/api/v1/identity/password-reset",
        json!({ "token": "dgl_nothing", "password": "the harbour lights at dawn" }),
        None,
    )
    .await;
    assert_eq!((bad.status, code(&bad)), (400, "invalid_link"));
}
