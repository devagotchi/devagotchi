use super::*;

#[tokio::test]
async fn a_watched_call_names_its_line_and_an_unwatched_one_nothing() {
    let (answer, line) = watching(async {
        saw(7);
        saw(9);
        "done"
    })
    .await;
    assert_eq!((answer, line), ("done", Some(9)));
    let ((), line) = watching(async {}).await;
    assert_eq!(line, None, "a call that wrote no line");
    saw(3); // Outside any call: nothing to tell, and no panic.
}

#[test]
fn details_are_kept_for_the_newest_calls_only() {
    let details = Details::default();
    let detail = |n: u64| Detail {
        subject: format!("s{}", n % 2),
        tool: "run".into(),
        at: format!("2026-12-02T10:00:00.{:03}Z", n % 1000),
        session: Some(session_label("s-1")),
        client: None,
        failed: false,
        arguments: Some(format!("a{n}")),
        output: None,
        cost: Some(devagotchi_contracts::CallCost {
            answer_bytes: n,
            ..Default::default()
        }),
        request_id: Some(format!("r-{n}")),
        hops: Vec::new(),
    };
    for seq in 1..=(KEPT as u64 + 5) {
        details.keep(seq, detail(seq));
    }
    assert_eq!(details.kept().len(), KEPT);
    assert_eq!(details.of(5), None, "the oldest went first");
    assert_eq!(details.of(KEPT as u64 + 5), Some(detail(KEPT as u64 + 5)));
    let costs = details.costs_of("s1");
    assert_eq!(costs.len(), KEPT / 2, "only that caller's calls");
    assert!(
        costs
            .iter()
            .all(|(tool, cost)| tool == "run" && cost.answer_bytes % 2 == 1)
    );
    let mine = details.of_subject("s1");
    assert_eq!(mine.len(), KEPT / 2);
    assert!(
        mine.windows(2).all(|pair| pair[0].0 < pair[1].0),
        "oldest first"
    );
}

#[test]
fn a_session_label_is_short_steady_and_not_the_id() {
    let label = session_label("6f1c1e0a-5b7d-4e8a-9c3f-2d1b0a9e8f7c");
    assert_eq!(label.len(), 12);
    assert!(label.bytes().all(|b| b.is_ascii_hexdigit()));
    assert_eq!(label, session_label("6f1c1e0a-5b7d-4e8a-9c3f-2d1b0a9e8f7c"));
    assert_ne!(label, session_label("another"));
    assert!(!"6f1c1e0a-5b7d-4e8a-9c3f-2d1b0a9e8f7c".contains(&label));
}
