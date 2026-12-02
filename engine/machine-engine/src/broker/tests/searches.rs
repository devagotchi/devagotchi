//! Search sessions through `Broker::handle`, on a real tree: the matches `search_files` finds,
//! read on from an offset; every bound and refusal; another account's searches unseen; the
//! held cap and idle expiry.

use super::lifecycle::account_broker;
use super::*;

/// A workspace with `files` files, each holding one line `needle <n>` among others.
fn tree(files: usize) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    for n in 0..files {
        let folder = directory.path().join(format!("d{}", n % 4));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join(format!("f{n:03}.txt")),
            format!("before\nneedle {n}\nafter\n"),
        )
        .unwrap();
    }
    directory
}

fn who(account: &str) -> Option<Caller> {
    Some(Caller {
        account: account.into(),
        client: "conversation".into(),
    })
}

fn start_input(directory: &tempfile::TempDir, pattern: &str) -> SearchStartInput {
    SearchStartInput {
        path: directory.path().display().to_string(),
        pattern: pattern.into(),
        target: SearchTarget::Contents,
        regex: false,
        case_sensitive: false,
        glob: None,
        include_ignored: false,
        context_lines: 0,
        max_results: DEFAULT_SESSION_RESULTS,
        page_size: 5,
        caller: who("local"),
        detail: Default::default(),
    }
}

async fn search(broker: &Broker, request: RequestBody) -> BridgeResult<SearchResults> {
    match broker.handle(request).await? {
        ResponseBody::SearchResults(results) => Ok(results),
        other => panic!("{}", other.kind()),
    }
}

fn read(id: &str, offset: u64, page_size: u32, account: &str) -> RequestBody {
    RequestBody::SearchRead(SearchReadInput {
        search_id: id.into(),
        offset,
        page_size,
        caller: who(account),
        detail: Default::default(),
    })
}

async fn list(broker: &Broker, account: &str) -> Vec<SearchSummary> {
    match broker
        .handle(RequestBody::SearchList(SearchListInput {
            caller: who(account),
        }))
        .await
        .unwrap()
    {
        ResponseBody::Searches(list) => list.searches,
        other => panic!("{}", other.kind()),
    }
}

/// Read `id` from 0 until it no longer runs (bounded), `page_size` at a time.
async fn read_all(broker: &Broker, id: &str, page_size: u32) -> (Vec<SearchMatch>, SearchResults) {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut matches = Vec::new();
    loop {
        let page = search(broker, read(id, matches.len() as u64, page_size, "local"))
            .await
            .unwrap();
        assert!(
            page.matches.len() <= page_size as usize,
            "a page keeps its size"
        );
        assert_eq!(page.offset, matches.len() as u64);
        matches.extend(page.matches.clone());
        assert_eq!(page.next_offset, matches.len() as u64);
        if !page.running && page.next_offset == page.found {
            return (matches, page);
        }
        assert!(
            Instant::now() < deadline,
            "the search did not finish: {page:?}"
        );
        tokio::task::yield_now().await;
    }
}

#[tokio::test]
async fn a_session_finds_what_search_files_finds_and_reads_on_from_an_offset() {
    let directory = tree(37);
    let broker = account_broker(&directory);
    let first = search(
        &broker,
        RequestBody::SearchStart(start_input(&directory, "needle")),
    )
    .await
    .unwrap();
    assert!(
        first.matches.len() <= 5,
        "the first answer holds at most page_size"
    );
    let (matches, last) = read_all(&broker, &first.search_id, 7).await;
    assert!(last.complete, "{last:?}");
    assert_eq!(last.stopped_by, None);
    assert_eq!(last.found, 37);
    let ResponseBody::Search(stateless) = broker
        .handle(RequestBody::FileSearch(FileSearchInput {
            path: directory.path().display().to_string(),
            pattern: "needle".into(),
            target: SearchTarget::Contents,
            regex: false,
            case_sensitive: false,
            glob: None,
            include_ignored: false,
            context_lines: 0,
            max_results: MAX_SEARCH_RESULTS,
            cursor: None,
            detail: Default::default(),
        }))
        .await
        .unwrap()
    else {
        panic!("a search page")
    };
    let places = |found: &[SearchMatch]| {
        found
            .iter()
            .map(|m| (m.path.clone(), m.line))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        places(&matches),
        places(&stateless.matches),
        "same matches, same order"
    );
    let listed = list(&broker, "local").await;
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].found, listed[0].running), (37, false));
    // Stopping a finished search changes nothing; its matches stay readable.
    let stopped = search(
        &broker,
        RequestBody::SearchStop(SearchStopInput {
            search_id: first.search_id.clone(),
            caller: who("local"),
        }),
    )
    .await
    .unwrap();
    assert!(stopped.complete && !stopped.running && stopped.stopped_by.is_none());
    let again = search(&broker, read(&first.search_id, 30, 100, "local"))
        .await
        .unwrap();
    assert_eq!(again.matches.len(), 7);
}

#[tokio::test]
async fn every_bound_is_refused_with_its_range_and_a_failed_start_holds_nothing() {
    let directory = tree(3);
    let broker = account_broker(&directory);
    let code = |result: BridgeResult<SearchResults>| result.unwrap_err().code;
    let mut asked = start_input(&directory, "needle");
    asked.page_size = 0;
    assert_eq!(
        code(search(&broker, RequestBody::SearchStart(asked)).await),
        "invalid_request"
    );
    let mut asked = start_input(&directory, "needle");
    asked.page_size = MAX_SEARCH_PAGE + 1;
    assert_eq!(
        code(search(&broker, RequestBody::SearchStart(asked)).await),
        "invalid_request"
    );
    let mut asked = start_input(&directory, "needle");
    asked.max_results = MAX_SESSION_RESULTS + 1;
    let refused = search(&broker, RequestBody::SearchStart(asked))
        .await
        .unwrap_err();
    assert!(refused.message.contains("1..=10000"), "{refused:?}");
    let mut asked = start_input(&directory, "needle");
    asked.context_lines = MAX_SEARCH_CONTEXT + 1;
    assert_eq!(
        code(search(&broker, RequestBody::SearchStart(asked)).await),
        "invalid_request"
    );
    assert_eq!(
        code(
            search(
                &broker,
                RequestBody::SearchStart(start_input(&directory, ""))
            )
            .await
        ),
        "invalid_request"
    );
    let mut missing = start_input(&directory, "needle");
    missing.path = directory.path().join("nowhere").display().to_string();
    assert_eq!(
        code(search(&broker, RequestBody::SearchStart(missing)).await),
        "path_not_found"
    );
    let mut bad = start_input(&directory, "(");
    bad.regex = true;
    assert_eq!(
        code(search(&broker, RequestBody::SearchStart(bad)).await),
        "invalid_request"
    );
    assert!(
        list(&broker, "local").await.is_empty(),
        "a refused start holds no search"
    );
    assert_eq!(
        code(search(&broker, read("no-such", 0, 10, "local")).await),
        "search_not_found"
    );

    let mut capped = start_input(&directory, "needle");
    capped.max_results = 2;
    let first = search(&broker, RequestBody::SearchStart(capped))
        .await
        .unwrap();
    let (matches, last) = read_all(&broker, &first.search_id, 10).await;
    assert_eq!(matches.len(), 2);
    assert_eq!(last.stopped_by.as_deref(), Some("max_results"));
    assert!(!last.complete);
    assert_eq!(
        code(search(&broker, read(&first.search_id, 3, 10, "local")).await),
        "invalid_request",
        "an offset past what was found"
    );
    assert_eq!(
        code(search(&broker, read(&first.search_id, 0, 0, "local")).await),
        "invalid_request"
    );
}

#[tokio::test]
async fn another_account_never_sees_reads_or_stops_a_search() {
    let directory = tree(3);
    let broker = account_broker(&directory);
    let mut mine = start_input(&directory, "needle");
    mine.caller = who("hub:me");
    let id = search(&broker, RequestBody::SearchStart(mine))
        .await
        .unwrap()
        .search_id;
    assert_eq!(list(&broker, "hub:me").await.len(), 1);
    assert!(list(&broker, "hub:someone").await.is_empty());
    assert_eq!(
        list(&broker, LOCAL_ACCOUNT).await.len(),
        1,
        "the machine's own user sees all"
    );
    let refused = search(&broker, read(&id, 0, 10, "hub:someone"))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "search_not_found");
    let refused = search(
        &broker,
        RequestBody::SearchStop(SearchStopInput {
            search_id: id.clone(),
            caller: who("hub:someone"),
        }),
    )
    .await
    .unwrap_err();
    assert_eq!(refused.code, "search_not_found");
}

#[tokio::test]
async fn a_broker_holds_a_bounded_number_and_drops_the_idle() {
    let directory = tree(2);
    let broker = account_broker(&directory);
    let mut ids = Vec::new();
    for _ in 0..MAX_HELD_SEARCHES + 2 {
        let id = search(
            &broker,
            RequestBody::SearchStart(start_input(&directory, "needle")),
        )
        .await
        .unwrap()
        .search_id;
        read_all(&broker, &id, 10).await;
        ids.push(id);
    }
    let held = list(&broker, "local").await;
    assert_eq!(
        held.len(),
        MAX_HELD_SEARCHES,
        "the finished one read longest ago makes room"
    );
    assert!(held.iter().all(|s| s.search_id != ids[0]));
    broker
        .shared
        .searches
        .age_all(Duration::from_millis(SEARCH_IDLE_MS));
    assert!(
        list(&broker, "local").await.is_empty(),
        "idle searches are dropped"
    );
    let refused = search(&broker, read(&ids[9], 0, 10, "local"))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "search_not_found");
}

#[tokio::test]
async fn a_granted_broker_searches_only_its_workspace() {
    let directory = tree(2);
    let broker = open_broker(&directory, &[]);
    let outside = tempfile::tempdir().unwrap();
    let mut asked = start_input(&directory, "needle");
    asked.path = outside.path().display().to_string();
    let refused = search(&broker, RequestBody::SearchStart(asked))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "path_outside_workspace");
    let inside = search(
        &broker,
        RequestBody::SearchStart(start_input(&directory, "needle")),
    )
    .await
    .unwrap();
    let (matches, _) = read_all(&broker, &inside.search_id, 10).await;
    assert_eq!(matches.len(), 2);
}
