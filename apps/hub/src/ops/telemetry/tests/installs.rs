//! What Installs adds up from the reports kept: installs by their random id, active over the
//! last day, week and month, new ones, their latest build, channel, platform and edition, the
//! days over time, the tools and errors, one row an install; and who may read it.

use serde_json::json;

use super::super::installs::service::installs;
use super::super::model::{Made, make};
use super::super::*;
use super::{ORIGIN, making, tools};

const NOW: u64 = 1_766_400_000;
fn day(back: u64) -> String {
    day_of(NOW - back * DAY)
}

/// A report of install `hub` (its digit repeated), `back` days ago, on `build`.
fn report(hub: char, back: u64, build: &str, first_day: bool) -> (String, String) {
    let mut origin = ORIGIN.clone();
    origin.hub = Some(hub.to_string().repeat(32));
    origin.build = build.into();
    origin.channel = devagotchi_diagnostics::bundle::channel(build).into();
    let when = NOW - back * DAY;
    let started = if first_day { when } else { when - 40 * DAY };
    let made = Made {
        counts: vec![
            ("call".into(), "read_file ok".into(), 10),
            ("call".into(), "run not_granted".into(), 2),
            ("account".into(), "300000000000000001".into(), 1),
        ],
        machines: [("linux-x86_64".to_string(), 2)].into(),
        boards: 1,
    };
    let report = make(
        model::Making {
            origin: &origin,
            ..making(&day(back), started, when)
        },
        &made,
        &tools(),
    );
    (report.day.clone(), serde_json::to_string(&report).unwrap())
}

#[test]
fn installs_are_counted_by_their_id_with_their_latest_report() {
    let received = vec![
        report('a', 0, "main-1111111", false),
        report('a', 1, "main-0000000", false),
        report('a', 20, "main-0000000", false),
        report('b', 3, "0.2.0", true),
        report('c', 40, "0.1.0", false), // outside a 30-day range
        ("2025-12-20".into(), "not a report".into()),
    ];
    let answer = installs(&received, 30, NOW);
    assert!(answer.receiving);
    assert_eq!(answer.installs, 2, "a and b; c is older than the range");
    assert_eq!(
        (answer.active_day, answer.active_week, answer.active_month),
        (1, 2, 2)
    );
    assert_eq!(answer.new, 1, "b's first report came on its first day");
    assert_eq!(
        (answer.machines, answer.boards),
        (4, 2),
        "each install's latest, summed"
    );
    assert_eq!(
        answer.daily.len(),
        30,
        "every day of the range, oldest first"
    );
    assert_eq!(answer.daily.last().unwrap().day, day(0));
    assert_eq!(answer.daily.last().unwrap().installs, 1);
    let channels: Vec<(&str, u32)> = answer
        .channels
        .iter()
        .map(|share| (share.item.as_str(), share.count))
        .collect();
    assert_eq!(channels, [("main", 1), ("release", 1)]);
    assert_eq!(answer.builds.len(), 2, "a's latest build only");
    assert!(
        answer
            .builds
            .iter()
            .any(|share| share.item == "main-1111111")
    );
    let read_file = answer
        .tools
        .iter()
        .find(|tool| tool.tool == "read_file")
        .unwrap();
    assert_eq!((read_file.calls, read_file.failed), (40, 0));
    let run = answer.tools.iter().find(|tool| tool.tool == "run").unwrap();
    assert_eq!((run.calls, run.failed), (8, 8));
    assert_eq!(answer.errors[0].item, "not_granted");
    assert_eq!(answer.errors[0].count, 8);
    assert_eq!(answer.rows.len(), 2);
    let a = &answer.rows[0];
    assert_eq!(
        a.install, "aaaaaaaa",
        "the first 8 hex digits of its random id"
    );
    assert_eq!(
        (a.first_day.as_str(), a.last_day.as_str()),
        (day(20).as_str(), day(0).as_str())
    );
    assert_eq!(a.reported_days, 3);
    assert_eq!(a.build, "main-1111111");
    let host = model::this_host(0, 0);
    assert_eq!(a.platform, format!("{}-{}", host.os, host.arch));
    assert_eq!((a.calls, a.errors, a.accounts), (12, 2, 1));
    let text = serde_json::to_string(&answer).unwrap();
    for never in ["300000000000000001", &"a".repeat(32)] {
        assert!(!text.contains(never), "{never} is never shown");
    }
    // A 7-day range leaves out what is older.
    assert_eq!(installs(&received, 7, NOW).rows[0].reported_days, 2);
}

/// A signed-in browser's cookies for `account`: its session, and the panel's own beside it.
async fn cookies(
    hub: &crate::commercial::tenancy::tests::tenants::Hosted,
    account: &str,
) -> String {
    format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(account, None).await.unwrap(),
        hub.accounts.open_staff_session(account).await.unwrap()
    )
}

/// An account signed up and let in, holding `role` if any: its id.
async fn person(
    hub: &crate::commercial::tenancy::tests::tenants::Hosted,
    email: &str,
    role: Option<&str>,
) -> String {
    let account = hub
        .accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    hub.accounts
        .admit(std::slice::from_ref(&account.tenant), None, "server")
        .await
        .unwrap();
    if let Some(role) = role {
        hub.accounts
            .authz()
            .grant(&account.id, role, "server", None)
            .await
            .unwrap();
    }
    account.id
}

/// Over HTTP: a report taken, then the installs read by staff holding `service:read` (Read-only
/// holds it), and refused to a customer (who finds nothing there) and to nobody signed in.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_holding_service_read_read_the_installs_and_nobody_else_does() {
    use crate::commercial::tenancy::tests::tenants::hosted_with;
    let hub = devagotchi_store::or_skip!(hosted_with(None, |_, _| {
        json!({ "telemetry": { "receive": true } })
    }));
    let now = crate::engine::system::now_secs();
    let today = day_of(now);
    let made = make(
        model::Making {
            id: "ef".repeat(16),
            ..making(&today, now - 3 * DAY, now)
        },
        &super::made(),
        &tools(),
    );
    let taken = hub
        .http
        .post(format!("{}/api/v1/telemetry/reports", hub.url))
        .header("content-type", "application/json")
        .body(serde_json::to_string(&made).unwrap())
        .send()
        .await
        .unwrap();
    assert_eq!(taken.status(), 204);
    let read = |cookie: Option<String>| {
        let mut request = hub
            .http
            .get(format!("{}/api/v1/ops/installs?days=7", hub.url))
            .header("sec-fetch-site", "same-origin")
            .header(reqwest::header::ORIGIN, &hub.url);
        if let Some(cookie) = cookie {
            request = request.header(reqwest::header::COOKIE, cookie);
        }
        request.send()
    };
    let staff = person(&hub, "reader@example.com", Some("read-only")).await;
    let answer = read(Some(cookies(&hub, &staff).await)).await.unwrap();
    assert_eq!(answer.status(), 200);
    let body: serde_json::Value = answer.json().await.unwrap();
    assert_eq!(body["receiving"], true);
    assert_eq!(body["installs"], 1, "{body}");
    assert_eq!(body["active_day"], 1, "{body}");
    assert_eq!(body["rows"][0]["install"], "01234567", "{body}");
    assert!(
        !body.to_string().contains(&ORIGIN.hub.clone().unwrap()),
        "never the whole id"
    );
    let customer = person(&hub, "customer@example.com", None).await;
    let answer = read(Some(cookies(&hub, &customer).await)).await.unwrap();
    assert_eq!(answer.status(), 404, "a customer finds nothing there");
    let answer = read(None).await.unwrap();
    assert_eq!(answer.status(), 404, "nobody signed in finds nothing there");
    let body: serde_json::Value = answer.json().await.unwrap();
    assert_eq!(body["error"]["code"], "not_found");
    // A range not offered is refused in words.
    let wrong = hub
        .http
        .get(format!("{}/api/v1/ops/installs?days=12", hub.url))
        .header(reqwest::header::COOKIE, cookies(&hub, &staff).await)
        .send()
        .await
        .unwrap();
    assert_eq!(wrong.status(), 400);
}
