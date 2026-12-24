//! A run: one deployment, followed step by step from the plan. It decides what may happen next
//! and refuses the rest: the AI does the plan's steps in order, a step the plan shows first waits
//! for the operator's yes, an operator's step waits for the operator, a failed step stops the run
//! until the operator tries it again, and a paused or stopped run takes no step. Every change is an
//! event, in plain words, for the view and the run's record.
//!
//! A run holds no secret: an input the AI gives must be one the plan lets pass through it
//! ([`crate::plan::Input::may_pass_through_the_ai`]), and a command's output is scrubbed before it
//! is shown ([`crate::scrub`]). Nothing here does IO: [`desk`] keeps the runs, writes their record
//! and wakes whoever waits on them.

mod acts;
pub mod desk;
pub mod inputs;
pub mod model;
mod steps;
#[cfg(test)]
mod tests;

pub use acts::Effect;
pub use steps::{Begun, Ended, claim_line};

use std::{collections::BTreeMap, path::PathBuf};

use crate::plan::{
    self, Plan, StepKind, When,
    command::Command,
    links::{self, Catalog},
};
use model::{
    Act, Actor, CommandView, Driver, EventView, InputView, MAX_EVENTS, MAX_OUTPUT_BYTES,
    RUN_SCHEMA, RunState, RunView, StepState, StepView, Turn,
};

/// The repository a `file:` link opens a file in: this build's own.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// One command of a step as it runs: its output kept raw in memory (scrubbed whenever it is
/// shown), never written anywhere raw.
#[derive(Debug, Clone)]
pub struct CommandRun {
    pub command: Command,
    pub state: StepState,
    pub exit_code: Option<i32>,
    output: String,
    cut: bool,
}

impl CommandRun {
    fn new(command: Command) -> Self {
        Self {
            command,
            state: StepState::Waiting,
            exit_code: None,
            output: String::new(),
            cut: false,
        }
    }

    /// More output, keeping the last [`MAX_OUTPUT_BYTES`].
    fn push(&mut self, text: &str) {
        self.output.push_str(text);
        if self.output.len() > MAX_OUTPUT_BYTES {
            let mut start = self.output.len() - MAX_OUTPUT_BYTES;
            while !self.output.is_char_boundary(start) {
                start += 1;
            }
            self.output.drain(..start);
            self.cut = true;
        }
    }

    pub fn scrubbed_output(&self, known: &[String]) -> String {
        crate::scrub::scrub(&self.output, known)
    }
}

/// One line of the run's record (`<state>/deploy/runs/<run>.jsonl`), scrubbed.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Record {
    /// What happened.
    Event(EventView),
    /// A command's output, whole as kept, once it ended.
    Output {
        step: String,
        label: String,
        shown: String,
        exit_code: Option<i32>,
        output: String,
        cut: bool,
    },
}

/// One step as the run holds it.
#[derive(Debug, Clone)]
pub struct StepRun {
    pub id: String,
    pub state: StepState,
    pub commands: Vec<CommandRun>,
    pub attempt: u32,
    pub reason: Option<String>,
    pub next: Option<String>,
    pub note: Option<String>,
    /// The operator said yes to it (a step shown first).
    pub approved: bool,
    /// The AI repeated the operator's answers back on it, for their yes.
    pub answered: bool,
    pub started_at: Option<u64>,
    pub ended_at: Option<u64>,
}

/// One run.
pub struct Run {
    pub id: String,
    pub plan: Plan,
    /// The operator approved the whole plan; no command runs before.
    pub plan_approved: bool,
    /// Where this run's uploads are laid out on this computer, an attempt's folder each.
    pub upload_root: PathBuf,
    /// The inputs the run knows: the operator's answers the AI gave, and what the engine worked out.
    pub inputs: BTreeMap<String, String>,
    pub driver: Driver,
    pub state: RunState,
    pub steps: Vec<StepRun>,
    pub claim_url: Option<String>,
    pub stopped_because: Option<String>,
    pub record: String,
    pub plan_source: String,
    pub started_at: u64,
    pub updated_at: u64,
    /// Moves with every change.
    pub seq: u64,
    /// Moves only when the AI has something to do or to know: not with a line of output.
    pub milestone: u64,
    events: Vec<EventView>,
    /// What is not yet written to the run's record.
    unwritten: Vec<Record>,
    catalog: std::sync::Arc<dyn Catalog>,
}

impl Run {
    pub fn new(
        id: String,
        plan: Plan,
        driver: Driver,
        record: String,
        now: u64,
        catalog: std::sync::Arc<dyn Catalog>,
        upload_root: PathBuf,
    ) -> Self {
        let steps = plan
            .steps
            .iter()
            .map(|step| StepRun {
                id: step.id.clone(),
                state: StepState::Waiting,
                commands: Vec::new(),
                attempt: 0,
                reason: None,
                next: None,
                note: None,
                approved: false,
                answered: false,
                started_at: None,
                ended_at: None,
            })
            .collect();
        let mut run = Self {
            id,
            plan,
            plan_approved: false,
            upload_root,
            inputs: BTreeMap::new(),
            driver,
            state: RunState::Running,
            steps,
            claim_url: None,
            stopped_because: None,
            record,
            plan_source: String::new(),
            started_at: now,
            updated_at: now,
            seq: 0,
            milestone: 0,
            events: Vec::new(),
            unwritten: Vec::new(),
            catalog,
        };
        let client = run.driver_words();
        run.event(now, Actor::Ai, None, format!("{client} started the run"));
        run.settle(now);
        run
    }

    /// The client and model, as the view names them.
    pub fn driver_words(&self) -> String {
        let client = self
            .driver
            .client_title
            .clone()
            .unwrap_or_else(|| self.driver.client.clone());
        match &self.driver.model {
            Some(model) => format!("{client} ({model})"),
            None => client,
        }
    }

    /// The edition, once the operator has said it.
    pub fn edition(&self) -> Option<&str> {
        self.inputs.get("edition").map(String::as_str)
    }

    /// Record what happened; every change goes through here.
    fn event(&mut self, now: u64, actor: Actor, step: Option<&str>, words: String) {
        self.seq += 1;
        self.milestone += 1;
        self.updated_at = now;
        let event = EventView {
            seq: self.seq,
            at: now,
            actor,
            step: step.map(str::to_string),
            words: crate::scrub::scrub(&words, &[]),
        };
        self.events.push(event.clone());
        if self.events.len() > MAX_EVENTS {
            let extra = self.events.len() - MAX_EVENTS;
            self.events.drain(..extra);
        }
        self.unwritten.push(Record::Event(event));
    }

    /// What is not yet in the run's record, taken.
    pub fn take_unwritten(&mut self) -> Vec<Record> {
        std::mem::take(&mut self.unwritten)
    }

    /// The AI called one of its tools.
    pub fn seen(&mut self, now: u64) {
        self.driver.seen_at = now;
    }

    /// The step the run is at: the first that is neither done nor skipped.
    pub fn current(&self) -> Option<usize> {
        self.steps
            .iter()
            .position(|step| !matches!(step.state, StepState::Done | StepState::Skipped))
    }

    /// Skip what the edition rules out, and mark the step the run is at.
    fn settle(&mut self, now: u64) {
        // Every step the answers rule out, at once, so the view never shows one as still to come.
        for at in 0..self.steps.len() {
            let decided = plan::when(self.plan.steps[at].when.as_deref(), &self.inputs);
            if decided == When::DoesNot && self.steps[at].state == StepState::Waiting {
                self.steps[at].state = StepState::Skipped;
                let title = self.plan.steps[at].title.clone();
                let id = self.steps[at].id.clone();
                self.event(
                    now,
                    Actor::Engine,
                    Some(&id),
                    format!("Skipped \"{title}\": not for this edition"),
                );
            }
        }
        if let Some(at) = self.current() {
            if self.steps[at].state == StepState::Waiting && self.state == RunState::Running {
                self.steps[at].state = match self.plan.steps[at].kind {
                    StepKind::Operator => StepState::AwaitingOperator,
                    StepKind::Ai | StepKind::Check => StepState::Next,
                };
                self.milestone += 1;
            }
        }
        self.work_out_inputs();
    }

    /// Derived inputs with a template, filled once what they come from is known.
    fn work_out_inputs(&mut self) {
        let derived: Vec<(String, String)> = self
            .plan
            .inputs
            .iter()
            .filter(|input| input.class == plan::InputClass::Derived && !input.secret)
            .filter(|input| plan::when(input.when.as_deref(), &self.inputs) == When::Holds)
            .filter_map(|input| {
                let template = input.value.as_deref()?;
                plan::command::fill(template, &self.inputs, str::to_string)
                    .ok()
                    .map(|value| (input.id.clone(), value))
            })
            .collect();
        for (id, value) in derived {
            self.inputs.entry(id).or_insert(value);
        }
    }

    /// Whose turn it is, and what happens next, in words.
    fn turn(&self) -> (Turn, String) {
        match self.state {
            RunState::Finished => return (Turn::Nobody, "The run is finished.".to_string()),
            RunState::Stopped => return (Turn::Nobody, "The run was stopped.".to_string()),
            RunState::Paused => {
                return (
                    Turn::Operator,
                    "Paused by the operator: nothing runs until they resume it.".to_string(),
                );
            }
            RunState::Failed => {
                return (
                    Turn::Operator,
                    "A step failed: the operator tries it again or stops the run.".to_string(),
                );
            }
            RunState::Running => {}
        }
        let Some(at) = self.current() else {
            return (
                Turn::Ai,
                "Every step is done: the AI finishes the run.".to_string(),
            );
        };
        let title = &self.plan.steps[at].title;
        if self.plan_approval_due() {
            return (
                Turn::Operator,
                "The operator reads the whole plan, every command filled in, and approves it before anything runs on their server.".to_string(),
            );
        }
        match self.steps[at].state {
            StepState::AwaitingApproval => (
                Turn::Operator,
                format!("\"{title}\" waits for the operator's yes before it runs."),
            ),
            StepState::AwaitingOperator if self.asks(at) && !self.steps[at].answered => (
                Turn::Ai,
                format!("\"{title}\": the AI asks the operator and repeats the answers back."),
            ),
            StepState::AwaitingOperator => {
                (Turn::Operator, format!("\"{title}\" is the operator's."))
            }
            StepState::Running => (Turn::Engine, format!("\"{title}\" is running.")),
            StepState::Checking => (
                Turn::Ai,
                format!("\"{title}\" is done, the operator says: the AI runs its check."),
            ),
            StepState::Waiting
            | StepState::Next
            | StepState::Done
            | StepState::Failed
            | StepState::Skipped => (Turn::Ai, format!("\"{title}\" is next, the AI's.")),
        }
    }

    /// The hub's address, from the claim link.
    pub fn hub(&self) -> Option<String> {
        self.claim_url.as_deref().and_then(links::hub_of)
    }

    /// The run as every surface sees it.
    pub fn view(&self) -> RunView {
        let hub = self.hub();
        let edition = self.edition();
        let context = links::Context {
            catalog: self.catalog.as_ref(),
            setup: &self.plan.links,
            inputs: &self.inputs,
            hub: hub.as_deref(),
            repository: REPOSITORY,
        };
        let steps = self
            .plan
            .steps
            .iter()
            .zip(&self.steps)
            .enumerate()
            .map(|(index, (step, run))| self.step_view(index, step, run, &context, edition))
            .collect();
        let inputs = self
            .plan
            .inputs
            .iter()
            .filter(|input| plan::when(input.when.as_deref(), &self.inputs) != When::DoesNot)
            .map(|input| InputView {
                id: input.id.clone(),
                class: input.class,
                prompt: input.prompt.clone(),
                value: (input.may_pass_through_the_ai()
                    || input.class == plan::InputClass::Exposed)
                    .then(|| self.inputs.get(&input.id).cloned())
                    .flatten(),
                secret: !input.may_pass_through_the_ai()
                    && input.class != plan::InputClass::Exposed,
                links: input
                    .links
                    .iter()
                    .map(|spec| links::resolve(spec, &context))
                    .collect(),
            })
            .collect();
        let (turn, next) = self.turn();
        RunView {
            schema: RUN_SCHEMA.to_string(),
            run: self.id.clone(),
            state: self.state,
            turn,
            next,
            edition: self.edition().map(str::to_string),
            driver: self.driver.clone(),
            steps,
            inputs,
            claim_url: self.claim_url.clone(),
            hub,
            stopped_because: self.stopped_because.clone(),
            plan_approved: self.plan_approved,
            acts: match self.state {
                RunState::Running if self.plan_approval_due() => {
                    vec![Act::ApprovePlan, Act::Pause, Act::Stop]
                }
                RunState::Running => vec![Act::Pause, Act::Stop],
                RunState::Paused => vec![Act::Resume, Act::Stop],
                RunState::Failed => vec![Act::Stop],
                RunState::Stopped | RunState::Finished => Vec::new(),
            },
            events: self.events.clone(),
            record: self.record.clone(),
            plan_source: self.plan_source.clone(),
            ssh_config: plan::command::ssh_config().map(str::to_string),
            started_at: self.started_at,
            updated_at: self.updated_at,
            seq: self.seq,
        }
    }

    /// Where an attempt's upload of `folder` is laid out on this computer.
    pub fn upload_path(&self, attempt: u32, folder: &str) -> PathBuf {
        let name = folder.rsplit('/').next().unwrap_or(folder);
        self.upload_root.join(attempt.to_string()).join(name)
    }

    /// The whole plan waits for the operator's approval: the questions are answered and the first
    /// step with a command is next.
    pub fn plan_approval_due(&self) -> bool {
        !self.plan_approved
            && self.state == RunState::Running
            && self.current().is_some_and(|at| {
                self.steps[at].state == StepState::Next && self.plan.steps[at].run.is_some()
            })
    }

    /// What the operator can do on step `index` now: exactly what [`Run::act`] takes.
    fn step_acts(&self, index: usize) -> Vec<Act> {
        let state = self.steps[index].state;
        let current = self.current() == Some(index);
        let mut acts = Vec::new();
        if self.state == RunState::Failed && state == StepState::Failed {
            acts.push(Act::Retry);
        }
        if self.state != RunState::Running || !current {
            return acts;
        }
        let asks = self.asks(index);
        let runs = self.plan.steps[index].run.is_some();
        match state {
            StepState::AwaitingApproval => acts.push(Act::Run),
            StepState::Next if runs && self.plan_approved => acts.push(Act::Run),
            StepState::Checking => acts.push(Act::Run),
            StepState::AwaitingOperator if asks && self.steps[index].answered => {
                acts.extend([Act::Confirm, Act::Change]);
            }
            StepState::AwaitingOperator if !asks => acts.push(Act::Confirm),
            _ => {}
        }
        let step = &self.plan.steps[index];
        let theirs =
            step.optional || matches!(plan::when(step.when.as_deref(), &self.inputs), When::Ask(_));
        if theirs && state != StepState::Running {
            acts.push(Act::Skip);
        }
        acts
    }

    fn step_view(
        &self,
        index: usize,
        step: &plan::Step,
        run: &StepRun,
        context: &links::Context<'_>,
        edition: Option<&str>,
    ) -> StepView {
        let only_when = match plan::when(step.when.as_deref(), &self.inputs) {
            When::Holds | When::DoesNot => None,
            When::Unknown | When::Ask(_) => step.when.clone(),
        };
        StepView {
            id: step.id.clone(),
            title: step.title.clone(),
            kind: step.kind,
            state: run.state,
            only_when,
            what: step.what.clone().or_else(|| step.operator_does.clone()),
            expect: step.expect.clone(),
            show_first: step.show_first,
            optional: step.optional,
            no_link: step.no_link.clone(),
            checked: step.check.is_some(),
            acts: self.step_acts(index),
            asks: self.asks(index),
            answered: run.answered,
            preview: match (&step.run, run.commands.is_empty()) {
                (Some(_), true) => plan::command::commands(
                    step,
                    edition,
                    &self.inputs,
                    &self.id,
                    run.attempt + 1,
                    step.upload
                        .as_deref()
                        .map(|folder| self.upload_path(run.attempt + 1, folder))
                        .as_deref(),
                )
                .map(|commands| {
                    commands
                        .iter()
                        .map(|c| crate::scrub::scrub(&c.shown, &[]))
                        .collect()
                })
                .unwrap_or_default(),
                _ => Vec::new(),
            },
            upload: step.upload.as_ref().map(|folder| model::UploadView {
                folder: folder.clone(),
                files: crate::upload::hashes(folder)
                    .into_iter()
                    .map(|(name, sha256)| model::FileSum {
                        name: name.to_string(),
                        sha256,
                    })
                    .collect(),
            }),
            commands: run
                .commands
                .iter()
                .map(|command| CommandView {
                    label: command.command.label.clone(),
                    shown: crate::scrub::scrub(&command.command.shown, &[]),
                    state: command.state,
                    exit_code: command.exit_code,
                    output: command.scrubbed_output(&[]),
                    cut: command.cut,
                })
                .collect(),
            operator_runs: step
                .operator_runs
                .as_ref()
                .and_then(|text| text.for_edition(edition))
                .map(|template| {
                    // Shown with what is known filled in; a value not known yet keeps its name.
                    plan::command::fill(template, &self.inputs, str::to_string)
                        .unwrap_or_else(|_| template.to_string())
                }),
            links: step
                .links
                .iter()
                .map(|spec| links::resolve(spec, context))
                .collect(),
            paste_on: step.paste_on.as_ref().map(|route| {
                let spec = plan::LinkSpec {
                    purpose: plan::Purpose::Paste,
                    label: "Paste it on your hub".to_string(),
                    reference: None,
                    route: Some(route.clone()),
                };
                links::resolve(&spec, context)
            }),
            reason: run.reason.clone(),
            next: run.next.clone(),
            note: run.note.clone(),
            attempt: run.attempt,
            started_at: run.started_at,
            ended_at: run.ended_at,
        }
    }
}
