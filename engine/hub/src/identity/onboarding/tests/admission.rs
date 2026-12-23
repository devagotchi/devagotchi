//! Who may sign up, read once (`tenancy::access::Admission`) and said the same everywhere: the
//! sign-in page's Sign-up tab, the landing's sign-up buttons, the app's sign-up page and the
//! service card offer a sign-up only where the engine then takes it (the gates inventory of
//! 2026-12-22, gap 2: the tab was offered by the edition while sign-ups were closed).

use serde_json::json;

use super::{code, get, person, post};
use crate::site::SignUp;
use crate::tenancy::access::Admission;
use crate::tenancy::tests::tenants::{Hosted, hosted_with};

#[test]
fn a_hub_that_takes_no_strangers_has_no_sign_up_whatever_the_rule_says() {
    for rule in [SignUp::Open, SignUp::EarlyAccess, SignUp::Closed] {
        assert_eq!(Admission::from_parts(false, rule), Admission::Nobody);
    }
    assert_eq!(Admission::Nobody.as_str(), "none");
    assert!(!Admission::Nobody.takes_sign_ups());
}

#[test]
fn closed_sign_ups_are_invite_only_and_the_others_take_anyone() {
    let invite = Admission::from_parts(true, SignUp::Closed);
    assert_eq!((invite, invite.as_str()), (Admission::InviteOnly, "closed"));
    assert!(invite.takes_sign_ups() && invite.needs_invite());
    for (rule, admission) in [
        (SignUp::EarlyAccess, Admission::WaitingList),
        (SignUp::Open, Admission::Open),
    ] {
        let found = Admission::from_parts(true, rule);
        assert_eq!((found, found.as_str()), (admission, rule.as_str()));
        assert!(found.takes_sign_ups() && !found.needs_invite());
    }
}

fn set_rule(hub: &Hosted, rule: &str) {
    let mut live = hub.config.live();
    live.sign_up = rule.into();
    hub.config.live_handle().replace(live);
}

async fn page(hub: &Hosted, path: &str) -> (u16, String) {
    Hosted::text(hub.get(path, None).await).await
}

fn location(response: &reqwest::Response) -> String {
    response.headers()[reqwest::header::LOCATION]
        .to_str()
        .unwrap()
        .to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_page_offers_a_sign_up_only_as_the_engine_takes_it() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let back = "/oauth/authorize?client_id=c";

    // Invite only: "Have an invite?", which opens the app's page with its code field, on an AI
    // app's way back too; this page's own form refuses; the landing's buttons say the same.
    set_rule(&hub, "closed");
    let (_, login) = page(&hub, "/auth/login").await;
    assert!(login.contains(">Have an invite?</a>"), "{login}");
    assert!(!login.contains(">Sign up</a>"), "{login}");
    let alone = hub.get("/auth/login?tab=up", None).await;
    assert_eq!(
        (alone.status().as_u16(), location(&alone)),
        (303, "/signup".into())
    );
    let way_back = hub
        .get(
            &format!("/auth/login?tab=up&return_to={}", crate::web::encode(back)),
            None,
        )
        .await;
    assert_eq!(
        location(&way_back),
        format!("/signup?return_to={}", crate::web::encode(back))
    );
    let (status, refused) = Hosted::text(
        hub.form(
            "/auth/password/new",
            None,
            &[
                ("email", "stranger@example.com"),
                ("password", "a long password here"),
            ],
        )
        .await,
    )
    .await;
    assert_eq!(status, 403, "{refused}");
    assert!(refused.contains("Sign-ups here are by invite"), "{refused}");
    let (_, landing) = page(&hub, "/").await;
    assert!(
        landing.contains("href=\"/auth/login?tab=up\">Have an invite?</a>"),
        "{landing}"
    );
    assert!(!landing.contains("Start for free</a>"), "{landing}");
    let answer = get(&hub, "/api/v1/identity/sign-up", None).await;
    assert_eq!(answer.body["mode"], "closed");
    let card = get(&hub, "/.well-known/devagotchi.json", None).await;
    assert_eq!(card.body["sign_up"], "closed");

    // A waiting list: "Sign up" on this page's form; the landing asks to join the list.
    set_rule(&hub, "early_access");
    let (_, login) = page(&hub, "/auth/login").await;
    assert!(
        login.contains(">Sign up</a>") && !login.contains("Have an invite?"),
        "{login}"
    );
    let (_, landing) = page(&hub, "/").await;
    assert!(landing.contains(">Join the waiting list</a>"), "{landing}");

    // Open: "Sign up"; a sign-up alone is the app's page, one on an AI app's way back this form.
    set_rule(&hub, "open");
    let (_, login) = page(&hub, "/auth/login").await;
    assert!(login.contains(">Sign up</a>"), "{login}");
    let alone = hub.get("/auth/login?tab=up", None).await;
    assert_eq!(location(&alone), "/signup");
    let (_, form) = page(
        &hub,
        &format!("/auth/login?tab=up&return_to={}", crate::web::encode(back)),
    )
    .await;
    assert!(form.contains("action=\"/auth/password/new\""), "{form}");
    let (_, landing) = page(&hub, "/").await;
    assert!(
        landing.contains("href=\"/auth/login?tab=up\">Start for free</a>"),
        "{landing}"
    );
    assert_eq!(
        get(&hub, "/api/v1/identity/sign-up", None).await.body["mode"],
        "open"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_invited_sign_up_goes_on_where_the_ai_apps_way_back_goes() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    set_rule(&hub, "open");
    let back = "/oauth/authorize?client_id=c&state=s1";
    let made = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("ada", "ada@example.com", "eighteen_or_older"), "return_to": back }),
        None,
    )
    .await;
    assert_eq!(
        (made.status, made.body["next"].as_str()),
        (200, Some(back)),
        "{}",
        made.body
    );
    // Only this hub's own paths: anywhere else is the hub's root.
    let elsewhere = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("grace", "grace@example.com", "eighteen_or_older"),
                "return_to": "https://elsewhere.example/" }),
        None,
    )
    .await;
    assert_eq!(elsewhere.body["next"], "/", "{}", elsewhere.body);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hub_that_takes_no_strangers_offers_no_sign_up_anywhere() {
    let hub = or_skip!(hosted_with(
        None,
        |_, _| json!({ "tenancy": { "mode": "single" } })
    ));
    let answer = get(&hub, "/api/v1/identity/sign-up", None).await;
    assert_eq!(answer.body["mode"], "none");
    let card = get(&hub, "/.well-known/devagotchi.json", None).await;
    assert!(
        card.body.get("sign_up").is_none_or(|rule| rule.is_null()),
        "{}",
        card.body
    );
    let refused = post(
        &hub,
        "/api/v1/identity/sign-up",
        json!({ "person": person("ada", "ada@example.com", "eighteen_or_older") }),
        None,
    )
    .await;
    assert_eq!(code(&refused), "sign_up_closed", "{}", refused.body);
    let (status, _) = Hosted::text(
        hub.form(
            "/auth/password/new",
            None,
            &[
                ("email", "stranger@example.com"),
                ("password", "a long password here"),
            ],
        )
        .await,
    )
    .await;
    assert_eq!(status, 404);
    let (_, landing) = page(&hub, "/").await;
    assert!(!landing.contains("tab=up"), "{landing}");
}
