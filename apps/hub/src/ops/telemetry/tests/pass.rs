//! The pass from the chain to a sent report against a real local receiver, a refused report,
//! off meaning nothing kept or sent, and each machine's platform. On the test Postgres.

use super::super::model::Report;
use super::super::*;
use super::{SENTINELS, config, line, receiver};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_chain_becomes_yesterdays_report_sent_only_a_day_after_the_first_start() {
    let audit = devagotchi_store::or_skip!(crate::ops::audit::test_audit());
    let (url, bodies, _) = receiver(204).await;
    let config = config(&url);
    let http = service::client().unwrap();
    let now = crate::engine::system::now_secs();
    // Lines before the hub first started with telemetry are never counted.
    line(&audit, "300000000000000009", "read_file", "ok").await;
    let first = service::pass_with(Status::On, &config, &audit, &http, now)
        .await
        .unwrap();
    assert_eq!(
        first,
        service::Passed::default(),
        "nothing to count, make or send yet"
    );
    line(&audit, "300000000000000001", "read_file", "ok").await;
    line(&audit, "300000000000000001", "read_file", "ok").await;
    line(
        &audit,
        "300000000000000001",
        "rm -rf /home/sam/secret.txt",
        "ok",
    )
    .await;
    line(&audit, "sam@example.com", "run", "broker_offline").await;
    audit
        .telemetry
        .called(now, Some("Claude Code"), Some("0.1.0"));
    let counted = service::pass_with(Status::On, &config, &audit, &http, now)
        .await
        .unwrap();
    assert_eq!(
        (counted.folded, counted.made.as_deref()),
        (4, None),
        "{counted:?}"
    );
    assert!(
        bodies.lock().unwrap().is_empty(),
        "nothing is sent on the first day"
    );

    let tomorrow = now + DAY;
    let today = day_of(now);
    let passed = service::pass_with(Status::On, &config, &audit, &http, tomorrow)
        .await
        .unwrap();
    assert_eq!(passed.made.as_deref(), Some(today.as_str()));
    assert_eq!(passed.sent, [today.clone()]);
    let sent = bodies.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    for sentinel in SENTINELS {
        assert!(!sent[0].contains(sentinel), "{sentinel} sent: {}", sent[0]);
    }
    let report: Report = serde_json::from_str(&sent[0]).unwrap();
    report.check().unwrap();
    assert_eq!(report.day, today);
    assert_eq!(report.accounts, 2);
    let calls: Vec<_> = report
        .calls
        .iter()
        .map(|c| (c.tool.as_str(), c.outcome.as_str(), c.count))
        .collect();
    assert_eq!(
        calls,
        [
            ("read_file", "ok", 2),
            ("other", "other", 1),
            ("run", "broker_offline", 1)
        ]
    );
    assert_eq!(report.clients, [("claude".into(), 1)].into());
    assert_eq!(report.plugins, [("0.1.0".into(), 1)].into());
    // What was sent is kept byte for byte, as sent, for the owner's page.
    let kept = store::reports(audit.store()).await.unwrap();
    assert_eq!(
        (kept[0].state.as_str(), kept[0].body.as_str()),
        ("sent", sent[0].as_str())
    );
    assert_eq!(kept[0].endpoint.as_deref(), Some(url.as_str()));

    // Later the same UTC day, never the next: an hour later crosses midnight when the test runs
    // in a day's last hour, and the next day rightly has a report of its own.
    let later = tomorrow - tomorrow % DAY + DAY - 1;
    let again = service::pass_with(Status::On, &config, &audit, &http, later)
        .await
        .unwrap();
    assert!(again.sent.is_empty() && again.made.is_none(), "{again:?}");
    assert_eq!(bodies.lock().unwrap().len(), 1, "a report is sent once");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_report_waits_is_tried_again_and_is_never_sent_once_too_old() {
    let audit = devagotchi_store::or_skip!(crate::ops::audit::test_audit());
    let (url, bodies, answer) = receiver(500).await;
    let config = config(&url);
    let http = service::client().unwrap();
    let now = crate::engine::system::now_secs();
    service::pass_with(Status::On, &config, &audit, &http, now)
        .await
        .unwrap();
    line(&audit, "300000000000000001", "read_file", "ok").await;
    let failed = service::pass_with(Status::On, &config, &audit, &http, now + DAY)
        .await
        .unwrap();
    assert_eq!(failed.failed, [day_of(now)]);
    let kept = store::reports(audit.store()).await.unwrap();
    assert_eq!((kept[0].state.as_str(), kept[0].tries), ("waiting", 1));
    assert!(
        kept[0].answer.as_deref().unwrap().starts_with("500"),
        "{kept:?}"
    );
    // Past the window it is never sent, whatever the receiver says by then; the day before
    // the late pass is a new report of its own, and only it is sent.
    *answer.lock().unwrap() = 204;
    let late = service::pass_with(Status::On, &config, &audit, &http, now + 9 * DAY)
        .await
        .unwrap();
    assert_eq!(late.sent, [day_of(now + 8 * DAY)], "{late:?}");
    let kept = store::reports(audit.store()).await.unwrap();
    let first = kept.iter().find(|r| r.day == day_of(now)).unwrap();
    assert_eq!((first.state.as_str(), first.tries), ("too_old", 1));
    let bodies = bodies.lock().unwrap().clone();
    assert_eq!(
        bodies.len(),
        2,
        "the refused try, then the new day's report"
    );
    let resent: Report = serde_json::from_str(&bodies[1]).unwrap();
    assert_eq!(resent.day, day_of(now + 8 * DAY));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn off_keeps_no_report_and_no_count_and_sends_nothing_not_even_to_say_so() {
    let audit = devagotchi_store::or_skip!(crate::ops::audit::test_audit());
    let (url, bodies, _) = receiver(204).await;
    let config = config(&url);
    let http = service::client().unwrap();
    let now = crate::engine::system::now_secs();
    service::pass_with(Status::On, &config, &audit, &http, now)
        .await
        .unwrap();
    line(&audit, "300000000000000001", "read_file", "ok").await;
    // Made, and waiting until the first day is over.
    service::pass_with(Status::On, &config, &audit, &http, now + DAY - 1)
        .await
        .unwrap();
    audit.telemetry.called(now, Some("Claude Code"), None);
    for status in [Status::Off, Status::Exempt("a development build")] {
        let off = service::pass_with(status, &config, &audit, &http, now + 2 * DAY)
            .await
            .unwrap();
        assert_eq!(off, service::Passed::default());
    }
    assert!(bodies.lock().unwrap().is_empty());
    let waiting: Vec<_> = store::reports(audit.store())
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.state == "waiting")
        .collect();
    assert!(waiting.is_empty(), "{waiting:?}");
    assert!(
        store::counts(audit.store(), &day_of(now))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(audit.telemetry.peek().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_machine_counts_by_the_platform_its_link_last_said() {
    let test = devagotchi_store::or_skip!(crate::engine::store::testing::postgres());
    let devices = crate::machines::devices::Devices::new(test.store.clone());
    for (n, (name, key)) in [("laptop", "aa"), ("server", "bb"), ("old", "cc")]
        .into_iter()
        .enumerate()
    {
        let code = devices.issue_code(name, [n as u8 + 1; 16]).await.unwrap();
        devices.enroll(name, &code, key, true).await.unwrap();
    }
    devices
        .said_platform("laptop", Some("windows-aarch64"))
        .await
        .unwrap();
    devices
        .said_platform("server", Some("linux-x86_64"))
        .await
        .unwrap();
    devices
        .said_platform("server", Some("Linux; rm -rf /"))
        .await
        .unwrap();
    devices.said_platform("old", None).await.unwrap();
    assert_eq!(
        devices.platforms().await.unwrap(),
        [
            ("linux-x86_64".to_string(), 1),
            ("unknown".to_string(), 1),
            ("windows-aarch64".to_string(), 1)
        ]
        .into()
    );
}
