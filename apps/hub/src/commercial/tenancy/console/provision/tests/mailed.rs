//! Customers › Add a customer on a hub that sends mail: the welcome, with what they receive, the
//! team's note, their offers and their link, is emailed to the person through the hub's mail
//! server (a stand-in here), and the invite made for them says it went by email.

use serde_json::json;

use super::{call, grace, token_in};
use crate::clients::notify::mail::tests::stand_in::smtp;
use crate::commercial::tenancy::tests::tenants::hosted_with;
use crate::commercial::tenancy::web::tests::operator::{operator_cookie, site_dir};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_welcome_is_emailed_to_the_person_with_their_link() {
    let smtp = smtp::start("hub").await;
    // No user: the stand-in takes mail without signing in, and a user would need a password.
    let url = smtp.url.replace("hub@", "");
    let Some(hub) = hosted_with(None, move |dir, _| {
        let site = site_dir(dir, None, |value| {
            value["plans"] = json!([
                { "id": "free", "name": "Free", "price": "Free", "default": true },
                { "id": "pro", "name": "Pro", "price": "Ask", "features": ["Every machine you run"] }
            ]);
        });
        json!({
            "site": { "dir": site.to_string_lossy() },
            "operators": ["github:42"],
            "auth": { "email": { "smtp_url": url, "from": "Hub <hub@hub.test>" } }
        })
    })
    .await
    else {
        return;
    };
    hub.sign_up("invite_only").await;
    let owner = operator_cookie(&hub).await;
    let (status, form) = call(&hub, "/api/v1/tenancy/customers", None, &owner).await;
    assert_eq!((status, &form["mail"]), (200, &json!(true)), "{form}");
    let (status, made) = call(
        &hub,
        "/api/v1/tenancy/customers",
        Some(grace("grace@example.com", 30)),
        &owner,
    )
    .await;
    assert_eq!(status, 200, "{made}");
    assert_eq!(made["mailed"], true, "{made}");
    let mut received = Vec::new();
    for _ in 0..100 {
        received = smtp.received.lock().unwrap().clone();
        if !received.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!(received.len(), 1, "one welcome, to her");
    assert_eq!(received[0].to, "grace@example.com");
    let mail = &received[0].data;
    for says in [
        "The Pro plan (Ask)",
        "Every machine you run",
        "Grace, this one is for you.",
        "20% off for life",
        "within 30 days",
    ] {
        assert!(mail.contains(says), "{says:?} is not in {mail}");
    }
    let link = made["link"].as_str().unwrap();
    assert_eq!(
        token_in(mail),
        token_in(link),
        "the link in the mail is hers"
    );
    let (_, invites) = call(&hub, "/api/v1/tenancy/invites", None, &owner).await;
    let invite = (invites["invites"].as_array().unwrap().iter())
        .find(|invite| invite["id"] == made["invite"])
        .unwrap();
    assert_eq!(invite["sent_via"], "email");
}
