//! What the deploy tools take: closed, so a field a tool does not know refuses the call (G2).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

use super::model::{Act, default_wait_s};

/// `deploy_plan_get` takes nothing.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanGetInput {}

/// `deploy_run_start`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunStartInput {
    /// Your model's name, as you know it (shown to the operator beside your client's name).
    #[serde(default)]
    pub model: Option<String>,
}

/// A tool that names a run.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunInput {
    /// The run, from deploy_run_start.
    pub run: String,
}

/// `deploy_step_run`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepRunInput {
    /// The run, from deploy_run_start.
    pub run: String,
    /// The step's id: the run's next step.
    pub step: String,
    /// Seconds to wait for it to end, 1 to 50 (default 30); it keeps running after.
    #[serde(default = "default_wait_s")]
    pub wait_seconds: u64,
}

/// How a step the AI reports went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Done,
    Failed,
    /// Its condition does not hold for this server (the operator said so).
    Skipped,
}

/// `deploy_step_report`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepReportInput {
    /// The run, from deploy_run_start.
    pub run: String,
    /// The step's id: the run's current step.
    pub step: String,
    /// done, failed, or skipped (its condition does not hold, the operator said).
    pub outcome: Outcome,
    /// What you did or saw, in a sentence or two, for the operator.
    pub note: String,
    /// The answers the operator gave, by input id: only `ask` and `derived` inputs, exactly as
    /// they were said. Never a secret.
    #[serde(default)]
    pub inputs: BTreeMap<String, String>,
}

/// `deploy_run_wait` and the view's watch.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaitInput {
    /// The run, from deploy_run_start.
    pub run: String,
    /// The `seq` of the answer you have; the wait ends when the run moves past it.
    #[serde(default)]
    pub after: Option<u64>,
    /// Seconds to wait, 1 to 50 (default 30).
    #[serde(default = "default_wait_s")]
    pub wait_seconds: u64,
}

/// `deploy_run_finish`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishInput {
    /// The run, from deploy_run_start.
    pub run: String,
    /// What was set up, in a sentence, for the operator.
    pub note: String,
}

/// What the operator did in the chat's view (`deploy_operator_act`, the view's alone).
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ActInput {
    /// The run, from deploy_run_start.
    pub run: String,
    /// What the operator pressed.
    pub action: Act,
    /// The step it is about, for approve, confirm, change, skip and retry.
    #[serde(default)]
    pub step: Option<String>,
}

/// `deploy_secret_list` takes nothing.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretListInput {}

/// `deploy_secret_ask`: a secret asked for by name, typed by the operator on the run's page.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretAskInput {
    /// The run, from deploy_run_start.
    pub run: String,
    /// Like an environment variable: A-Z, 0-9, _ (VM140_SSH_PASSWORD).
    pub name: String,
    /// What it is for: lower-case words joined by / (servers/vm140); default general.
    #[serde(default)]
    pub folder: Option<String>,
    /// Why the setup needs it, for the operator.
    pub why: String,
}
