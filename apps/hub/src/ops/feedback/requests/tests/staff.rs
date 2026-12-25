//! Cloud Admin › Requests: who may read (`requests:read`) and answer or close (`requests:answer`)
//! the site's requests; a customer finds nothing, a stranger nothing either, staff without the
//! permission are told which one, and nothing changes from another site. An answer is kept once,
//! emailed to the visitor when asked (and only when the hub sends mail), and each change is one
//! line on the audit chain.

use serde_json::json;

use super::{
    chain, change, change_from, filled, holding, hub, list, mail, received, refused, send,
};

/// The id of the newest request.
async fn newest(hub: &crate::commercial::tenancy::tests::tenants::Hosted, cookie: &str) -> String {
    let (_, answer) = list(hub, Some(cookie)).await;
    answer["requests"][0]["id"].as_str().unwrap().to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_read_and_answer_requests_by_their_roles_and_nobody_else_sees_them() {
    let hub = or_skip!(hub(None));
    send(&hub, &filled("setup", "Ada", "Help me start.")).await;
    send(&hub, &filled("question", "Grace", "Is it for me?")).await;

    // A customer finds nothing; a stranger nothing either.
    let customer = hub
        .accounts
        .sign_up_password("customer@example.org", "a long enough password")
        .await
        .unwrap();
    let customer = format!(
        "dg_session={}",
        hub.accounts.open_session(&customer.id, None).await.unwrap()
    );
    refused(&list(&hub, Some(&customer)).await, 404, "not_found");
    refused(&list(&hub, None).await, 404, "not_found");
    let body = json!({ "id": "req_0000000000000000", "reply": "Hi", "mail": false });
    refused(
        &change(&hub, "answer", &customer, body.clone()).await,
        404,
        "not_found",
    );

    // Billing holds neither permission: it is told which it needs.
    let (_, billing) = holding(&hub, "billing@hub.test", "billing").await;
    let answer = list(&hub, Some(&billing)).await;
    refused(&answer, 403, "not_permitted");
    assert!(
        answer.1["error"]["message"]
            .as_str()
            .unwrap()
            .contains("requests:read")
    );

    // Read-only reads them and answers none.
    let (_, reader) = holding(&hub, "reader@hub.test", "read-only").await;
    let (status, answer) = list(&hub, Some(&reader)).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["requests"].as_array().unwrap().len(), 2);
    assert_eq!(answer["can_answer"], false);
    let id = newest(&hub, &reader).await;
    let body = json!({ "id": id, "reply": "Yes, it is.", "mail": false });
    let answer = change(&hub, "answer", &reader, body.clone()).await;
    refused(&answer, 403, "not_permitted");
    assert!(
        answer.1["error"]["message"]
            .as_str()
            .unwrap()
            .contains("requests:answer")
    );

    // Support answers: noted (it wrote back from its own mail), once.
    let (support_id, support) = holding(&hub, "support@hub.test", "support").await;
    let (status, changed) = change(&hub, "answer", &support, body.clone()).await;
    assert_eq!(status, 200, "{changed}");
    assert_eq!(
        changed["recorded"],
        format!("Noted the answer to the request {id}")
    );
    let answered = changed["answer"]["requests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|request| request["id"] == id.as_str())
        .unwrap()
        .clone();
    assert_eq!(answered["status"], "answered");
    assert_eq!(answered["reply"], "Yes, it is.");
    assert_eq!(answered["mailed"], false);
    // Who answered, by the name their account goes by (its id when it has none).
    let support_name = match hub.accounts.get(&support_id).await.unwrap() {
        Some(account) if !account.name.is_empty() => account.name,
        _ => support_id.clone(),
    };
    assert_eq!(answered["answered_by"], support_name.as_str());
    assert!(answered["answered_at"].as_u64().is_some());
    refused(
        &change(&hub, "answer", &support, body).await,
        409,
        "already_settled",
    );
    // An answer needs words, and a request that is kept.
    let empty = json!({ "id": id, "reply": "  ", "mail": false });
    refused(
        &change(&hub, "answer", &support, empty).await,
        400,
        "invalid_reply",
    );
    let unknown = json!({ "id": "req_ffffffffffffffff", "reply": "Hi", "mail": false });
    refused(
        &change(&hub, "answer", &support, unknown).await,
        404,
        "request_not_found",
    );

    // From another site nothing changes; from its own page the other one is closed.
    let other = list(&hub, Some(&support)).await.1["requests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|request| request["status"] == "new")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let elsewhere = change_from(
        &hub,
        "close",
        &support,
        "https://elsewhere.example",
        json!({ "id": other }),
    )
    .await;
    refused(&elsewhere, 403, "not_from_this_hub");
    let (status, closed) = change(&hub, "close", &support, json!({ "id": other })).await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(closed["recorded"], format!("Closed the request {other}"));
    // Without mail, an answer cannot go by email.
    send(&hub, &filled("setup", "Linus", "Set me up.")).await;
    let third = newest(&hub, &support).await;
    let by_mail = json!({ "id": third, "reply": "On it.", "mail": true });
    refused(
        &change(&hub, "answer", &support, by_mail).await,
        409,
        "no_mail",
    );

    // One line each on the chain, by who did it.
    let events = chain(&hub).await;
    let by = |event: &str| {
        events
            .iter()
            .filter(|(actor, name, _)| name == event && *actor == support_id)
            .count()
    };
    assert_eq!(by("feedback.answered"), 1, "{events:?}");
    assert_eq!(by("feedback.closed"), 1, "{events:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_by_email_reaches_the_visitor_and_is_kept_as_sent() {
    let stub = mail().await;
    let hub = or_skip!(hub(Some(&stub)));
    send(
        &hub,
        &filled("own_server", "Ada", "My server needs a domain."),
    )
    .await;
    // The owner's email about it.
    received(&stub, 1).await;
    let (_, support) = holding(&hub, "support@hub.test", "support").await;
    let id = newest(&hub, &support).await;
    let reply = "We can set the domain up with you this week.";
    let (status, changed) = change(
        &hub,
        "answer",
        &support,
        json!({ "id": id, "reply": reply, "mail": true }),
    )
    .await;
    assert_eq!(status, 200, "{changed}");
    assert_eq!(
        changed["recorded"],
        format!("Answered the request {id} by email")
    );
    assert_eq!(changed["answer"]["requests"][0]["mailed"], true);
    let mails = received(&stub, 2).await;
    assert_eq!(mails.len(), 2, "the owner's, then the visitor's");
    let to_visitor = &mails[1];
    assert!(
        to_visitor.to.contains("ada@example.org"),
        "{:?}",
        to_visitor.to
    );
    assert!(
        to_visitor.data.contains("Hello Ada,"),
        "{}",
        to_visitor.data
    );
    assert!(to_visitor.data.contains(reply), "{}", to_visitor.data);
    assert!(to_visitor.data.contains("My server needs a domain."));
}
