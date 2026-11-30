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
        arguments: Some(format!("a{n}")),
        output: None,
    };
    for seq in 1..=(KEPT as u64 + 5) {
        details.keep(seq, detail(seq));
    }
    assert_eq!(details.kept().len(), KEPT);
    assert_eq!(details.of(5), None, "the oldest went first");
    assert_eq!(details.of(KEPT as u64 + 5), Some(detail(KEPT as u64 + 5)));
}
