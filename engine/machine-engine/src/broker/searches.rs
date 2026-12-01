//! Search sessions (`search_start`, `search_read`, `search_stop`, `search_list`): a search the
//! broker runs in the background and holds, so its matches are read a page at a time while it
//! goes on. The search itself is `search_files`' own (`Scope::search_for`), run page after
//! page from each page's cursor, so both find the same matches in the same order.
//!
//! Not an operation: nothing runs outside the broker, nothing is journaled, and a broker that
//! restarts has no searches. Bounded throughout (G6): [`MAX_HELD_SEARCHES`] held,
//! [`MAX_RUNNING_SEARCHES`] running, each keeping at most its `max_results` (up to
//! [`MAX_SESSION_RESULTS`]); a search nobody started or read for [`SEARCH_IDLE_MS`] stops and is
//! dropped. Each runs on the blocking pool in short pages ([`SESSION_PAGE`]), so a stop, an idle
//! expiry or the broker's shutdown is seen within one. A search is its account's, as an
//! operation is (`access::visible`): another account's is never listed, read or stopped.

use super::*;
use crate::files::Scope;
use std::sync::atomic::{AtomicBool, Ordering};

/// How long one page of a session searches before the search looks at its stop flag again.
const SESSION_PAGE: Duration = Duration::from_millis(500);
/// How long `search_start` waits for the first page.
const FIRST_WAIT: Duration = Duration::from_millis(SEARCH_FIRST_WAIT_MS);
// The first page and the answer fit within the local client's deadline.
const _: () = assert!(
    FIRST_WAIT.as_millis() + SESSION_PAGE.as_millis() + 1000
        < devagotchi_ipc::IO_TIMEOUT.as_millis()
);
const IDLE: Duration = Duration::from_millis(SEARCH_IDLE_MS);

#[derive(Default)]
pub(super) struct Searches {
    held: Mutex<HashMap<String, Arc<Search>>>,
}

struct Search {
    id: String,
    owner: Option<Caller>,
    /// What was asked, as one page of `search_files` asks it; the cursor moves page by page.
    asked: FileSearchInput,
    max_results: usize,
    started_at_ms: u64,
    stop: AtomicBool,
    found: Mutex<Found>,
    /// Signalled after every page and when the search ends.
    changed: Notify,
}

struct Found {
    path: String,
    matches: Vec<SearchMatch>,
    files_searched: u64,
    files_skipped: u64,
    pages: u64,
    running: bool,
    complete: bool,
    stopped_by: Option<&'static str>,
    error: Option<BridgeError>,
    read_at: Instant,
    read_at_ms: u64,
}

fn not_found() -> BridgeError {
    BridgeError::new(
        "search_not_found",
        "No search has this ID here: it was never started, its broker restarted, or it was dropped after 5 minutes nobody read it. search_list shows the searches held",
    )
}

fn full() -> BridgeError {
    BridgeError::new(
        "search_limit_reached",
        format!(
            "This machine already holds {MAX_HELD_SEARCHES} searches, {MAX_RUNNING_SEARCHES} of them at most running; stop one with search_stop, or wait for one to finish"
        ),
    )
}

impl Search {
    fn found(&self) -> MutexGuard<'_, Found> {
        self.found
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Up to `page_size` matches from `offset`, and how the search stands.
    fn page(&self, offset: u64, page_size: u32) -> BridgeResult<SearchResults> {
        let found = self.found();
        let total = found.matches.len() as u64;
        if offset > total {
            return Err(invalid(format!(
                "offset {offset} is past the {total} matches found so far"
            )));
        }
        let from = offset as usize;
        let to = from
            .saturating_add(page_size as usize)
            .min(found.matches.len());
        Ok(SearchResults {
            search_id: self.id.clone(),
            path: found.path.clone(),
            matches: found.matches[from..to].to_vec(),
            offset,
            next_offset: to as u64,
            found: total,
            files_searched: found.files_searched,
            files_skipped: found.files_skipped,
            running: found.running,
            complete: found.complete,
            stopped_by: found.stopped_by.map(str::to_owned),
            error: found
                .error
                .as_ref()
                .map(|error| format!("{}: {}", error.code, error.message)),
        })
    }

    fn summary(&self) -> SearchSummary {
        let found = self.found();
        SearchSummary {
            search_id: self.id.clone(),
            path: found.path.clone(),
            pattern: self.asked.pattern.clone(),
            target: self.asked.target,
            found: found.matches.len() as u64,
            running: found.running,
            complete: found.complete,
            stopped_by: found.stopped_by.map(str::to_owned),
            started_at_ms: self.started_at_ms,
            read_at_ms: found.read_at_ms,
        }
    }

    fn touch(&self) {
        let mut found = self.found();
        found.read_at = Instant::now();
        found.read_at_ms = now_ms();
    }

    fn idle(&self, now: Instant) -> bool {
        now.duration_since(self.found().read_at) >= IDLE
    }

    fn running(&self) -> bool {
        self.found().running
    }

    /// The search itself, page after page on the blocking pool, until it is done, stopped,
    /// full, idle or failed.
    fn run(self: Arc<Self>, workspace: PathBuf, policy: ExecPolicy) {
        let scope = Scope {
            workspace: &workspace,
            policy,
            authority: None,
        };
        let mut cursor = None;
        let ended = loop {
            if self.stop.load(Ordering::Acquire) {
                break "stopped";
            }
            if self.idle(Instant::now()) {
                break "idle";
            }
            let left = self.max_results.saturating_sub(self.found().matches.len());
            if left == 0 {
                break "max_results";
            }
            let page = FileSearchInput {
                cursor: cursor.take(),
                max_results: (left as u32).min(MAX_SEARCH_RESULTS),
                ..self.asked.clone()
            };
            let page = scope.search_for(page, SESSION_PAGE);
            let mut found = self.found();
            found.pages += 1;
            match page {
                Err(error) => {
                    found.error = Some(error);
                    break "error";
                }
                Ok(page) => {
                    found.path = page.path;
                    found.matches.extend(page.matches);
                    found.files_searched += page.files_searched;
                    found.files_skipped += page.files_skipped;
                    if page.complete {
                        found.complete = true;
                        break "complete";
                    }
                    cursor = page.next_cursor;
                }
            }
            drop(found);
            self.changed.notify_waiters();
        };
        {
            let mut found = self.found();
            found.running = false;
            found.stopped_by = (ended != "complete").then_some(ended);
        }
        if ended == "error" {
            let found = self.found();
            if let Some(error) = &found.error {
                trace::refused(&format!("search_start {}", self.id), error);
            }
        }
        self.changed.notify_waiters();
    }

    /// Until the search has done a page or ended, at most `within`.
    async fn first_page(&self, within: Duration) {
        let until = Instant::now() + within;
        loop {
            let notified = self.changed.notified();
            {
                let found = self.found();
                if found.pages > 0 || !found.running {
                    return;
                }
            }
            if tokio::time::timeout_at(until, notified).await.is_err() {
                return;
            }
        }
    }

    /// Until the search has ended, at most `within`.
    async fn ended(&self, within: Duration) {
        let until = Instant::now() + within;
        loop {
            let notified = self.changed.notified();
            if !self.running() {
                return;
            }
            if tokio::time::timeout_at(until, notified).await.is_err() {
                return;
            }
        }
    }
}

impl Searches {
    fn held(&self) -> MutexGuard<'_, HashMap<String, Arc<Search>>> {
        self.held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The search `id` names, as `caller` reaches it: as an operation, only its own account's.
    fn reach(&self, id: &str, caller: Option<&Caller>) -> BridgeResult<Arc<Search>> {
        self.expire();
        self.held()
            .get(id)
            .filter(|search| visible(search.owner.as_ref(), caller, ListScope::Account))
            .cloned()
            .ok_or_else(not_found)
    }

    /// Stop and drop every search nobody read for [`IDLE`].
    fn expire(&self) {
        let now = Instant::now();
        self.held().retain(|_, search| {
            let idle = search.idle(now);
            if idle {
                search.stop.store(true, Ordering::Release);
            }
            !idle
        });
    }

    /// Make every search as if nobody read it for `by` more: idle expiry without the wait.
    #[cfg(test)]
    pub(super) fn age_all(&self, by: Duration) {
        for search in self.held().values() {
            let mut found = search.found();
            found.read_at = found.read_at.checked_sub(by).unwrap_or(found.read_at);
        }
    }

    /// Stop every search: the broker is shutting down.
    pub(super) fn stop_all(&self) {
        for search in self.held().values() {
            search.stop.store(true, Ordering::Release);
        }
    }
}

impl Broker {
    pub(super) async fn on_searches(&self, request: RequestBody) -> BridgeResult<ResponseBody> {
        let (what, done) = match request {
            RequestBody::SearchStart(input) => (
                "search_start",
                self.search_start(input)
                    .await
                    .map(ResponseBody::SearchResults),
            ),
            RequestBody::SearchRead(input) => (
                "search_read",
                self.search_read(input).map(ResponseBody::SearchResults),
            ),
            RequestBody::SearchStop(input) => (
                "search_stop",
                self.search_stop(input)
                    .await
                    .map(ResponseBody::SearchResults),
            ),
            RequestBody::SearchList(input) => (
                "search_list",
                Ok(ResponseBody::Searches(self.search_list(input))),
            ),
            RequestBody::OperationStart(_)
            | RequestBody::OperationGet(_)
            | RequestBody::OperationRead(_)
            | RequestBody::OperationCancel(_)
            | RequestBody::OperationList(_)
            | RequestBody::OperationWait(_)
            | RequestBody::OperationsChanged(_)
            | RequestBody::FileRead(_)
            | RequestBody::FileList(_)
            | RequestBody::FileWrite(_)
            | RequestBody::FileEdit(_)
            | RequestBody::FileInfo(_)
            | RequestBody::FileMkdir(_)
            | RequestBody::FileMove(_)
            | RequestBody::FileDelete(_)
            | RequestBody::FileSearch(_)
            | RequestBody::ConfigGet(_)
            | RequestBody::ConfigSet(_)
            | RequestBody::ProcessList(_)
            | RequestBody::ProcessKill(_)
            | RequestBody::UrlRead(_)
            | RequestBody::OperationInput(_)
            | RequestBody::OperationResize(_)
            | RequestBody::BrokerCapabilities(_)
            | RequestBody::PdfRead(_)
            | RequestBody::PdfWrite(_)
            | RequestBody::PdfEdit(_) => (
                "search request",
                Err(BridgeError::new("internal_error", "not a search request")),
            ),
        };
        if let Err(error) = &done {
            trace::refused(what, error);
        }
        done
    }

    /// Validate, make room, start the search on the blocking pool, and answer with its first
    /// page, or with the first page's refusal (a bad pattern, a missing directory) and no
    /// search held.
    async fn search_start(&self, input: SearchStartInput) -> BridgeResult<SearchResults> {
        if input.pattern.is_empty() {
            return Err(invalid("pattern must not be empty"));
        }
        if !(1..=MAX_SESSION_RESULTS).contains(&input.max_results) {
            return Err(invalid(format!(
                "max_results must be 1..={MAX_SESSION_RESULTS}"
            )));
        }
        if !(1..=MAX_SEARCH_PAGE).contains(&input.page_size) {
            return Err(invalid(format!("page_size must be 1..={MAX_SEARCH_PAGE}")));
        }
        if input.context_lines > MAX_SEARCH_CONTEXT {
            return Err(invalid(format!(
                "context_lines must be 0..={MAX_SEARCH_CONTEXT}"
            )));
        }
        if self.shared.lock().closing {
            return Err(BridgeError::new(
                "shutting_down",
                "The broker is shutting down and starts no search",
            ));
        }
        let searches = &self.shared.searches;
        searches.expire();
        let search = {
            let mut held = searches.held();
            if held.values().filter(|search| search.running()).count() >= MAX_RUNNING_SEARCHES {
                return Err(full());
            }
            if held.len() >= MAX_HELD_SEARCHES {
                // Make room by dropping the finished search read longest ago.
                let oldest = held
                    .values()
                    .filter(|search| !search.running())
                    .min_by_key(|search| search.found().read_at)
                    .map(|search| search.id.clone())
                    .ok_or_else(full)?;
                held.remove(&oldest);
            }
            let search = Arc::new(Search {
                id: uuid::Uuid::new_v4().to_string(),
                owner: input.caller.clone(),
                asked: FileSearchInput {
                    path: input.path.clone(),
                    pattern: input.pattern.clone(),
                    target: input.target,
                    regex: input.regex,
                    case_sensitive: input.case_sensitive,
                    glob: input.glob.clone(),
                    include_ignored: input.include_ignored,
                    context_lines: input.context_lines,
                    max_results: MAX_SEARCH_RESULTS,
                    cursor: None,
                },
                max_results: input.max_results as usize,
                started_at_ms: now_ms(),
                stop: AtomicBool::new(false),
                found: Mutex::new(Found {
                    path: input.path.clone(),
                    matches: Vec::new(),
                    files_searched: 0,
                    files_skipped: 0,
                    pages: 0,
                    running: true,
                    complete: false,
                    stopped_by: None,
                    error: None,
                    read_at: Instant::now(),
                    read_at_ms: now_ms(),
                }),
                changed: Notify::new(),
            });
            held.insert(search.id.clone(), search.clone());
            search
        };
        let (workspace, policy) = (
            self.shared.workspace.clone(),
            self.shared.config.exec_policy,
        );
        let job = search.clone();
        tokio::task::spawn_blocking(move || job.run(workspace, policy));
        search.first_page(FIRST_WAIT).await;
        let failed = {
            let found = search.found();
            match (&found.error, found.matches.is_empty()) {
                (Some(error), true) => Some(error.clone()),
                _ => None,
            }
        };
        if let Some(error) = failed {
            searches.held().remove(&search.id);
            return Err(error);
        }
        trace::line(
            &format!("search {}", search.id),
            &trace::shorten(
                format!("{:?} under {}", input.pattern, search.found().path),
                400,
            ),
        );
        search.page(0, input.page_size)
    }

    fn search_read(&self, input: SearchReadInput) -> BridgeResult<SearchResults> {
        if !(1..=MAX_SEARCH_PAGE).contains(&input.page_size) {
            return Err(invalid(format!("page_size must be 1..={MAX_SEARCH_PAGE}")));
        }
        let search = self
            .shared
            .searches
            .reach(&input.search_id, input.caller.as_ref())?;
        search.touch();
        search.page(input.offset, input.page_size)
    }

    async fn search_stop(&self, input: SearchStopInput) -> BridgeResult<SearchResults> {
        let search = self
            .shared
            .searches
            .reach(&input.search_id, input.caller.as_ref())?;
        search.touch();
        search.stop.store(true, Ordering::Release);
        // A page ends within SESSION_PAGE; the answer says the search has stopped.
        search.ended(SESSION_PAGE * 2).await;
        let found = search.found().matches.len() as u64;
        search.page(found, 1)
    }

    fn search_list(&self, input: SearchListInput) -> SearchList {
        let searches = &self.shared.searches;
        searches.expire();
        let mut list: Vec<SearchSummary> = searches
            .held()
            .values()
            .filter(|search| {
                visible(
                    search.owner.as_ref(),
                    input.caller.as_ref(),
                    ListScope::Account,
                )
            })
            .map(|search| search.summary())
            .collect();
        list.sort_by(|a, b| {
            b.started_at_ms
                .cmp(&a.started_at_ms)
                .then_with(|| b.search_id.cmp(&a.search_id))
        });
        SearchList { searches: list }
    }
}
