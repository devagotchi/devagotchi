//! A host's records judged: right, missing or elsewhere, and the plan that sets each.

use std::net::{Ipv4Addr, Ipv6Addr};

use super::{Judged, judge, wanted};
use crate::deployment::dns::model::{DnsAction, DnsState};
use crate::deployment::dns::zone::model::Record;

const V4: Ipv4Addr = Ipv4Addr::new(203, 0, 113, 7);

fn v6() -> Ipv6Addr {
    "2001:db8::7".parse().unwrap()
}

fn record(id: &str, kind: &str, content: &str, proxied: bool) -> Record {
    Record {
        id: id.into(),
        kind: kind.into(),
        name: "app.example.com".into(),
        content: content.into(),
        proxied,
    }
}

/// Each step as `action type content replaces`, for a table to read.
fn steps(judged: &Judged) -> Vec<String> {
    judged
        .steps
        .iter()
        .map(|step| {
            format!(
                "{:?} {} {}{}",
                step.change.action,
                step.change.record.kind,
                step.change.record.content,
                if step.change.replaces {
                    " replaces"
                } else {
                    ""
                }
            )
        })
        .collect()
}

#[test]
fn the_wanted_records_are_an_a_and_an_aaaa_only_when_an_ipv6_is_set() {
    let only = wanted(V4, None);
    assert_eq!(only.len(), 1);
    assert_eq!(only[0].describe(), "A 203.0.113.7");
    let both = wanted(V4, Some(v6()));
    assert_eq!(both[1].describe(), "AAAA 2001:db8::7");
}

#[test]
fn each_shape_of_a_host_s_records_has_its_state_and_its_plan() {
    let txt = record("t1", "TXT", "v=spf1 -all", false);
    for (case, records, ipv6, state, plan) in [
        (
            "right",
            vec![record("a1", "A", "203.0.113.7", false), txt.clone()],
            None,
            DnsState::Right,
            vec![],
        ),
        (
            "nothing",
            vec![txt.clone()],
            None,
            DnsState::Missing,
            vec!["Create A 203.0.113.7"],
        ),
        (
            "no aaaa yet",
            vec![record("a1", "A", "203.0.113.7", false)],
            Some(v6()),
            DnsState::Missing,
            vec!["Create AAAA 2001:db8::7"],
        ),
        (
            "another address",
            vec![record("a1", "A", "198.51.100.4", false)],
            None,
            DnsState::Elsewhere,
            vec!["Update A 203.0.113.7"],
        ),
        (
            "proxied",
            vec![record("a1", "A", "203.0.113.7", true)],
            None,
            DnsState::Elsewhere,
            vec!["Update A 203.0.113.7 replaces"],
        ),
        (
            "a cname",
            vec![record("c1", "CNAME", "preview.example.net", true)],
            None,
            DnsState::Elsewhere,
            vec![
                "Delete CNAME preview.example.net replaces",
                "Create A 203.0.113.7",
            ],
        ),
        (
            "two addresses",
            vec![
                record("a1", "A", "198.51.100.4", false),
                record("a2", "A", "203.0.113.7", false),
            ],
            None,
            DnsState::Elsewhere,
            vec!["Delete A 198.51.100.4 replaces"],
        ),
        (
            "an aaaa with no ipv6 set",
            vec![
                record("a1", "A", "203.0.113.7", false),
                record("q1", "AAAA", "2001:db8::9", false),
            ],
            None,
            DnsState::Elsewhere,
            vec!["Delete AAAA 2001:db8::9 replaces"],
        ),
        (
            "an ipv6 written out",
            vec![
                record("a1", "A", "203.0.113.7", false),
                record("q1", "AAAA", "2001:0db8:0:0:0:0:0:7", false),
            ],
            Some(v6()),
            DnsState::Right,
            vec![],
        ),
    ] {
        let judged = judge(&records, V4, ipv6);
        assert_eq!(judged.state, state, "{case}");
        assert_eq!(steps(&judged), plan, "{case}");
        assert_eq!(
            judged.why.is_none(),
            state == DnsState::Right,
            "{case}: {:?}",
            judged.why
        );
        assert!(
            judged.now.iter().all(|record| record.kind != "TXT"),
            "{case}: only address records count"
        );
    }
}

#[test]
fn a_plan_says_why_in_words_and_names_the_record_it_changes() {
    let judged = judge(
        &[record("c1", "CNAME", "preview.example.net", true)],
        V4,
        None,
    );
    assert_eq!(
        judged.why.as_deref(),
        Some("It is a CNAME to preview.example.net, proxied.")
    );
    assert!(judged.needs_replace());
    assert_eq!(judged.steps[0].id.as_deref(), Some("c1"));
    assert_eq!(judged.steps[0].change.action, DnsAction::Delete);
    assert_eq!(judged.steps[1].id, None, "a create names no record");

    let moved = judge(&[record("a1", "A", "198.51.100.4", false)], V4, None);
    assert!(
        !moved.needs_replace(),
        "a DNS-only address is updated in place"
    );
    assert_eq!(
        moved.steps[0].change.describe(),
        "update A 198.51.100.4 to A 203.0.113.7"
    );
    assert_eq!(
        moved.why.as_deref(),
        Some("Its A record points at 198.51.100.4.")
    );
}
