//! What people do is in the hub's log (POA&M 194): a session of the acts that change state on a
//! hosted hub (a sign-up waiting, let in, an invite made and used, a sign-in, the sign-up rule
//! changed, a role granted, a machine joined) writes one `info` line each, `act` with its kind,
//! the ids involved and the id of the request that did it, as the hub's log writes it
//! (`devagotchi_diagnostics::logs::line`): never a password, an invite's code or an email
//! address. Through the whole router, on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`).

use std::sync::{Arc, Mutex};

use reqwest::header;
use serde_json::{Map, Value, json};
use tracing_subscriber::layer::{Context, SubscriberExt};

use super::hosted::{Hosted, set_cookie};
use crate::commercial::tenancy::web::tests::operator::{hub_on, operator_cookie};

/// Every line the hub logs, as its log file has it.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<Map<String, Value>>>>);

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Lines {
    fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
        if event.metadata().target() == "hub" {
            let line = devagotchi_diagnostics::logs::line("hub", event);
            self.0.lock().unwrap().push(line);
        }
    }
}

impl Lines {
    /// The `act` lines of `kind`.
    fn acts(&self, kind: &str) -> Vec<Map<String, Value>> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line["message"] == "act" && line["kind"] == kind)
            .cloned()
            .collect()
    }

    /// The `act` line of `kind` the request `request` wrote (an act on two chains, the space's and
    /// the hub's, writes one on each: `tenant` picks the space's).
    fn of(&self, kind: &str, request: &str) -> Map<String, Value> {
        self.of_in(kind, request, None)
    }

    fn of_in(&self, kind: &str, request: &str, tenant: Option<&str>) -> Map<String, Value> {
        let found: Vec<_> = self
            .acts(kind)
            .into_iter()
            .filter(|line| line.get("request_id") == Some(&Value::from(request)))
            .filter(|line| tenant.is_none_or(|tenant| line["tenant"] == tenant))
            .collect();
        assert_eq!(
            found.len(),
            1,
            "one {kind} line for {request}: {:#?}",
            self.0.lock().unwrap()
        );
        let line = found.into_iter().next().unwrap();
        assert_eq!(line["level"], "info", "{line:?}");
        line
    }
}

const PASSWORD: &str = "the harbour lights at dawn";

/// A request as the hub's own page makes it, named `request` (a trusted caller names its id).
async fn send(
    hub: &Hosted,
    request: &str,
    path: &str,
    cookie: Option<&str>,
    body: Value,
) -> reqwest::Response {
    let mut call = hub
        .http
        .post(format!("{}{path}", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header("sec-fetch-site", "same-origin")
        .header("x-request-id", request)
        .json(&body);
    if let Some(cookie) = cookie {
        call = call.header(header::COOKIE, cookie);
    }
    let answer = call.send().await.unwrap();
    assert_eq!(
        answer.headers()["x-request-id"],
        request,
        "the hub kept its id"
    );
    answer
}

fn person(username: &str) -> Value {
    json!({
        "username": username, "email": format!("{username}@example.com"),
        "first_name": "Grace", "last_name": "Hopper",
        "password": PASSWORD, "age": "eighteen_or_older",
    })
}

#[tokio::test]
async fn a_session_of_acts_writes_one_line_each_with_its_request_id_and_ids() {
    let lines = Lines::default();
    let _default =
        tracing::subscriber::set_default(tracing_subscriber::registry().with(lines.clone()));
    // A scoped subscriber is asked only on the thread a callsite is first reached on; a second
    // one, kept alive, makes tracing ask every subscriber (as `ops/observe`'s test does).
    let _second = tracing::Dispatch::new(tracing_subscriber::registry());
    tracing::callsite::rebuild_interest_cache();
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let operator = operator_cookie(&hub).await;

    // A sign-up while the rule is the waiting list: its space made, waiting, its session opened.
    let signed = send(
        &hub,
        "r-0000000000000001",
        "/api/v1/identity/sign-up",
        None,
        json!({ "person": person("grace"), "invite": null }),
    )
    .await;
    assert_eq!(signed.status(), 200, "{}", signed.text().await.unwrap());
    let made = lines.of("account.created", "r-0000000000000001");
    let tenant = made["tenant"].as_str().unwrap().to_string();
    let grace = made["actor"].as_str().unwrap().to_string();
    assert!(
        tenant.starts_with("t-") && grace.starts_with("acct_"),
        "{made:?}"
    );
    assert_eq!(
        lines.of("tenant.created", "r-0000000000000001")["tenant"],
        tenant.as_str()
    );
    let opened = lines.of("session.opened", "r-0000000000000001");
    assert_eq!(
        (opened["tenant"].as_str(), opened["actor"].as_str()),
        (Some(tenant.as_str()), Some(grace.as_str()))
    );

    // Let in by an operator.
    let admitted = send(
        &hub,
        "r-0000000000000002",
        "/api/v1/tenancy/admit",
        Some(&operator),
        json!({ "tenants": [tenant], "plan": null }),
    )
    .await;
    assert_eq!(admitted.status(), 200, "{}", admitted.text().await.unwrap());
    lines.of_in("tenant.admitted", "r-0000000000000002", Some(&tenant));

    // An invite made, then used by a second person, who is in at once.
    let invite = send(
        &hub,
        "r-0000000000000003",
        "/api/v1/tenancy/invites",
        Some(&operator),
        json!({ "label": "For Hedy", "uses": 1, "days": 7, "plan": null, "grant": null }),
    )
    .await;
    assert_eq!(invite.status(), 200);
    let invite: Value = invite.json().await.unwrap();
    let (code, id) = (
        invite["code"].as_str().unwrap(),
        invite["invite"]["id"].as_str().unwrap(),
    );
    let made = lines.of("invite.made", "r-0000000000000003");
    assert!(
        made["detail"].as_str().unwrap().contains(id),
        "the invite by its id: {made:?}"
    );
    let hedy = send(
        &hub,
        "r-0000000000000004",
        "/api/v1/identity/sign-up",
        None,
        json!({ "person": person("hedy"), "invite": code }),
    )
    .await;
    assert_eq!(hedy.status(), 200, "{}", hedy.text().await.unwrap());
    let used = lines.of("invite.used", "r-0000000000000004");
    assert!(used["detail"].as_str().unwrap().contains(id), "{used:?}");
    lines.of("account.created", "r-0000000000000004");

    // A sign-in with the password.
    let signed_in = hub
        .http
        .post(format!("{}/auth/password", hub.url))
        .header(header::ORIGIN, &hub.url)
        .header("x-request-id", "r-0000000000000005")
        .form(&[
            ("email", "grace@example.com"),
            ("password", PASSWORD),
            ("return_to", "/"),
        ])
        .send()
        .await
        .unwrap();
    assert!(set_cookie(&signed_in, "dg_session").is_some(), "signed in");
    assert_eq!(
        lines.of("session.opened", "r-0000000000000005")["actor"],
        grace.as_str()
    );

    // The sign-up rule changed (the flag `tenancy.sign_up`), and a staff role granted.
    let rule = send(
        &hub,
        "r-0000000000000006",
        "/api/v1/tenancy/sign-up",
        Some(&operator),
        json!({ "mode": "open" }),
    )
    .await;
    assert_eq!(rule.status(), 200, "{}", rule.text().await.unwrap());
    assert!(
        lines.of("flags.changed", "r-0000000000000006")["detail"]
            .as_str()
            .unwrap()
            .contains("tenancy.sign_up")
    );
    let granted = send(
        &hub,
        "r-0000000000000007",
        "/api/v1/authz/grant",
        Some(&operator),
        json!({ "account": grace, "role": "support" }),
    )
    .await;
    assert_eq!(granted.status(), 200, "{}", granted.text().await.unwrap());
    let line = lines.of("authz.granted", "r-0000000000000007");
    assert!(
        line["detail"].as_str().unwrap().contains(&grace),
        "{line:?}"
    );

    // A machine joined with a code its owner was given (as the link does, out of a request).
    let join = hub.hub.links.issue_owned_code(&grace, "lab").await.unwrap();
    hub.hub
        .links
        .enroll_owned("lab", &join, "a-public-key")
        .await
        .unwrap();
    let joined = lines.acts("link.enroll");
    assert_eq!(joined.len(), 1, "{joined:?}");
    assert_eq!(
        (joined[0]["machine"].as_str(), joined[0]["actor"].as_str()),
        (Some("lab"), Some(grace.as_str()))
    );
    assert_eq!(lines.acts("link.code_issued").len(), 1);

    // Nothing secret, and no email address, in any line.
    let all = serde_json::to_string(&*lines.0.lock().unwrap()).unwrap();
    for secret in [PASSWORD, code, &join, "@example.com"] {
        assert!(!all.contains(secret), "{secret:?} reached the log: {all}");
    }
}
