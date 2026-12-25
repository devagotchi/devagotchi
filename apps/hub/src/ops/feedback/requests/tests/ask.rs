//! A visitor's request from the site's Talk to an expert page: kept and listed for staff, the hub's
//! owner told by email, the visitor shown what happens next; refused, the page again with what they
//! typed and the site's words for why, nothing kept; and the hour's limits.

use super::{OWNER, chain, filled, holding, hub, list, mail, received, send};
use crate::commercial::tenancy::tests::tenants::Hosted;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_visitors_request_is_kept_listed_for_staff_and_mailed_to_the_owner() {
    let stub = mail().await;
    let hub = or_skip!(hub(Some(&stub)));
    let (status, page) = Hosted::text(hub.get("/expert", None).await).await;
    assert_eq!(status, 200, "{page}");
    assert!(page.contains("<h1>Talk to an expert</h1>"), "{page}");
    assert!(
        page.contains("method=\"post\" action=\"/expert#expert-form\""),
        "{page}"
    );
    for kind in ["setup", "managed", "own_server", "question"] {
        assert!(page.contains(&format!("value=\"{kind}\"")), "{kind}");
    }
    assert!(!page.contains("<script"), "the page needs no script");

    let (status, location, _) = send(
        &hub,
        &filled(
            "managed",
            "Ada",
            "Please run a hub for me.\nI build with Claude.",
        ),
    )
    .await;
    assert_eq!((status, location.as_str()), (303, "/expert?sent=1"));
    let (_, sent) = Hosted::text(hub.get("/expert?sent=1", None).await).await;
    assert!(sent.contains("role=\"status\""), "{sent}");
    assert!(
        sent.contains("Thank you: your request is with us"),
        "{sent}"
    );
    assert!(!sent.contains("<form class=\"expert-form\""), "{sent}");

    // Staff who answer requests read it, as it was sent.
    let (_, support) = holding(&hub, "support@hub.test", "support").await;
    let (status, answer) = list(&hub, Some(&support)).await;
    assert_eq!(status, 200, "{answer}");
    let requests = answer["requests"].as_array().unwrap();
    assert_eq!(requests.len(), 1, "{answer}");
    let request = &requests[0];
    assert_eq!(request["kind"], "managed");
    assert_eq!(request["status"], "new");
    assert_eq!(request["name"], "Ada");
    assert_eq!(request["email"], "ada@example.org");
    assert_eq!(request["company"], "Analytical Engines");
    assert_eq!(request["builds"], "With Claude");
    assert_eq!(
        request["message"],
        "Please run a hub for me.\nI build with Claude."
    );
    assert!(request["id"].as_str().unwrap().starts_with("req_"));
    assert_eq!(answer["can_answer"], true);
    assert_eq!(answer["mail"], true);
    assert_eq!(answer["notifies"], true);

    // The owner is told, with where to answer it; the visitor's address is where a reply goes.
    let mails = received(&stub, 1).await;
    assert_eq!(mails.len(), 1, "one email, to the owner");
    assert!(mails[0].to.contains(OWNER), "{:?}", mails[0].to);
    assert!(
        mails[0]
            .data
            .contains("a request from Ada (A hub we run for you)"),
        "{}",
        mails[0].data
    );
    assert!(mails[0].data.contains("ada@example.org"));
    assert!(mails[0].data.contains("/cloud/requests/expert"));

    // One line on the chain, by the site, naming the request and its kind and never the visitor.
    let events = chain(&hub).await;
    let asked: Vec<_> = events
        .iter()
        .filter(|(_, event, _)| event == "feedback.requested")
        .collect();
    assert_eq!(asked.len(), 1, "{events:?}");
    let (actor, _, detail) = asked[0];
    assert_eq!(actor, "site");
    assert!(detail.contains(request["id"].as_str().unwrap()), "{detail}");
    assert!(detail.contains("managed"), "{detail}");
    for private in ["Ada", "ada@example.org", "Please run"] {
        assert!(!detail.contains(private), "{detail}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_request_shows_the_page_again_with_what_was_typed_and_keeps_nothing() {
    let hub = or_skip!(hub(None));
    // No kind chosen: the page again, the site's words for why, every value typed kept, escaped.
    let mut form = filled("", "<b>Ada</b>", "Help me \"start\".");
    let (status, _, page) = send(&hub, &form).await;
    assert_eq!(status, 400, "{page}");
    assert!(page.contains("role=\"alert\""), "{page}");
    assert!(
        page.contains("Choose what you would like help with."),
        "{page}"
    );
    assert!(page.contains("value=\"&lt;b&gt;Ada&lt;/b&gt;\""), "{page}");
    assert!(!page.contains("<b>Ada</b>"), "{page}");
    assert!(page.contains("Help me &quot;start&quot;."), "{page}");
    // No email address it can answer.
    form = filled("setup", "Ada", "Help");
    form[2] = ("email", "not an address");
    let (status, _, page) = send(&hub, &form).await;
    assert_eq!(status, 400);
    assert!(
        page.contains("That email address does not look right."),
        "{page}"
    );
    // Nothing said.
    let (status, _, page) = send(&hub, &filled("setup", "Ada", "  ")).await;
    assert_eq!(status, 400);
    assert!(page.contains("Tell us what you would like to do"), "{page}");
    // The field people never see, filled as programs fill every field.
    form = filled("setup", "Ada", "Help");
    form[6] = ("leave_empty", "https://spam.example");
    let (status, _, page) = send(&hub, &form).await;
    assert_eq!(status, 400);
    assert!(page.contains("the way programs fill forms"), "{page}");
    // From another site.
    let response = hub
        .http
        .post(format!("{}/expert", hub.url))
        .header(reqwest::header::ORIGIN, "https://elsewhere.example")
        .form(&filled("setup", "Ada", "Help"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 403);
    let cross = response.text().await.unwrap();
    // Escaped as every value is: the apostrophe is `&#39;`.
    assert!(
        cross.contains("only sends from this site&#39;s own page"),
        "{cross}"
    );

    let (_, admin) = holding(&hub, "admin@hub.test", "admin").await;
    let (_, answer) = list(&hub, Some(&admin)).await;
    assert_eq!(
        answer["requests"],
        serde_json::json!([]),
        "nothing was kept"
    );
    // Without mail, a request is only listed.
    assert_eq!(answer["mail"], false);
    assert_eq!(answer["notifies"], false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_address_sends_five_requests_an_hour() {
    let hub = or_skip!(hub(None));
    for n in 0..crate::ops::feedback::requests::service::PER_SOURCE_PER_HOUR {
        let message = format!("Request {n}");
        let (status, _, page) = send(&hub, &filled("question", "Ada", &message)).await;
        assert_eq!(status, 303, "{n}: {page}");
    }
    let (status, _, page) = send(&hub, &filled("question", "Ada", "One more")).await;
    assert_eq!(status, 429, "{page}");
    assert!(page.contains("Many requests were sent from here"), "{page}");
    assert!(page.contains("One more"), "what was typed is kept: {page}");
    let (_, admin) = holding(&hub, "admin@hub.test", "admin").await;
    let (_, answer) = list(&hub, Some(&admin)).await;
    assert_eq!(answer["requests"].as_array().unwrap().len(), 5);
}
