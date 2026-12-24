//! One step's commands, run in order as jobs of this user's broker (the broker owns them: they
//! keep running past a lost wait), each one's output followed into the run as it is written, and
//! stopped when the operator stops the run. A command that does not end well ends the step there.

use std::{path::PathBuf, sync::Arc, time::Duration};

use devagotchi_contracts::{
    Caller, GetInput, MAX_OUTPUT_PAGE_BYTES, OperationState, ReadInput, RequestBody, ResponseBody,
    StartInput, WaitInput,
};
use devagotchi_deploy::{
    plan::command::Command,
    run::{
        Ended,
        desk::{Desk, Runner, Upload, now},
        model::RunState,
    },
};

/// Longest a deploy command runs before the broker stops it: an hour (an install pulls images).
pub const DEADLINE_MS: u64 = 60 * 60 * 1000;
/// How long one wait on a running command holds, so a stop in the view is seen within it.
const POLL_MS: u64 = 1_000;

/// The machine engine as the desk's runner: each step's commands, as this adapter's caller,
/// through the broker at `socket`, on a task of their own.
pub struct BrokerRunner {
    pub desk: std::sync::Weak<Desk>,
    pub socket: PathBuf,
    pub caller: Caller,
}

impl Runner for BrokerRunner {
    fn run(&self, run: String, step: String, commands: Vec<Command>, upload: Option<Upload>) {
        let Some(desk) = self.desk.upgrade() else {
            tracing::error!(target: "deploy", run, step, "the desk is gone: the step's commands are not run");
            return;
        };
        tracing::info!(target: "deploy", run, step, commands = commands.len(), "running a step's commands");
        tokio::spawn(execute(
            desk,
            self.socket.clone(),
            self.caller.clone(),
            run,
            step,
            commands,
            upload,
        ));
    }
}

/// Run `commands` of `step` in `run`, as `caller`, through the broker at `socket`.
pub async fn execute(
    desk: Arc<Desk>,
    socket: PathBuf,
    caller: Caller,
    run: String,
    step: String,
    commands: Vec<Command>,
    upload: Option<Upload>,
) {
    if let Some(upload) = upload {
        let laid = tokio::task::spawn_blocking(move || {
            devagotchi_deploy::upload::lay_out(&upload.folder, &upload.parent)
        })
        .await;
        let failed = match laid {
            Ok(Ok(_)) => None,
            Ok(Err(error)) => Some(format!("the upload could not be laid out here: {error}")),
            Err(error) => Some(format!("the upload could not be laid out here: {error}")),
        };
        if let Some(why) = failed {
            let _ = desk
                .change(&run, |r| {
                    r.command_ended(&step, 0, Ended::NotRun(why), now())
                })
                .await;
            return;
        }
    }
    for (n, command) in commands.into_iter().enumerate() {
        tracing::info!(target: "deploy", run, step, n, label = command.label.as_str(), "starting a command");
        let ended = one(&desk, &socket, &caller, &run, &step, n, command).await;
        tracing::info!(target: "deploy", run, step, n, ended = ?ended, "a command ended");
        let ok = ended == Ended::Exited(0);
        let _ = desk
            .change(&run, |r| r.command_ended(&step, n, ended, now()))
            .await;
        if !ok {
            return;
        }
    }
}

/// Run one command and say how it ended.
async fn one(
    desk: &Desk,
    socket: &std::path::Path,
    caller: &Caller,
    run: &str,
    step: &str,
    n: usize,
    command: Command,
) -> Ended {
    let call = |body: RequestBody| devagotchi_ipc::request(socket, body);
    let start = StartInput {
        idempotency_key: crate::run::unique("deploy"),
        executable: command.program.clone(),
        args: command.args.clone(),
        command: None,
        shell: None,
        cwd: None,
        deadline_ms: DEADLINE_MS,
        interactive: None,
        combined_output: true,
        caller: Some(caller.clone()),
    };
    let operation = match call(RequestBody::OperationStart(start)).await {
        Ok(ResponseBody::Start(output)) => output.operation,
        Ok(other) => return Ended::NotRun(crate::unexpected("start", &other).message),
        Err(error) => return Ended::NotRun(error.message),
    };
    let _ = desk
        .change(run, |r| r.command_started(step, n, now()))
        .await;
    let id = operation.operation_id;
    let mut cursor = 0;
    loop {
        // The output written so far, into the run.
        loop {
            let page = call(RequestBody::OperationRead(ReadInput {
                operation_id: id.clone(),
                cursor,
                max_bytes: MAX_OUTPUT_PAGE_BYTES,
                caller: Some(caller.clone()),
            }))
            .await;
            let page = match page {
                Ok(ResponseBody::Output(page)) => page,
                Ok(other) => return Ended::NotRun(crate::unexpected("output", &other).message),
                Err(error) => return Ended::NotRun(error.message),
            };
            let text: String = page
                .frames
                .iter()
                .map(|frame| frame.text.as_str())
                .collect();
            if !text.is_empty() {
                let _ = desk.change(run, |r| r.output(step, n, &text, now())).await;
            }
            let moved = page.next_cursor != cursor;
            cursor = page.next_cursor;
            let settled = page.operation.state.terminal() && page.operation.output_complete;
            if settled && !page.has_more {
                return ended(&page.operation);
            }
            if !page.has_more || !moved {
                break;
            }
        }
        // Stopped in the view: the broker stops the job, and the step says so.
        let stopped = desk
            .view(run)
            .await
            .is_ok_and(|view| view.state == RunState::Stopped);
        if stopped {
            let _ = call(RequestBody::OperationCancel(GetInput {
                operation_id: id.clone(),
                caller: Some(caller.clone()),
            }))
            .await;
            return Ended::Cancelled;
        }
        let waited = call(RequestBody::OperationWait(WaitInput {
            operation_id: id.clone(),
            output_after: Some(cursor),
            timeout_ms: POLL_MS,
            caller: Some(caller.clone()),
        }))
        .await;
        if let Err(error) = waited {
            return Ended::NotRun(error.message);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// How a settled job ended, in the run's terms.
fn ended(operation: &devagotchi_contracts::OperationView) -> Ended {
    match (&operation.state, operation.exit_code) {
        (OperationState::Succeeded | OperationState::Failed, Some(code)) => Ended::Exited(code),
        (OperationState::Succeeded, None) => Ended::Exited(0),
        (OperationState::TimedOut, _) => Ended::TimedOut,
        (OperationState::Cancelled, _) => Ended::Cancelled,
        (OperationState::Failed, None)
        | (OperationState::Interrupted | OperationState::Unknown, _)
        | (OperationState::Accepted | OperationState::Running, _) => Ended::NotRun(
            operation
                .detail
                .clone()
                .unwrap_or_else(|| format!("the machine engine says it is {:?}", operation.state)),
        ),
    }
}
