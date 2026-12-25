//! `run`: one call that starts a command, waits a bounded time for it, and returns its
//! output, over whatever reaches the broker (this machine's local IPC, or the hub's link to
//! a machine). It is the broker's own operation underneath, so a command that outlasts the
//! wait keeps running and stays observable with the operation tools; nothing here owns a job.

use std::{
    future::Future,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use devagotchi_contracts::{
    BridgeError, Caller, MAX_OUTPUT_PAGE_BYTES, OperationState, ReadInput, RequestBody,
    ResponseBody, StartInput, WaitInput,
};

use crate::unexpected;

/// Default and largest wait for a result. MCP clients give up on a call after about a
/// minute, so the wait stays under it; the command itself may run longer.
pub const DEFAULT_WAIT_S: u64 = 30;
pub const MAX_WAIT_S: u64 = 50;
/// Default and largest run time before the broker stops the command: an hour by default,
/// a day at most (the broker's own limit), so a long build or test run finishes.
pub const DEFAULT_TIMEOUT_S: u64 = 60 * 60;
pub const MAX_TIMEOUT_S: u64 = devagotchi_contracts::MAX_DEADLINE_MS / 1000;
/// Output handed back in one answer: the end of it, which is where results and errors are.
/// 16 KiB (token economy, TOK4); the rest stays readable with operation_read.
pub const OUTPUT_LIMIT: usize = 16 * 1024;

/// An id no other in this process, or in another process, has used: a run's retry key, an
/// adapter's client name.
pub fn unique(prefix: &str) -> String {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "{prefix}-{}-{nanos}-{}",
        std::process::id(),
        COUNT.fetch_add(1, Ordering::Relaxed)
    )
}

/// The start request of one `run`: a shell line (in `shell`, else the machine's default), stdout
/// and stderr on one pipe so the output keeps the order it was written, stopped after
/// `timeout_s` seconds.
pub fn start(
    idempotency_key: String,
    command: String,
    shell: Option<String>,
    cwd: Option<String>,
    timeout_s: u64,
    caller: Caller,
) -> StartInput {
    StartInput {
        idempotency_key,
        executable: String::new(),
        args: Vec::new(),
        command: Some(command),
        shell,
        cwd,
        deadline_ms: timeout_s * 1000,
        caller: Some(caller),
        interactive: None,
        combined_output: true,
    }
}

/// What a run came to.
#[derive(Debug)]
pub struct Ran {
    pub operation_id: String,
    pub state: OperationState,
    pub exit_code: Option<i32>,
    /// stdout and stderr together, in the order written; at most [`OUTPUT_LIMIT`] bytes.
    pub output: String,
    /// The start of the output was cut, here or by the broker's retention.
    pub truncated: bool,
    /// Bytes of output read and cut here, before what is kept.
    pub cut: u64,
    /// Older output the broker no longer kept.
    pub gap: bool,
    /// The cursor after the last output read: where to follow a command still running
    /// without seeing that output again.
    pub cursor: u64,
}

/// Why a run did not come back with output.
#[derive(Debug)]
pub enum Failed {
    /// Nothing was started.
    NotStarted(BridgeError),
    /// The command was started; then this went wrong. It may still be running.
    Started {
        operation_id: String,
        error: BridgeError,
    },
    /// The caller stopped waiting. The command keeps running.
    Cancelled { operation_id: String },
}

/// `value` within 1..=`max`, or `default` when absent.
pub fn bounded(value: Option<u64>, default: u64, max: u64, name: &str) -> Result<u64, BridgeError> {
    match value.unwrap_or(default) {
        n if (1..=max).contains(&n) => Ok(n),
        _ => Err(BridgeError::new(
            "invalid_request",
            format!("{name} must be 1..={max}"),
        )),
    }
}

/// Keep the last `limit` bytes of `text`, starting at a whole line when one begins in the
/// first half of what is kept, else at a character boundary.
pub fn tail(text: String, limit: usize) -> (String, bool) {
    if text.len() <= limit {
        return (text, false);
    }
    let mut start = text.len() - limit;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    if let Some(newline) = text[start..].find('\n')
        && newline < limit / 2
    {
        start += newline + 1;
    }
    (text[start..].to_owned(), true)
}

/// Start `start` through `call`, wait up to `wait_s` seconds for it to finish (one held
/// request: the broker answers the moment it does), then read the output it had written by
/// then, all as `start`'s caller. `cancelled` resolving stops the wait or the reading and leaves
/// the command running.
pub async fn run<C, F>(
    call: C,
    start: StartInput,
    wait_s: u64,
    cancelled: impl Future<Output = ()>,
) -> Result<Ran, Failed>
where
    C: Fn(RequestBody) -> F,
    F: Future<Output = Result<ResponseBody, BridgeError>>,
{
    tokio::pin!(cancelled);
    // The wait and the reads go as whoever started it: the broker answers no one else.
    let caller = start.caller.clone();
    let operation = match call(RequestBody::OperationStart(start)).await {
        Ok(ResponseBody::Start(output)) => output.operation,
        Ok(other) => return Err(Failed::NotStarted(unexpected("start", &other))),
        Err(error) => return Err(Failed::NotStarted(granted_only(error))),
    };
    let id = operation.operation_id;
    let started = |error| Failed::Started {
        operation_id: id.clone(),
        error,
    };
    let mut state = operation.state;
    let mut exit_code = operation.exit_code;
    if !state.terminal() {
        let wait = call(RequestBody::OperationWait(WaitInput {
            operation_id: id.clone(),
            output_after: None,
            timeout_ms: wait_s * 1000,
            caller: caller.clone(),
        }));
        let view = tokio::select! {
            biased;
            _ = &mut cancelled => return Err(Failed::Cancelled { operation_id: id.clone() }),
            view = wait => view,
        };
        match view {
            Ok(ResponseBody::Operation(view)) => {
                state = view.state;
                exit_code = view.exit_code;
            }
            Ok(other) => return Err(started(unexpected("operation", &other))),
            Err(error) => return Err(started(error)),
        }
    }
    let mut text = String::new();
    let mut seen = 0usize;
    let mut gap = false;
    let mut cursor = 0;
    let mut follow;
    // The output written by the time of the first read, and no more: a command still
    // writing fast is not chased past the wait it was given.
    let mut until = None;
    loop {
        let read = call(RequestBody::OperationRead(ReadInput {
            operation_id: id.clone(),
            cursor,
            max_bytes: MAX_OUTPUT_PAGE_BYTES,
            caller: caller.clone(),
        }));
        let page = tokio::select! {
            biased;
            _ = &mut cancelled => return Err(Failed::Cancelled { operation_id: id.clone() }),
            page = read => page,
        };
        let page = match page {
            Ok(ResponseBody::Output(page)) => page,
            Ok(other) => return Err(started(unexpected("output", &other))),
            Err(error) => return Err(started(error)),
        };
        gap |= page.gap;
        follow = page.next_cursor;
        for frame in &page.frames {
            seen += frame.text.len();
            text.push_str(&frame.text);
        }
        if text.len() > 4 * OUTPUT_LIMIT {
            text = tail(text, OUTPUT_LIMIT).0;
        }
        let written = *until.get_or_insert(page.latest_sequence);
        if !page.has_more || page.next_cursor == cursor || page.next_cursor >= written {
            break;
        }
        cursor = page.next_cursor;
    }
    let output = tail(text, OUTPUT_LIMIT).0;
    let cut = seen - output.len();
    Ok(Ran {
        cut: cut as u64,
        operation_id: id,
        state,
        exit_code,
        truncated: cut > 0 || gap,
        gap,
        output,
        cursor: follow,
    })
}

/// What `ran`'s answer says to do next: how to follow a command still running after the
/// `wait_s` it was given, and how much output was cut and how to read it or print less.
/// `machine` names where it runs, through a hub.
pub fn next(ran: &Ran, wait_s: u64, machine: Option<&str>) -> Option<String> {
    let at = machine.map_or(String::new(), |machine| format!("machine {machine}, "));
    let running = (!ran.state.terminal()).then(|| {
        format!(
            "Still running after {wait_s} s. Follow it with operation_wait or operation_read ({at}operation_id {}, cursor {}), or stop it with operation_cancel.",
            ran.operation_id, ran.cursor
        )
    });
    let cut = ran.truncated.then(|| {
        let older = if ran.gap {
            ", and older output was no longer kept"
        } else {
            ""
        };
        format!(
            "The first {} bytes of output were cut{older}: read them with operation_read ({at}operation_id {}, cursor 0), or print less (tail, grep, a quieter flag).",
            ran.cut, ran.operation_id
        )
    });
    match (running, cut) {
        (None, None) => None,
        (one, None) | (None, one) => one,
        (Some(running), Some(cut)) => Some(format!("{running} {cut}")),
    }
}

/// A broker that runs only granted programs refuses `run`'s command line; say what works.
fn granted_only(error: BridgeError) -> BridgeError {
    if error.code != "command_not_allowed" {
        return error;
    }
    BridgeError::new(
        &error.code,
        "This broker runs only granted programs, so a command line is refused. Start a granted program with operation_start (its executable and args), or ask the person to set \"exec_policy\": \"account\" in the broker's broker.json.",
    )
}

#[cfg(test)]
mod tests;
