//! Steps: believe a step (`check`), refuse it unless it is fresh and new, record it (`journal`),
//! run it as root, and answer for it. The same step asked for again is waited for, or
//! answered from its record; never run twice.
//!
//! # Owns
//!
//! The journal, `<state>/steps/`: a file per step started.
//!
//! # Serves
//!
//! `Steps::run` and `Steps::facts`, for the helper's socket (`crate::serve`).
//!
//! # Settings
//!
//! None of its own: what the installer pinned (`crate::config`).
//!
//! # Depends on
//!
//! `devagotchi_machine_engine::execution::run_tail` (the child, its group, its deadline),
//! `devagotchi_contracts` (the statement and its rules).

pub mod check;
pub mod journal;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use devagotchi_contracts::*;
use ed25519_dalek::VerifyingKey;
use tokio::sync::watch;

use crate::config::HelperConfig;
use journal::Record;

/// How far ahead of this machine's clock a step's approval may be: two clocks never agree.
const CLOCK_SKEW_MS: u64 = 60_000;

/// What every root step runs with, and nothing else.
pub const ENVIRONMENT: [(&str, &str); 6] = [
    (
        "PATH",
        "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
    ),
    ("HOME", "/root"),
    ("LANG", "C.UTF-8"),
    ("LOGNAME", "root"),
    ("USER", "root"),
    ("SHELL", "/bin/sh"),
];

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or_default()
}

pub struct Steps {
    key: VerifyingKey,
    hub: String,
    machine: String,
    facts: RootHelperFacts,
    dir: PathBuf,
    /// The steps running now, each with where its end will be told.
    running: Mutex<HashMap<String, watch::Receiver<Option<RootStepState>>>>,
}

impl Steps {
    /// Open the journal under the config's state directory and settle what a stop left.
    pub fn open(config: &HelperConfig) -> BridgeResult<Arc<Self>> {
        let dir = PathBuf::from(&config.state).join("steps");
        journal::open(&dir)?;
        journal::settle(&dir, now_ms())?;
        Ok(Arc::new(Self {
            key: config.key()?,
            hub: config.hub(),
            machine: config.machine.clone(),
            facts: config.facts()?,
            dir,
            running: Mutex::new(HashMap::new()),
        }))
    }

    pub fn facts(&self) -> RootHelperFacts {
        self.facts.clone()
    }

    /// Run `signed` once, waiting up to `wait_ms` for it; asked again, wait for the same run
    /// or answer how it ended.
    pub async fn run(
        self: &Arc<Self>,
        signed: &SignedRootStep,
        wait_ms: u64,
    ) -> BridgeResult<RootStepState> {
        let step = check::verify(signed, &self.key, &self.hub, &self.machine)?;
        let wait = Duration::from_millis(wait_ms.min(MAX_ROOT_STEP_WAIT_MS));
        // Decided under the lock, waited for after it.
        let (ended, started_at) = {
            let mut running = self.running.lock().expect("running steps");
            if let Some(ended) = running.get(&step.id) {
                (ended.clone(), None)
            } else {
                self.start(&mut running, &step)?
            }
        };
        Ok(wait_for(ended, wait, &step.id, started_at).await)
    }

    /// Start `step` unless it has a record; the caller holds the lock on the running steps, so
    /// two requests for one step cannot both start it.
    #[allow(clippy::type_complexity)]
    fn start(
        self: &Arc<Self>,
        running: &mut HashMap<String, watch::Receiver<Option<RootStepState>>>,
        step: &RootStep,
    ) -> BridgeResult<(watch::Receiver<Option<RootStepState>>, Option<u64>)> {
        if let Some(record) = journal::read(&self.dir, &step.id)? {
            return Ok((watch::channel(Some(record.state)).1, None));
        }
        let now = now_ms();
        if now > step.startable_until {
            return Err(BridgeError::new(
                "step_expired",
                "this step's approval is more than ten minutes old: ask for it again",
            ));
        }
        if step.approved_at > now + CLOCK_SKEW_MS {
            return Err(BridgeError::new(
                "step_from_the_future",
                "this step was approved later than this machine's clock says it is now: set the clock",
            ));
        }
        journal::settle(&self.dir, now)?;
        let record = Record {
            step: step.clone(),
            started_at: now,
            ended_at: None,
            state: state(
                &step.id,
                OperationState::Running,
                None,
                String::new(),
                false,
                0,
            ),
        };
        // Recorded before it starts: an id with a record never runs again.
        if !journal::create(&self.dir, &record)? {
            let record = journal::read(&self.dir, &step.id)?.ok_or_else(|| {
                BridgeError::new("journal", "a step's record went while it was read")
            })?;
            return Ok((watch::channel(Some(record.state)).1, None));
        }
        let (tell, ended) = watch::channel(None);
        running.insert(step.id.clone(), ended.clone());
        let steps = Arc::clone(self);
        tokio::spawn(async move { steps.execute(record, tell).await });
        Ok((ended, Some(now)))
    }

    /// Run a recorded step, record how it ended, and tell whoever waits.
    async fn execute(
        self: Arc<Self>,
        mut record: Record,
        tell: watch::Sender<Option<RootStepState>>,
    ) {
        let step = &record.step;
        eprintln!(
            "devagotchi-root-helper: {} started for {} ({}): {:?} in {}",
            step.id, step.account, step.client, step.argv, step.cwd
        );
        let started = std::time::Instant::now();
        let mut ended = run_as_root(step).await;
        ended.ms = started.elapsed().as_millis() as u64;
        eprintln!(
            "devagotchi-root-helper: {} ended {:?}, exit code {:?}, {} ms",
            step.id, ended.state, ended.exit_code, ended.ms
        );
        record.ended_at = Some(now_ms());
        record.state = ended.clone();
        if let Err(error) = journal::finish(&self.dir, &record) {
            eprintln!(
                "devagotchi-root-helper: {}: {}",
                record.step.id, error.message
            );
        }
        let _ = tell.send(Some(ended));
        self.running
            .lock()
            .expect("running steps")
            .remove(&record.step.id);
    }
}

/// A step's state as the answer carries it.
fn state(
    id: &str,
    state: OperationState,
    exit_code: Option<i32>,
    output: String,
    truncated: bool,
    ms: u64,
) -> RootStepState {
    RootStepState {
        id: id.to_string(),
        state,
        exit_code,
        output,
        truncated,
        ms,
    }
}

/// How the run of a step ended, or that it still runs when `wait` passes first.
async fn wait_for(
    mut ended: watch::Receiver<Option<RootStepState>>,
    wait: Duration,
    id: &str,
    started_at: Option<u64>,
) -> RootStepState {
    let done = tokio::time::timeout(wait, ended.wait_for(Option::is_some)).await;
    if let Ok(Ok(done)) = done {
        if let Some(done) = done.clone() {
            return done;
        }
    }
    let ms = started_at
        .map(|at| now_ms().saturating_sub(at))
        .unwrap_or(0);
    state(id, OperationState::Running, None, String::new(), false, ms)
}

#[cfg(unix)]
async fn run_as_root(step: &RootStep) -> RootStepState {
    use devagotchi_machine_engine::execution::{BoundedFailure, TailChild, run_tail};
    use std::ffi::OsString;
    use std::path::Path;
    let args: Vec<OsString> = step.argv[1..].iter().map(OsString::from).collect();
    let env: Vec<(OsString, OsString)> = ENVIRONMENT
        .iter()
        .map(|(name, value)| (OsString::from(name), OsString::from(value)))
        .collect();
    let ran = run_tail(TailChild {
        program: Path::new(&step.argv[0]),
        args: &args,
        env: &env,
        cwd: Path::new(&step.cwd),
        deadline: Duration::from_millis(step.timeout_ms),
        kept: ROOT_STEP_OUTPUT_BYTES,
    })
    .await;
    match ran {
        Ok(ended) => {
            let outcome = if ended.timed_out {
                OperationState::TimedOut
            } else if ended.code == Some(0) {
                OperationState::Succeeded
            } else {
                OperationState::Failed
            };
            let output = String::from_utf8_lossy(&ended.output).into_owned();
            state(&step.id, outcome, ended.code, output, ended.truncated, 0)
        }
        Err(BoundedFailure::Start(why)) => state(
            &step.id,
            OperationState::Failed,
            None,
            format!("could not start: {why}"),
            false,
            0,
        ),
        Err(other) => state(
            &step.id,
            OperationState::Unknown,
            None,
            format!("{other:?}"),
            false,
            0,
        ),
    }
}

#[cfg(not(unix))]
async fn run_as_root(step: &RootStep) -> RootStepState {
    state(
        &step.id,
        OperationState::Failed,
        None,
        "root steps run on Linux and macOS machines".into(),
        false,
        0,
    )
}
