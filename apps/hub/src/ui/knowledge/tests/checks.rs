use crate::ui::knowledge::{
    model::{EntryFile, Kind, KnowledgeFile, Level, Reference},
    service::{self, check, parts},
};

fn entry(kind: Kind) -> EntryFile {
    EntryFile {
        kind,
        title: Some("Lease".into()),
        text: "A short, plain explanation.".into(),
        refs: vec![],
        source: (kind == Kind::DidYouKnow).then(|| "https://example.org/fact".into()),
        level: Level::Start,
    }
}

fn one(id: &str, entry: EntryFile) -> Result<(), String> {
    check(&KnowledgeFile {
        entries: [(id.to_string(), entry)].into(),
    })
}

#[test]
fn a_good_entry_of_each_kind_checks_out() {
    for kind in [Kind::Term, Kind::Drop, Kind::DidYouKnow] {
        one("agenticff.lease.one-owner", entry(kind)).unwrap();
    }
}

#[test]
fn an_id_is_a_known_domain_then_a_topic_then_a_slug() {
    assert_eq!(
        parts("machines.join.one-line"),
        Some(("machines", "join", "one-line"))
    );
    for bad in [
        "machines.join",
        "Machines.join.x",
        "machines..x",
        "machines.join.x y",
        "",
    ] {
        let why = one(bad, entry(Kind::Term)).unwrap_err();
        assert!(why.contains("<domain>.<topic>.<slug>"), "{bad}: {why}");
    }
    let why = one("billing.plan.free", entry(Kind::Term)).unwrap_err();
    assert!(
        why.contains("`billing` is not one of the hub's domains"),
        "{why}"
    );
}

#[test]
fn each_kind_keeps_to_its_length_and_says_where_longer_belongs() {
    for kind in [Kind::Term, Kind::Drop, Kind::DidYouKnow] {
        let mut long = entry(kind);
        long.text = "a".repeat(service::text_max(kind) + 1);
        let why = one("ops.calls.long", long).unwrap_err();
        assert!(why.contains("belongs in the docs"), "{kind:?}: {why}");
    }
}

#[test]
fn a_term_and_a_drop_have_a_title_and_a_term_has_no_links() {
    for kind in [Kind::Term, Kind::Drop] {
        let mut untitled = entry(kind);
        untitled.title = Some("  ".into());
        assert!(
            one("ops.calls.x", untitled)
                .unwrap_err()
                .contains("have a title")
        );
    }
    let mut factoid = entry(Kind::DidYouKnow);
    factoid.title = None;
    one("ops.calls.x", factoid).unwrap();
    let mut linked = entry(Kind::Term);
    linked.refs = vec![Reference {
        label: "Docs".into(),
        href: "/docs".into(),
    }];
    assert!(
        one("ops.calls.x", linked)
            .unwrap_err()
            .contains("make it a drop")
    );
}

#[test]
fn a_factoid_cites_an_https_source() {
    let mut unsourced = entry(Kind::DidYouKnow);
    unsourced.source = None;
    assert!(
        one("ops.calls.x", unsourced)
            .unwrap_err()
            .contains("cites its source")
    );
    let mut plain = entry(Kind::DidYouKnow);
    plain.source = Some("http://example.org".into());
    assert!(one("ops.calls.x", plain).unwrap_err().contains("https URL"));
}

#[test]
fn a_reference_is_a_safe_link_with_a_label() {
    let mut drop = entry(Kind::Drop);
    drop.refs = vec![Reference {
        label: "Run".into(),
        href: "javascript:alert(1)".into(),
    }];
    assert!(
        one("ops.calls.x", drop.clone())
            .unwrap_err()
            .contains("href is a path")
    );
    drop.refs = vec![Reference {
        label: " ".into(),
        href: "/docs".into(),
    }];
    assert!(
        one("ops.calls.x", drop.clone())
            .unwrap_err()
            .contains("label")
    );
    drop.refs = vec![
        Reference {
            label: "Docs".into(),
            href: "/docs".into()
        };
        5
    ];
    assert!(
        one("ops.calls.x", drop)
            .unwrap_err()
            .contains("at most 4 references")
    );
}

#[test]
fn the_answer_splits_each_id_and_keeps_the_order_by_id() {
    let file = KnowledgeFile {
        entries: [
            ("machines.machine.term".to_string(), entry(Kind::Term)),
            ("agenticff.lease.one-owner".to_string(), entry(Kind::Drop)),
        ]
        .into(),
    };
    let answer = service::answer(&file);
    let ids: Vec<_> = answer.entries.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["agenticff.lease.one-owner", "machines.machine.term"]);
    assert_eq!(answer.entries[1].domain, "machines");
    assert_eq!(answer.entries[1].topic, "machine");
}
