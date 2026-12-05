//! What a report may carry and never carries, without a store.

use serde_json::json;
use std::collections::BTreeSet;

use super::super::report::{AGES, Calls, Made, Report, make, this_hub};
use super::super::*;
use super::{SENTINELS, made, tools};

#[test]
fn a_report_names_only_tools_the_hub_serves_and_every_one_of_them() {
    let declared = report::declared_tools();
    assert_eq!(declared, crate::mcp::tool_names().into_iter().collect());
    for tool in [
        "read_file",
        "run",
        "machine_add",
        "connection_add",
        "board_prime",
    ] {
        assert!(declared.contains(tool), "{tool} is a tool the hub serves");
    }
}

#[test]
fn it_is_on_unless_turned_off_and_a_development_build_or_ci_sends_nothing() {
    assert_eq!(status_of(true, "main-abc1234", false), Status::On);
    assert_eq!(status_of(false, "main-abc1234", false), Status::Off);
    assert!(matches!(status_of(true, "dev", false), Status::Exempt(_)));
    assert!(matches!(status_of(true, "0.2.0", true), Status::Exempt(_)));
    assert_eq!(status_of(false, "dev", true), Status::Off);
}

#[test]
fn a_report_carries_counts_and_codes_never_what_was_typed_read_or_named() {
    let report = make(
        "ab".repeat(16),
        "2026-12-04",
        this_hub(false, 0, 3 * DAY),
        &made(),
        &tools(),
    );
    report.check().unwrap();
    let text = serde_json::to_string(&report).unwrap();
    for sentinel in SENTINELS {
        assert!(!text.contains(sentinel), "{sentinel} in {text}");
    }
    assert_eq!(report.accounts, 2, "how many, never who");
    let call = |tool: &str, outcome: &str| {
        report
            .calls
            .iter()
            .find(|calls| calls.tool == tool && calls.outcome == outcome)
            .map(|calls| calls.count)
    };
    assert_eq!(call("read_file", "ok"), Some(12));
    assert_eq!(
        call("read_file", "other"),
        Some(1),
        "an outcome that is not a code"
    );
    assert_eq!(
        call("other", "other"),
        Some(2),
        "a tool the hub does not declare"
    );
    assert_eq!(call("other", "ok"), Some(1));
    assert_eq!(call("link.connect", "ok"), Some(3));
    assert_eq!(
        report.clients,
        [("claude".into(), 7), ("other".into(), 1)].into()
    );
    assert_eq!(report.plugins, [("0.1.0".into(), 3)].into());
    assert_eq!(
        report.machines,
        [("linux-x86_64".into(), 2), ("unknown".into(), 1)].into()
    );
    assert_eq!(report.hub.edition, "self_hosted");
    assert_eq!(report.hub.age_days, "2-7");
}

/// Every field a report has, as `docs/telemetry.md` lists them: adding one fails here until
/// the page that tells people what is sent says it.
#[test]
fn the_report_has_exactly_the_fields_docs_telemetry_lists() {
    let report = make(
        "ab".repeat(16),
        "2026-12-04",
        this_hub(true, 0, 0),
        &made(),
        &tools(),
    );
    let value = serde_json::to_value(&report).unwrap();
    let mut fields: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
    fields.extend(
        value["hub"]
            .as_object()
            .unwrap()
            .keys()
            .map(|k| format!("hub.{k}")),
    );
    fields.extend(
        value["calls"][0]
            .as_object()
            .unwrap()
            .keys()
            .map(|k| format!("calls.{k}")),
    );
    fields.sort();
    assert_eq!(
        fields,
        [
            "accounts",
            "calls",
            "calls.count",
            "calls.outcome",
            "calls.tool",
            "clients",
            "day",
            "hub",
            "hub.age_days",
            "hub.arch",
            "hub.build",
            "hub.edition",
            "hub.os",
            "id",
            "machines",
            "plugins",
            "schema"
        ]
    );
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/telemetry.md");
    let docs = std::fs::read_to_string(docs).unwrap();
    for field in fields {
        assert!(
            docs.contains(&format!("`{field}`")),
            "docs/telemetry.md lists `{field}`"
        );
    }
    for words in [why("Devagotchi").as_str(), HOW_OFF] {
        assert!(
            docs.contains(words),
            "docs/telemetry.md says, word for word: {words}"
        );
    }
}

#[test]
fn a_report_outside_the_vocabulary_is_refused() {
    let good = make(
        "ab".repeat(16),
        "2026-12-04",
        this_hub(false, 0, 0),
        &made(),
        &tools(),
    );
    good.check().unwrap();
    let mut bad: Vec<(Report, &'static str)> = Vec::new();
    let mut change = |what: &'static str, change: &dyn Fn(&mut Report)| {
        let mut report = good.clone();
        change(&mut report);
        bad.push((report, what));
    };
    change("id", &|r| r.id = "sam".into());
    change("day", &|r| r.day = "2026-12-4".into());
    change("schema", &|r| r.schema = 2);
    change("hub.build", &|r| r.hub.build = "a b".into());
    change("hub.os", &|r| r.hub.os = "sams-laptop".into());
    change("hub.edition", &|r| {
        r.hub.edition = "enterprise-of-sam".into()
    });
    change("hub.age_days", &|r| r.hub.age_days = "12".into());
    change("machines", &|r| {
        r.machines.insert("laptop-of-sam".into(), 1);
    });
    change("clients", &|r| {
        r.clients.insert("sam@example.com".into(), 1);
    });
    change("plugins", &|r| {
        r.plugins.insert("rm -rf".into(), 1);
    });
    change("calls", &|r| {
        r.calls.push(Calls {
            tool: "/home/sam/secret.txt".into(),
            outcome: "ok".into(),
            count: 1,
        })
    });
    for (report, what) in bad {
        let refused = report.check().unwrap_err();
        assert!(refused.starts_with(what), "{what}: {refused}");
    }
    // A field nobody declared is refused when it is read.
    let mut value = serde_json::to_value(&good).unwrap();
    value["hostname"] = json!("laptop-of-sam");
    assert!(serde_json::from_value::<Report>(value).is_err());
}

#[test]
fn a_long_tail_of_calls_ends_in_one_other_row_and_ages_are_buckets() {
    let tools: BTreeSet<String> = (0..500).map(|n| format!("tool_{n}")).collect();
    let made = Made {
        counts: (0..500)
            .map(|n| ("call".to_string(), format!("tool_{n} ok"), 1000 - n))
            .collect(),
        machines: Default::default(),
    };
    let report = make(
        "ab".repeat(16),
        "2026-12-04",
        this_hub(false, 0, 0),
        &made,
        &tools,
    );
    report.check().unwrap();
    assert_eq!(report.calls.len(), report::MOST_CALLS);
    let total: u64 = report.calls.iter().map(|calls| calls.count).sum();
    assert_eq!(
        total,
        (0..500).map(|n| 1000 - n).sum::<u64>(),
        "nothing lost"
    );
    assert_eq!(report.calls.last().unwrap().tool, "other");
    let ages: Vec<_> = [0, 1, 2, 7, 8, 30, 31, 90, 91, 365, 366, 4000]
        .map(|days| report::age_days(0, days * DAY))
        .into();
    assert_eq!(
        ages,
        [
            AGES[0], AGES[0], AGES[1], AGES[1], AGES[2], AGES[2], AGES[3], AGES[3], AGES[4],
            AGES[4], AGES[5], AGES[5]
        ]
    );
}

#[test]
fn calls_count_by_client_family_and_only_a_plain_plugin_version() {
    let counters = Counters::default();
    counters.called(0, Some("Claude Code"), Some("0.1.0"));
    counters.called(0, Some("Claude Code"), Some("rm -rf /"));
    counters.called(0, None, None);
    let taken = counters.take();
    let day = day_of(0);
    assert_eq!(
        taken.get(&(day.clone(), "client", "claude".into())),
        Some(&2)
    );
    assert_eq!(taken.get(&(day.clone(), "client", "none".into())), Some(&1));
    assert_eq!(
        taken.get(&(day.clone(), "plugin", "0.1.0".into())),
        Some(&1)
    );
    assert_eq!(taken.len(), 3, "{taken:?}");
    assert!(counters.take().is_empty());
    counters.put_back(taken.clone());
    assert_eq!(counters.peek(), taken);
}
