//! What the AI reports, what the operator does in the view, and the finish. A report is the AI's
//! word on a step it did in the chat or on a command's output; an act is the operator's, and only
//! the operator confirms their own steps, says yes to a step shown first, or tries a failed one
//! again.

use std::collections::BTreeMap;

use super::inputs::{Outcome, StepReportInput};
use super::{Run, model, steps::over};
use crate::plan::{self, StepKind, When};
use model::{Act, Actor, Refusal, RunState, StepState};

/// What an operator's act asks of whoever runs the commands.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Effect {
    /// Stop the command that is running.
    pub cancel: bool,
    /// Run these commands of the step now (the operator pressed Run it).
    pub commands: Option<Vec<crate::plan::command::Command>>,
}

fn not_now(message: &str) -> Refusal {
    Refusal::new(
        "deploy_act_not_now",
        message,
        "Look at where the run stands.",
    )
}

impl Run {
    /// Whether step `index` asks the operator questions the AI repeats back (an `ask` input in its
    /// `needs`).
    pub(super) fn asks(&self, index: usize) -> bool {
        self.plan.steps[index].needs.iter().any(|id| {
            self.plan
                .input(id)
                .is_some_and(|input| input.class == plan::InputClass::Ask)
        })
    }

    /// `deploy_step_report`: the AI says how a step it did in the chat went, or how a command's
    /// output read against what the plan expects. Answers it gives are the operator's to confirm.
    pub fn report(&mut self, report: &StepReportInput, now: u64) -> Result<(), Refusal> {
        if let Some(refused) = over(self) {
            return Err(refused);
        }
        let index = self.at(&report.step)?;
        let step = self.plan.steps[index].clone();
        let note: String = report.note.chars().take(model::MAX_NOTE_CHARS).collect();
        // The operator's step that asks them questions takes their answers from the AI, for their
        // yes in the view; no other step of theirs is the AI's to report.
        let asks = self.asks(index);
        let state = self.steps[index].state;
        if step.kind == StepKind::Operator
            && !(asks && state == StepState::AwaitingOperator && !report.inputs.is_empty())
        {
            return Err(Refusal::new(
                "deploy_step_operators",
                format!(
                    "\"{}\" is the operator's: they confirm it in the view.",
                    step.title
                ),
                "Call deploy_run_wait.",
            ));
        }
        let has_command = step.run.is_some();
        match (state, has_command) {
            (StepState::Next, false) => {}
            (StepState::AwaitingOperator, false) if step.kind == StepKind::Operator => {}
            (StepState::Next, true) if report.outcome == Outcome::Skipped => {}
            (StepState::Next, true) => {
                return Err(Refusal::new(
                    "deploy_step_has_a_command",
                    format!("\"{}\" is done by its command.", step.title),
                    "Run it with deploy_step_run.",
                ));
            }
            _ => {
                return Err(Refusal::new(
                    "deploy_step_not_reportable",
                    format!("\"{}\" cannot be reported now.", step.title),
                    "deploy_run_get says where it stands.",
                ));
            }
        }
        if !report.inputs.is_empty() && (has_command || report.outcome != Outcome::Done) {
            return Err(Refusal::new(
                "deploy_inputs_misplaced",
                "Answers are reported on the step that asks them, as done.",
                "Report them on that step.",
            ));
        }
        match report.outcome {
            Outcome::Skipped => {
                if !matches!(plan::when(step.when.as_deref(), &self.inputs), When::Ask(_)) {
                    return Err(Refusal::new(
                        "deploy_step_not_skippable",
                        format!("\"{}\" has no condition the operator decides.", step.title),
                        "Do it, or tell the operator why it cannot be done.",
                    ));
                }
                self.steps[index].note = Some(note.clone());
                self.steps[index].state = StepState::Skipped;
                self.event(
                    now,
                    Actor::Ai,
                    Some(&step.id),
                    format!("Skipped \"{}\": {note}", step.title),
                );
            }
            Outcome::Failed => {
                self.steps[index].note = Some(note.clone());
                self.fail(
                    index,
                    now,
                    note,
                    "The AI tells you what to do about it; the run waits for you to try it again or stop it.".to_string(),
                );
                return Ok(());
            }
            Outcome::Done if !report.inputs.is_empty() => {
                self.take_inputs(&step, &report.inputs)?;
                self.steps[index].answered = true;
                self.steps[index].note = Some(note);
                self.steps[index].state = StepState::AwaitingOperator;
                let said: Vec<String> = report
                    .inputs
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.trim()))
                    .collect();
                self.event(
                    now,
                    Actor::Ai,
                    Some(&step.id),
                    format!(
                        "Repeats back your answers for your yes: {}",
                        said.join(", ")
                    ),
                );
            }
            Outcome::Done => {
                self.steps[index].note = Some(note.clone());
                self.steps[index].state = StepState::Done;
                self.steps[index].ended_at = Some(now);
                self.event(
                    now,
                    Actor::Ai,
                    Some(&step.id),
                    format!("\"{}\" is done: {note}", step.title),
                );
            }
        }
        self.settle(now);
        Ok(())
    }

    /// The operator's answers, each one an input the AI may carry, checked against the plan.
    fn take_inputs(
        &mut self,
        step: &plan::Step,
        given: &BTreeMap<String, String>,
    ) -> Result<(), Refusal> {
        for (id, value) in given {
            let Some(input) = self.plan.input(id) else {
                return Err(Refusal::new(
                    "deploy_input_unknown",
                    format!("The plan has no input {id:?}."),
                    "deploy_plan_get lists them.",
                ));
            };
            if !input.may_pass_through_the_ai() {
                return Err(Refusal::new(
                    "deploy_input_secret",
                    format!(
                        "{id} is never given through the AI: the operator types it on their own page or terminal."
                    ),
                    "Leave it out. If the operator pasted it into the chat, tell them to make a new one: it is no longer secret.",
                ));
            }
            if let Some(from) = self.plan.produced_by(id) {
                return Err(Refusal::new(
                    "deploy_input_produced",
                    format!(
                        "{id} is the server's to say: step {:?} reads it from the server.",
                        from.id
                    ),
                    "Leave it out; the step says it when it runs.",
                ));
            }
            let value = value.trim();
            if value.is_empty()
                || value.chars().count() > model::MAX_INPUT_CHARS
                || value.chars().any(char::is_control)
            {
                return Err(Refusal::new(
                    "deploy_input_invalid",
                    format!(
                        "{id} must be one line of 1 to {} characters.",
                        model::MAX_INPUT_CHARS
                    ),
                    "Ask the operator again.",
                ));
            }
            if let Err(words) = input.takes(value) {
                return Err(Refusal::new(
                    "deploy_input_invalid",
                    words,
                    "Tell the operator what it must be, and ask again.",
                ));
            }
        }
        let mut merged = self.inputs.clone();
        merged.extend(given.iter().map(|(k, v)| (k.clone(), v.trim().to_string())));
        let missing: Vec<&str> = step
            .needs
            .iter()
            .filter_map(|id| self.plan.input(id))
            .filter(|input| input.may_pass_through_the_ai())
            .filter(|input| plan::when(input.when.as_deref(), &merged) != When::DoesNot)
            .filter(|input| input.value.is_none() && !merged.contains_key(&input.id))
            .map(|input| input.id.as_str())
            .collect();
        if !missing.is_empty() {
            return Err(Refusal::new(
                "deploy_inputs_missing",
                format!("Still to ask: {}.", missing.join(", ")),
                "Ask the operator for each, then report them all.",
            ));
        }
        self.inputs = merged;
        Ok(())
    }

    /// The operator acted in the view; `from` names where (this computer's page, or the chat's
    /// own view of a named client).
    pub fn act(
        &mut self,
        act: Act,
        step: Option<&str>,
        from: &str,
        now: u64,
    ) -> Result<Effect, Refusal> {
        let mut effect = Effect::default();
        if matches!(self.state, RunState::Stopped | RunState::Finished) {
            return Err(Refusal::new(
                "deploy_run_over",
                "The run is over.",
                "Nothing more to do on it.",
            ));
        }
        let index = |run: &Run| -> Result<usize, Refusal> {
            let id = step.ok_or_else(|| {
                Refusal::new(
                    "deploy_act_needs_step",
                    "Name the step.",
                    "Press the step's own button.",
                )
            })?;
            run.at(id)
        };
        let on_a_step = matches!(
            act,
            Act::ApprovePlan | Act::Run | Act::Confirm | Act::Change | Act::Skip
        );
        if on_a_step && self.state != RunState::Running {
            return Err(Refusal::new(
                "deploy_run_paused",
                "The run is paused or held at a failed step.",
                "Resume it, or try the failed step again, first.",
            ));
        }
        match act {
            Act::Pause if self.state == RunState::Running => {
                self.state = RunState::Paused;
                self.event(
                    now,
                    Actor::Operator,
                    None,
                    format!("Paused the run ({from})"),
                );
            }
            Act::Resume if self.state == RunState::Paused => {
                self.state = RunState::Running;
                self.event(
                    now,
                    Actor::Operator,
                    None,
                    format!("Resumed the run ({from})"),
                );
                self.settle(now);
            }
            Act::Pause | Act::Resume => {
                return Err(not_now("The run is not in a state that does that."));
            }
            Act::Stop => {
                effect.cancel = self.steps.iter().any(|s| s.state == StepState::Running);
                self.state = RunState::Stopped;
                self.stopped_because = Some(format!("The operator stopped it ({from})."));
                self.event(
                    now,
                    Actor::Operator,
                    None,
                    format!("Stopped the run ({from})"),
                );
            }
            Act::ApprovePlan => {
                if !self.plan_approval_due() {
                    return Err(not_now("The plan waits for no approval now."));
                }
                self.plan_approved = true;
                self.event(
                    now,
                    Actor::Operator,
                    None,
                    format!("Approved the whole plan ({from})"),
                );
                self.settle(now);
            }
            Act::Run => {
                let i = index(self)?;
                let runnable = matches!(
                    self.steps[i].state,
                    StepState::Next | StepState::AwaitingApproval | StepState::Checking
                ) && (self.plan.steps[i].run.is_some()
                    || self.steps[i].state == StepState::Checking);
                if !runnable {
                    return Err(not_now("That step has nothing to run now."));
                }
                let id = self.steps[i].id.clone();
                // The press is the operator's yes to this step; it stands only if the step runs.
                let was = self.steps[i].approved;
                self.steps[i].approved = true;
                match self.begin_as(&id, now, Actor::Operator) {
                    Ok(super::Begun::Commands(commands)) => effect.commands = Some(commands),
                    Ok(super::Begun::AwaitingApproval) => {
                        self.steps[i].approved = was;
                        return Err(not_now("That step still waits for a yes."));
                    }
                    Err(refusal) => {
                        self.steps[i].approved = was;
                        return Err(refusal);
                    }
                }
            }
            Act::Confirm | Act::Change => {
                let i = index(self)?;
                if self.steps[i].state != StepState::AwaitingOperator {
                    return Err(not_now("That step waits for nothing from you."));
                }
                let title = self.plan.steps[i].title.clone();
                let asks = self.asks(i);
                if asks && !self.steps[i].answered {
                    return Err(not_now("The AI has not repeated your answers back yet."));
                }
                if act == Act::Change && asks {
                    self.steps[i].answered = false;
                    self.event(
                        now,
                        Actor::Operator,
                        step,
                        format!(
                            "Wants to change an answer of \"{title}\": the AI asks again ({from})"
                        ),
                    );
                } else if act == Act::Confirm && self.plan.steps[i].check.is_some() {
                    self.steps[i].state = StepState::Checking;
                    self.event(
                        now,
                        Actor::Operator,
                        step,
                        format!("Says \"{title}\" is done; the AI runs its check ({from})"),
                    );
                } else if act == Act::Confirm {
                    self.steps[i].state = StepState::Done;
                    self.steps[i].ended_at = Some(now);
                    self.event(
                        now,
                        Actor::Operator,
                        step,
                        format!("Confirmed \"{title}\" ({from})"),
                    );
                } else if self.plan.steps[i].kind == StepKind::Operator {
                    return Err(not_now("Only answers the AI repeated back can be changed."));
                } else {
                    self.steps[i].state = StepState::Next;
                    self.event(
                        now,
                        Actor::Operator,
                        step,
                        format!(
                            "Wants to change an answer of \"{title}\": the AI asks again ({from})"
                        ),
                    );
                }
                self.settle(now);
            }
            Act::Skip => {
                let i = index(self)?;
                let condition = plan::when(self.plan.steps[i].when.as_deref(), &self.inputs);
                let optional = self.plan.steps[i].optional || matches!(condition, When::Ask(_));
                if !optional || self.steps[i].state == StepState::Running {
                    return Err(not_now("That step has no condition for you to decide."));
                }
                self.steps[i].state = StepState::Skipped;
                let title = self.plan.steps[i].title.clone();
                self.event(
                    now,
                    Actor::Operator,
                    step,
                    format!("Skipped \"{title}\": not for this server ({from})"),
                );
                self.settle(now);
            }
            Act::Retry => {
                let i = index(self)?;
                if self.state != RunState::Failed || self.steps[i].state != StepState::Failed {
                    return Err(not_now("Only a failed step is tried again."));
                }
                self.state = RunState::Running;
                self.steps[i].state = if self.plan.steps[i].kind == StepKind::Operator {
                    StepState::AwaitingOperator
                } else {
                    StepState::Next
                };
                // Pressing Try again is the operator's yes to the step's commands, shown in the view.
                self.steps[i].approved = true;
                let title = self.plan.steps[i].title.clone();
                self.event(
                    now,
                    Actor::Operator,
                    step,
                    format!("Asked to try \"{title}\" again ({from})"),
                );
            }
        }
        Ok(effect)
    }

    /// `deploy_run_finish`: every step is done or skipped.
    pub fn finish(&mut self, note: &str, now: u64) -> Result<(), Refusal> {
        if let Some(refused) = over(self) {
            return Err(refused);
        }
        let left: Vec<String> = self
            .steps
            .iter()
            .zip(&self.plan.steps)
            .filter(|(s, _)| !matches!(s.state, StepState::Done | StepState::Skipped))
            .map(|(_, p)| p.title.clone())
            .collect();
        if !left.is_empty() {
            return Err(Refusal::new(
                "deploy_run_not_done",
                format!("Not done yet: {}.", left.join("; ")),
                "Do them, or the operator stops the run.",
            ));
        }
        self.state = RunState::Finished;
        let note: String = note.chars().take(model::MAX_NOTE_CHARS).collect();
        self.event(now, Actor::Ai, None, format!("Finished the run: {note}"));
        Ok(())
    }
}
