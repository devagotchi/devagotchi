//! The secrets a run asks the operator to type on its page, by name: the one a step of theirs
//! needs (a `secret` input whose value names a secret in the vault, `ssh_password`), and any the AI
//! asks for by name (`secret_ask`). The run keeps the name and folder only; the page saves the
//! value into the vault ([`super::desk::Desk::save_secret`]) and tells the run it is saved.

mod desk;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub use desk::test_secrets;

use super::{Run, model};
use crate::plan::{self, StepKind, When};
use crate::secret::{SecretAsk, resolve};
use model::{Actor, StepState};

/// What a field says when the plan gives no prompt.
const ASKED: &str = "A secret this setup needs: type it here, on this computer.";

impl Run {
    /// The secret step `index` asks the operator to type on the run's page: the first `secret`
    /// input it needs whose value names one in the vault, once the answers that name it are known.
    pub fn secret_of(&self, index: usize) -> Option<SecretAsk> {
        let step = &self.plan.steps[index];
        if step.kind != StepKind::Operator {
            return None;
        }
        step.needs.iter().find_map(|id| {
            let input = self.plan.input(id).filter(|input| input.secret)?;
            let template = input.value.as_deref()?;
            if plan::when(input.when.as_deref(), &self.inputs) != When::Holds {
                return None;
            }
            let reference = resolve(template, &self.inputs).ok()?;
            Some(SecretAsk {
                reference: reference.to_string(),
                name: reference.name().to_string(),
                folder: reference.path(),
                prompt: input.prompt.clone().unwrap_or_else(|| ASKED.to_string()),
                input: Some(input.id.clone()),
                saved_at: None,
            })
        })
    }

    /// The field the run's page shows for `reference` now, when it shows one: the current step's,
    /// a step's whose secret a failed step may need typed again (a password that changed), or one
    /// the AI asked for.
    pub fn asks_for(&self, reference: &str) -> Option<SecretAsk> {
        let current = self
            .current()
            .filter(|at| self.steps[*at].state == StepState::AwaitingOperator)
            .and_then(|at| self.secret_of(at))
            .filter(|ask| ask.reference == reference);
        let again = (self.state == model::RunState::Failed)
            .then(|| {
                (0..self.steps.len())
                    .filter_map(|at| self.secret_of(at))
                    .find(|ask| ask.reference == reference)
            })
            .flatten();
        current.or(again).or_else(|| {
            self.asked
                .iter()
                .find(|ask| ask.reference == reference)
                .cloned()
        })
    }

    /// The AI asks the operator to type `ask` on the run's page (`secret_ask`), for `why`.
    pub fn ask_secret(&mut self, ask: SecretAsk, now: u64) {
        let words = format!(
            "Asks you to type {} on this computer's page ({}): {}",
            ask.name, ask.reference, ask.prompt
        );
        self.asked.retain(|asked| asked.reference != ask.reference);
        self.asked.push(ask);
        self.event(now, Actor::Ai, None, words);
    }

    /// The operator saved `reference` from the run's page (`from`): its field is answered, and the
    /// operator's step that asked for it is done (or its check is next).
    pub fn secret_saved(&mut self, reference: &str, from: &str, now: u64) {
        self.asked.retain(|asked| asked.reference != reference);
        self.event(
            now,
            Actor::Operator,
            None,
            format!(
                "Saved {reference} {from}: the value stays on this computer, and no one is shown it"
            ),
        );
        let Some(at) = self.current() else {
            return;
        };
        let ours = self.steps[at].state == StepState::AwaitingOperator
            && self
                .secret_of(at)
                .is_some_and(|ask| ask.reference == reference);
        if !ours {
            return;
        }
        let id = self.steps[at].id.clone();
        let title = self.plan.steps[at].title.clone();
        if self.plan.steps[at].check.is_some() {
            self.steps[at].state = StepState::Checking;
            self.event(
                now,
                Actor::Operator,
                Some(&id),
                format!("\"{title}\" is done; the AI runs its check"),
            );
        } else {
            self.steps[at].state = StepState::Done;
            self.steps[at].ended_at = Some(now);
            self.event(
                now,
                Actor::Operator,
                Some(&id),
                format!("\"{title}\" is done"),
            );
        }
        self.settle(now);
    }
}
