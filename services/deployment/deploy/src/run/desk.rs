//! The desk: the runs of this process (one AI session's `devagotchi mcp`), each with its record on
//! disk and the watchers that wait on it. Every change to a run goes through [`Desk::change`],
//! which writes what happened to the run's record (`<state>/deploy/runs/<run>.jsonl`, scrubbed,
//! one JSON line each) before anyone is woken, so the record holds everything the view showed.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::sync::watch;

use super::{
    Record, Run,
    model::{Act, Driver, Refusal, RunView, Turn},
};
use crate::plan::{Plan, PlanError, command::Command, links::Catalog};

/// Milliseconds since 1970, the run's one clock.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// A run's id: `r` and 12 random hex digits.
pub fn new_id() -> Result<String, Refusal> {
    let mut bytes = [0u8; 6];
    getrandom::fill(&mut bytes).map_err(|error| {
        Refusal::new(
            "unavailable",
            format!("no randomness for a run's id: {error}"),
            "Try again.",
        )
    })?;
    Ok(format!(
        "r{}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    ))
}

/// One run and those who wait on it.
pub struct Cell {
    pub run: tokio::sync::Mutex<Run>,
    /// Every change.
    seq: watch::Sender<u64>,
    /// Only what the AI must know.
    milestone: watch::Sender<u64>,
    record: PathBuf,
}

/// Who runs a step's commands: the machine engine, through whoever holds the broker's address
/// (`devagotchi mcp --deploy`'s executor). Each call starts the commands and returns at once.
pub trait Runner: Send + Sync {
    fn run(&self, run: String, step: String, commands: Vec<Command>, upload: Option<Upload>);
}

/// An upload to lay out before a step's commands: the folder, and the attempt's folder it goes in.
pub struct Upload {
    pub folder: String,
    pub parent: PathBuf,
}

/// The runs of this process.
pub struct Desk {
    dir: PathBuf,
    plan: Result<Plan, PlanError>,
    /// Where the plan came from, said on every run.
    source: String,
    catalog: Arc<dyn Catalog>,
    runs: Mutex<HashMap<String, Arc<Cell>>>,
    runner: std::sync::OnceLock<Arc<dyn Runner>>,
    pub(super) secrets: std::sync::OnceLock<Arc<dyn devagotchi_vault::source::SecretSource>>,
}

fn unavailable(what: &str, error: impl std::fmt::Display) -> Refusal {
    Refusal::new(
        "unavailable",
        format!("{what}: {error}"),
        "Check the disk this computer keeps Devagotchi's state on, then try again.",
    )
}

impl Desk {
    /// The desk for the state directory `state` (its runs under `state/deploy/runs`), following
    /// `plan`, which came from `source`.
    pub fn new(
        state: &Path,
        plan: Result<Plan, PlanError>,
        source: &str,
        catalog: Arc<dyn Catalog>,
    ) -> Self {
        Self {
            dir: state.join("deploy").join("runs"),
            plan,
            source: source.to_string(),
            catalog,
            runs: Mutex::new(HashMap::new()),
            runner: std::sync::OnceLock::new(),
            secrets: std::sync::OnceLock::new(),
        }
    }

    /// Where a secret typed on a run's page is kept, and a referenced one read: the one seam
    /// (`devagotchi_vault::source::this_computer`). Set once, by whoever holds the state directory.
    pub fn keep_secrets_in(&self, source: Arc<dyn devagotchi_vault::source::SecretSource>) {
        let _ = self.secrets.set(source);
    }

    /// The source this desk keeps secrets in, when it has one.
    pub fn secrets(&self) -> Option<&Arc<dyn devagotchi_vault::source::SecretSource>> {
        self.secrets.get()
    }

    /// Where the plan came from.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The plan this desk follows, or why it cannot.
    pub fn plan(&self) -> Result<&Plan, Refusal> {
        self.plan.as_ref().map_err(|error| {
            Refusal::new(
                "deploy_plan_unreadable",
                format!("The plan this build carries cannot be followed: {error}."),
                "Follow deploy/SETUP.md by hand, and report this build.",
            )
        })
    }

    /// A new run, driven by `driver`, its record begun on disk.
    pub async fn start(&self, driver: Driver) -> Result<RunView, Refusal> {
        let plan = self.plan()?.clone();
        let id = new_id()?;
        let record = self.dir.join(format!("{id}.jsonl"));
        tokio::fs::create_dir_all(&self.dir)
            .await
            .map_err(|error| unavailable("the runs' folder could not be made", error))?;
        let now = now();
        let mut run = Run::new(
            id.clone(),
            plan,
            driver,
            record.display().to_string(),
            now,
            self.catalog.clone(),
            self.dir.join(&id).join("upload"),
        );
        run.plan_source = self.source.clone();
        let head = serde_json::json!({
            "type": "run",
            "run": id,
            "schema": super::model::RUN_SCHEMA,
            "plan": run.plan.schema,
            "plan_source": run.plan_source,
            "driver": run.driver,
            "started_at": now,
        });
        write(
            &record,
            std::iter::once(head).chain(lines(run.take_unwritten())),
        )
        .await
        .map_err(|error| unavailable("the run's record could not be written", error))?;
        let view = run.view();
        let cell = Arc::new(Cell {
            seq: watch::channel(run.seq).0,
            milestone: watch::channel(run.milestone).0,
            run: tokio::sync::Mutex::new(run),
            record,
        });
        self.runs
            .lock()
            .map_err(|_| unavailable("the runs", "poisoned"))?
            .insert(id, cell);
        Ok(view)
    }

    /// The run `id` of this process.
    pub fn cell(&self, id: &str) -> Result<Arc<Cell>, Refusal> {
        self.runs
            .lock()
            .map_err(|_| unavailable("the runs", "poisoned"))?
            .get(id)
            .cloned()
            .ok_or_else(|| {
                Refusal::new(
                    "deploy_run_unknown",
                    format!("No run {id:?} in this session."),
                    "Start one with deploy_run_start; a run lives as long as the AI session that started it.",
                )
            })
    }

    /// Change the run `id` with `change`; what it did is written to the run's record, then every
    /// watcher is woken.
    pub async fn change<T>(
        &self,
        id: &str,
        change: impl FnOnce(&mut Run) -> T,
    ) -> Result<T, Refusal> {
        let cell = self.cell(id)?;
        let mut run = cell.run.lock().await;
        let answer = change(&mut run);
        let unwritten = run.take_unwritten();
        if !unwritten.is_empty() {
            write(&cell.record, lines(unwritten))
                .await
                .map_err(|error| unavailable("the run's record could not be written", error))?;
        }
        cell.seq.send_replace(run.seq);
        cell.milestone.send_replace(run.milestone);
        Ok(answer)
    }

    /// Who runs the steps' commands; set once, by whoever holds the broker's address.
    pub fn set_runner(&self, runner: Arc<dyn Runner>) {
        let _ = self.runner.set(runner);
    }

    /// Hand `commands` of `step` to the runner, with the step's upload laid out first.
    pub async fn launch(
        &self,
        run: &str,
        step: &str,
        commands: Vec<Command>,
    ) -> Result<(), Refusal> {
        let Some(runner) = self.runner.get().cloned() else {
            return Err(Refusal::new(
                "unavailable",
                "Nothing here runs commands: this page has no machine engine behind it.",
                "Run the step from your AI instead.",
            ));
        };
        let cell = self.cell(run)?;
        let upload = {
            let run = cell.run.lock().await;
            let attempt = run
                .steps
                .iter()
                .find(|s| s.id == step)
                .map_or(0, |s| s.attempt);
            run.plan
                .step(step)
                .and_then(|s| s.upload.clone())
                .map(|folder| Upload {
                    parent: run.upload_root.join(attempt.to_string()),
                    folder,
                })
        };
        runner.run(run.to_string(), step.to_string(), commands, upload);
        Ok(())
    }

    /// The operator acted (`from` names where): the act taken, and a step they ran started. A step
    /// that asks for a secret is done only once the secret is in the vault.
    pub async fn act(
        &self,
        run: &str,
        act: Act,
        step: Option<&str>,
        from: &str,
    ) -> Result<RunView, Refusal> {
        if act == Act::Confirm {
            self.saved_before_confirm(run, step).await?;
        }
        let effect = self
            .change(run, |r| r.act(act, step, from, now()))
            .await??;
        if let (Some(commands), Some(step)) = (effect.commands, step) {
            self.launch(run, step, commands).await?;
        }
        self.view(run).await
    }

    /// The run `id` as it stands, each secret it asks for marked when it is saved.
    pub async fn view(&self, id: &str) -> Result<RunView, Refusal> {
        let cell = self.cell(id)?;
        let view = cell.run.lock().await.view();
        self.marked(view).await
    }

    /// The run once it has moved past `after` (any change when `every`, else only what the AI
    /// must know), or as it stands after `wait`.
    pub async fn wait(
        &self,
        id: &str,
        after: Option<u64>,
        wait: Duration,
        every: bool,
    ) -> Result<RunView, Refusal> {
        let cell = self.cell(id)?;
        let mut watching = if every {
            cell.seq.subscribe()
        } else {
            cell.milestone.subscribe()
        };
        if !every {
            // The AI's wait answers at once when the run already needs it, or is over.
            let view = cell.run.lock().await.view();
            if matches!(view.turn, Turn::Ai | Turn::Nobody) {
                return self.marked(view).await;
            }
        }
        let from = match (every, after) {
            (true, Some(after)) => after,
            // The AI's wait: from the milestone as it stands now (its `after`, a seq, does not
            // name a milestone).
            _ => *watching.borrow_and_update(),
        };
        let moved = tokio::time::timeout(wait, watching.wait_for(|now| *now > from)).await;
        drop(moved);
        self.view(id).await
    }
}

fn lines(records: Vec<Record>) -> impl Iterator<Item = serde_json::Value> {
    records
        .into_iter()
        .map(|record| serde_json::to_value(record).unwrap_or(serde_json::Value::Null))
}

/// Append each value to `path` as one JSON line.
async fn write(
    path: &Path,
    values: impl Iterator<Item = serde_json::Value>,
) -> std::io::Result<()> {
    use tokio::io::AsyncWriteExt;
    let mut text = String::new();
    for value in values {
        text.push_str(&value.to_string());
        text.push('\n');
    }
    let mut file = tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .await?;
    file.write_all(text.as_bytes()).await?;
    file.flush().await
}
