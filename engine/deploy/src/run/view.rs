//! The run as every surface sees it: the AI's answers, the view and the page all draw this, and
//! each step's acts are exactly the ones [`Run::act`] takes.

use super::{Run, StepRun, model};
use crate::plan::{self, When, links};
use model::{Act, CommandView, InputView, RUN_SCHEMA, RunState, RunView, StepState, StepView};

impl Run {
    /// The run as every surface sees it.
    pub fn view(&self) -> RunView {
        let hub = self.hub();
        let edition = self.edition();
        let context = links::Context {
            catalog: self.catalog.as_ref(),
            setup: &self.plan.links,
            inputs: &self.inputs,
            hub: hub.as_deref(),
            repository: super::REPOSITORY,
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
            secrets: self.asked.clone(),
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
            // In the operator's words, with what the run knows filled in ({admin_user}: their name).
            what: step
                .what
                .as_deref()
                .or(step.operator_does.as_deref())
                .map(|words| plan::command::fill_known(words, &self.inputs)),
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
            secret: self.secret_of(index),
            reason: run.reason.clone(),
            next: run.next.clone(),
            note: run.note.clone(),
            attempt: run.attempt,
            started_at: run.started_at,
            ended_at: run.ended_at,
        }
    }
}
