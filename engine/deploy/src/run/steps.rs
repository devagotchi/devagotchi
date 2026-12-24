//! What may happen to a run's steps, and what each thing that happens changes: the AI begins a
//! step, the machine engine reports a command's output and its end. Each refusal says what to do
//! instead. The AI's reports, the operator's acts and the finish are in [`super::acts`].

use super::{CommandRun, Run, model};
use crate::plan::{self, StepKind, When, command};
use model::{Actor, Refusal, RunState, StepState};

/// What beginning a step did.
#[derive(Debug)]
pub enum Begun {
    /// The plan shows it first: it waits for the operator's yes.
    AwaitingApproval,
    /// Run these, in order, through the machine engine.
    Commands(Vec<command::Command>),
}

/// How a command ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// It exited with this code.
    Exited(i32),
    /// It ran past its time and was stopped.
    TimedOut,
    /// The operator stopped it.
    Cancelled,
    /// The machine engine could not run it, or lost it: why, in its words.
    NotRun(String),
}

/// The refusal a run that takes no step answers with, when it takes none.
pub(super) fn over(run: &Run) -> Option<Refusal> {
    match run.state {
        RunState::Running => None,
        RunState::Paused => Some(Refusal::new(
            "deploy_run_paused",
            "The operator paused the run.",
            "Call deploy_run_wait: it answers when they resume it.",
        )),
        RunState::Failed => Some(Refusal::new(
            "deploy_run_failed",
            "A step failed, and the run waits for the operator.",
            "Tell the operator what failed, in plain words, and call deploy_run_wait: they try it again or stop the run in the view. Do not try another way on your own.",
        )),
        RunState::Stopped | RunState::Finished => Some(Refusal::new(
            "deploy_run_over",
            "The run is over.",
            "Start a new one with deploy_run_start if the operator asks for it.",
        )),
    }
}

impl Run {
    /// The step `id`'s place, when it is the one the run is at.
    pub(super) fn at(&self, id: &str) -> Result<usize, Refusal> {
        let Some(index) = self.steps.iter().position(|step| step.id == id) else {
            return Err(Refusal::new(
                "deploy_step_unknown",
                format!("The plan has no step {id:?}."),
                "deploy_run_get lists the steps.",
            ));
        };
        match self.current() {
            Some(current) if current == index => Ok(index),
            Some(current) => Err(Refusal::new(
                "deploy_step_not_next",
                format!(
                    "The run is at step {:?}, not {id:?}.",
                    self.steps[current].id
                ),
                "Do the steps in the plan's order.",
            )),
            None => Err(Refusal::new(
                "deploy_step_not_next",
                "Every step is done.",
                "Call deploy_run_finish.",
            )),
        }
    }

    /// `deploy_step_run`: the AI begins the step `id`.
    pub fn begin(&mut self, id: &str, now: u64) -> Result<Begun, Refusal> {
        self.begin_as(id, now, Actor::Ai)
    }

    /// Begin the step `id` for `actor`: the AI, or the operator pressing Run it in the view. The
    /// commands are laid out for the caller to run (an upload in [`Run::upload_path`]).
    pub(super) fn begin_as(&mut self, id: &str, now: u64, actor: Actor) -> Result<Begun, Refusal> {
        if let Some(refused) = over(self) {
            return Err(refused);
        }
        if !self.plan_approved {
            return Err(Refusal::new(
                "deploy_plan_unapproved",
                "The operator has not approved the plan yet: nothing runs on their server before.",
                "Ask them to read the whole plan in the view and press Approve the plan, then call deploy_run_wait.",
            ));
        }
        let index = self.at(id)?;
        let step = self.plan.steps[index].clone();
        if let Some(refused) =
            refused_now(&step, self.steps[index].state, self.steps[index].approved)
        {
            return Err(refused);
        }
        // A check after the operator's own step runs whatever its condition: they did the step.
        let condition = match plan::when(step.when.as_deref(), &self.inputs) {
            _ if self.steps[index].state == StepState::Checking => None,
            When::Ask(words) => Some(words),
            When::Unknown => step.when.clone(),
            When::Holds | When::DoesNot => None,
        };
        if let Some(condition) = condition {
            return Err(Refusal::new(
                "deploy_step_condition",
                format!("\"{}\" is only for when {condition}.", step.title),
                "Ask the operator; when it does not hold, report the step skipped with deploy_step_report.",
            ));
        }
        let attempt = self.steps[index].attempt + 1;
        let checking = self.steps[index].state == StepState::Checking;
        let made = if checking {
            command::check(&step, &self.inputs)
        } else {
            let dir = step
                .upload
                .as_deref()
                .map(|folder| self.upload_path(attempt, folder));
            command::commands(
                &step,
                self.edition(),
                &self.inputs,
                &self.id,
                attempt,
                dir.as_deref(),
            )
        };
        let commands = made.map_err(|error| {
            Refusal::new(
                "deploy_step_needs_input",
                error.0,
                "Ask the operator for what is missing and report it on the step that asks it.",
            )
        })?;
        let shown: Vec<String> = commands.iter().map(|c| c.shown.clone()).collect();
        if step.show_first && !checking && !self.steps[index].approved {
            let entry = &mut self.steps[index];
            entry.state = StepState::AwaitingApproval;
            entry.commands = commands.into_iter().map(CommandRun::new).collect();
            self.event(
                now,
                actor,
                Some(id),
                format!(
                    "Asks to run \"{}\": {}. It runs on the operator's yes.",
                    step.title,
                    shown.join(" then ")
                ),
            );
            return Ok(Begun::AwaitingApproval);
        }
        let entry = &mut self.steps[index];
        entry.state = StepState::Running;
        entry.attempt = attempt;
        entry.reason = None;
        entry.next = None;
        entry.started_at = Some(now);
        entry.ended_at = None;
        entry.commands = commands.iter().cloned().map(CommandRun::new).collect();
        let verb = match (checking, actor) {
            (true, _) => "Checks",
            (false, Actor::Operator) => "Pressed Run it: runs",
            (false, Actor::Ai | Actor::Engine) => "Runs",
        };
        self.event(
            now,
            actor,
            Some(id),
            format!("{verb} \"{}\": {}", step.title, shown.join(" then ")),
        );
        Ok(Begun::Commands(commands))
    }

    /// The machine engine started command `n` of step `id`.
    pub fn command_started(&mut self, id: &str, n: usize, now: u64) {
        if let Some(entry) = self.steps.iter_mut().find(|step| step.id == id)
            && let Some(command) = entry.commands.get_mut(n)
        {
            command.state = StepState::Running;
            self.seq += 1;
            self.updated_at = now;
        }
    }

    /// More output from command `n` of step `id`: the view sees it, the AI is not woken for it.
    pub fn output(&mut self, id: &str, n: usize, text: &str, now: u64) {
        if text.is_empty() {
            return;
        }
        if let Some(entry) = self.steps.iter_mut().find(|step| step.id == id)
            && let Some(command) = entry.commands.get_mut(n)
        {
            command.push(text);
            self.seq += 1;
            self.updated_at = now;
        }
    }

    /// Command `n` of step `id` ended. When it was the last and every one ended well, the step is
    /// done (or checked by the AI when the plan expects something of its output); otherwise the
    /// step and the run have failed, with why and what to do.
    pub fn command_ended(&mut self, id: &str, n: usize, ended: Ended, now: u64) {
        let Some(index) = self.steps.iter().position(|step| step.id == id) else {
            return;
        };
        let step = self.plan.steps[index].clone();
        let Some(command) = self.steps[index].commands.get_mut(n) else {
            return;
        };
        let label = command.command.label.clone();
        let output = command.scrubbed_output(&[]);
        command.exit_code = match ended {
            Ended::Exited(code) => Some(code),
            Ended::TimedOut | Ended::Cancelled | Ended::NotRun(_) => None,
        };
        let kept = super::Record::Output {
            step: id.to_string(),
            label: label.clone(),
            shown: crate::scrub::scrub(&command.command.shown, &[]),
            exit_code: command.exit_code,
            output: output.clone(),
            cut: command.cut,
        };
        self.unwritten.push(kept);
        let ok = ended == Ended::Exited(0);
        command.state = if ok {
            StepState::Done
        } else {
            StepState::Failed
        };
        let last = n + 1 == self.steps[index].commands.len();
        if ok && !last {
            self.seq += 1;
            self.updated_at = now;
            return;
        }
        if !ok {
            let (reason, mut next) = failure(&label, &ended, &output);
            if ended != Ended::Cancelled {
                next = way_on(&step, &self.inputs, next);
            }
            return self.fail(index, now, reason, next);
        }
        match command::expected(&step, &self.inputs) {
            Err(error) => {
                return self.fail(
                    index,
                    now,
                    format!("What its output should say cannot be worked out: {error}."),
                    "Tell the operator; the run waits for them.".to_string(),
                );
            }
            Ok(Some(want)) if !output.contains(&want) => {
                let next = way_on(&step, &self.inputs, "Read its output below and tell the operator, in its own words, what it says is missing. When that is fixed, press Try again.".to_string());
                return self.fail(
                    index,
                    now,
                    format!("Its output does not say \"{want}\", which the plan expects of it."),
                    next,
                );
            }
            Ok(_) => {}
        }
        // Only a step's own command gives the run anything; an operator's step runs a check alone.
        if step.run.is_some()
            && let Err((reason, next)) = self.take_produced(index, now)
        {
            let next = way_on(&step, &self.inputs, next);
            return self.fail(index, now, reason, next);
        }
        let entry = &mut self.steps[index];
        entry.ended_at = Some(now);
        entry.state = StepState::Done;
        self.event(
            now,
            Actor::Engine,
            Some(id),
            format!("\"{}\" is done", step.title),
        );
        // The user this step signed in as is the run's from now on: the admin it proved.
        if let Some(user) = step
            .signs_in_as
            .as_deref()
            .and_then(|input| self.inputs.get(input))
            .cloned()
        {
            self.inputs.insert("ssh_user".to_string(), user.clone());
            self.event(
                now,
                Actor::Engine,
                Some(id),
                format!(
                    "From now on every step signs in as {user}, with sudo -n where it needs root"
                ),
            );
        }
        self.settle(now);
    }

    /// What step `index`'s output gives the run (`produces`): each input on its own line
    /// (`login=root`), checked against what the input takes; the claim link also as the run's.
    /// Else why not, and what to do.
    fn take_produced(&mut self, index: usize, now: u64) -> Result<(), (String, String)> {
        let step = self.plan.steps[index].clone();
        let outputs: Vec<String> = self.steps[index]
            .commands
            .iter()
            .map(|c| c.scrubbed_output(&[]))
            .collect();
        for id in &step.produces {
            if id == "claim_url" {
                let Some(link) = outputs.iter().rev().find_map(|o| claim_line(o)) else {
                    return Err((
                        "It ended without printing its claim link (a line claim_url=…).".to_string(),
                        "Read its output below. Running it again is safe: the installer keeps what it set. Press Try again, or stop the run.".to_string(),
                    ));
                };
                self.claim_url = Some(link.clone());
                self.inputs.insert("claim_url".to_string(), link);
                self.event(
                    now,
                    Actor::Engine,
                    Some(&step.id),
                    "The install printed your claim link".to_string(),
                );
                continue;
            }
            let Some(input) = self.plan.input(id).cloned() else {
                continue;
            };
            let start = input.line();
            let found = outputs.iter().rev().find_map(|o| {
                o.lines()
                    .rev()
                    .find_map(|line| line.trim().strip_prefix(start.as_str()))
                    .map(|value| value.trim().to_string())
            });
            let Some(value) = found.filter(|v| !v.is_empty()) else {
                return Err((
                    format!("It ended without saying {id} (a line {start}…)."),
                    "Read its output below and tell the operator what it says. Press Try again, or stop the run.".to_string(),
                ));
            };
            if let Err(words) = input.takes(&value) {
                return Err((
                    format!(
                        "The server said {start}{value}, which the plan cannot follow: {words}"
                    ),
                    "Tell the operator what it says; the run waits for them.".to_string(),
                ));
            }
            self.event(
                now,
                Actor::Engine,
                Some(&step.id),
                format!("The server says {id}: {value}"),
            );
            self.inputs.insert(id.clone(), value);
        }
        Ok(())
    }

    /// Step `index` failed, and with it the run, with why and what to do.
    pub(super) fn fail(&mut self, index: usize, now: u64, reason: String, next: String) {
        let title = self.plan.steps[index].title.clone();
        let id = self.steps[index].id.clone();
        let entry = &mut self.steps[index];
        entry.state = StepState::Failed;
        entry.ended_at = Some(now);
        entry.reason = Some(reason.clone());
        entry.next = Some(next);
        if !matches!(self.state, RunState::Stopped | RunState::Finished) {
            self.state = RunState::Failed;
        }
        self.event(
            now,
            Actor::Engine,
            Some(&id),
            format!("\"{title}\" failed: {reason}"),
        );
    }
}

/// Why a step in `state` cannot begin, if it cannot.
fn refused_now(step: &plan::Step, state: StepState, approved: bool) -> Option<Refusal> {
    let title = &step.title;
    match state {
        StepState::Running => Some(Refusal::new(
            "deploy_step_running",
            format!("\"{title}\" is running."),
            "Call deploy_run_wait: it answers when the step ends.",
        )),
        StepState::AwaitingApproval if !approved => Some(Refusal::new(
            "deploy_step_awaiting_approval",
            format!("\"{title}\" waits for the operator's yes."),
            "Ask them to read it in the view and press Run it: it runs then, and deploy_run_wait answers when it ends.",
        )),
        StepState::AwaitingOperator => Some(Refusal::new(
            "deploy_step_operators",
            format!("\"{title}\" is the operator's."),
            "Tell them what to do (the view shows it with its links) and call deploy_run_wait.",
        )),
        StepState::Checking => None,
        _ if step.kind == StepKind::Operator => Some(Refusal::new(
            "deploy_step_operators",
            format!("\"{title}\" is the operator's."),
            "Call deploy_run_wait.",
        )),
        _ if step.run.is_none() && state != StepState::Checking => Some(Refusal::new(
            "deploy_step_has_no_command",
            format!("\"{title}\" is done in the chat, not by a command."),
            "Do what it says and report it with deploy_step_report.",
        )),
        _ => None,
    }
}

/// The way on after `step` failed: the plan's own words for it (`if_it_fails`), filled with what
/// the run knows, else `general`.
fn way_on(
    step: &plan::Step,
    inputs: &std::collections::BTreeMap<String, String>,
    general: String,
) -> String {
    step.if_it_fails
        .as_deref()
        .map(|words| command::fill_known(words, inputs))
        .unwrap_or(general)
}

/// The claim link the installer printed on a line of its own (`claim_url=<link>`, SETUP.md step 4).
pub fn claim_line(output: &str) -> Option<String> {
    output.lines().rev().find_map(|line| {
        let link = line.trim().strip_prefix("claim_url=")?.trim();
        (link.starts_with("https://") || link.starts_with("http://")).then(|| link.to_string())
    })
}

/// Why a command failed and what to do, in plain words.
fn failure(label: &str, ended: &Ended, output: &str) -> (String, String) {
    let again = "Read its output below. Running a step again is safe: each one keeps what it set. Press Try again, or stop the run.";
    let tail = output
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(str::trim);
    let said = |sep: &str| tail.map(|t| format!("{sep}{t}")).unwrap_or_default();
    match ended {
        Ended::Exited(_) if label == command::SUDO_CHECK => (
            "sudo on the server asks for a password, and nothing here can type one.".to_string(),
            "Sign in as root instead, or give the SSH user sudo without a password on the server, then press Try again.".to_string(),
        ),
        Ended::Exited(255) => (
            format!(
                "{label}: the server could not be reached over SSH{}.",
                said(": ")
            ),
            "Check the server's address and user, that your SSH key is loaded (ssh-add -l), and that the server takes SSH from this computer. Then press Try again.".to_string(),
        ),
        Ended::Exited(code) => (
            format!("{label} ended with exit code {code}{}.", said(": ")),
            again.to_string(),
        ),
        Ended::TimedOut => (
            format!("{label} ran past its time limit and was stopped."),
            again.to_string(),
        ),
        Ended::Cancelled => (
            format!("{label} was stopped by the operator."),
            "The run is stopped.".to_string(),
        ),
        Ended::NotRun(why) => (
            format!("{label} could not be run on this computer: {why}"),
            "Check that ssh and scp are installed here (OpenSSH), then press Try again.".to_string(),
        ),
    }
}
