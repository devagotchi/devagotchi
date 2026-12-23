//! The run's wire shapes: what the deploy tools take (closed: an unknown field refuses), and what
//! the AI, the view and the page are answered with (open: answers only gain fields). The view's
//! TypeScript is generated from these (devtool/api-codegen, `ui/src/api/generated/deploy.ts`), so
//! the UI keeps no second model of a run (ADR 0024 point 3).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::plan::{InputClass, StepKind, links::Link};

/// The identifier every answer about a run carries.
pub const RUN_SCHEMA: &str = "devagotchi.deploy-run/v1";
/// The view's MCP Apps resource (`resources/read`).
pub const VIEW_URI: &str = "ui://devagotchi/deploy";
/// Longest a wait holds before it answers unchanged: under the minute an MCP client waits.
pub const MAX_WAIT_S: u64 = 50;
/// A wait that names no time.
pub const DEFAULT_WAIT_S: u64 = 30;
/// Output a command keeps for the view and the AI: its last 32 KiB. The run's record keeps the
/// same, scrubbed, once the command ends.
pub const MAX_OUTPUT_BYTES: usize = 32 * 1024;
/// Events an answer carries: the newest. The run's record keeps every one.
pub const MAX_EVENTS: usize = 120;
/// Longest note an AI writes on a step.
pub const MAX_NOTE_CHARS: usize = 2_000;
/// Longest value an AI gives for an input.
pub const MAX_INPUT_CHARS: usize = 512;

pub fn default_wait_s() -> u64 {
    DEFAULT_WAIT_S
}

/// Where the run stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    /// Steps are being done.
    Running,
    /// The operator paused it: the AI's steps wait until they resume it.
    Paused,
    /// A step failed: nothing runs until the operator tries it again or stops the run.
    Failed,
    /// The operator stopped it, or the AI's session ended with it.
    Stopped,
    /// Every step is done or skipped.
    Finished,
}

/// Where one step stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    /// Not yet.
    Waiting,
    /// The step the run is at, the AI's to do.
    Next,
    /// Shown to the operator, whose yes it waits for before it runs.
    AwaitingApproval,
    Running,
    /// The operator says their step is done: its check is the AI's to run.
    Checking,
    /// The operator's to do, or to confirm.
    AwaitingOperator,
    Done,
    Failed,
    Skipped,
}

/// Who did something on the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    /// The AI that drives the run, through its tools.
    Ai,
    /// The operator, in the view.
    Operator,
    /// The machine engine, running a command.
    Engine,
}

/// Whose turn it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Turn {
    Ai,
    Operator,
    /// A command is running; both wait for it.
    Engine,
    /// The run is over.
    Nobody,
}

/// The AI driving the run, as its MCP session reported it: the client's name, title and version
/// from `initialize`, and the model only as the AI itself states it (MCP does not report one).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Driver {
    pub client: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_title: Option<String>,
    pub client_version: String,
    /// The model, as the AI said it in `deploy_run_start`; not verified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Whether the client renders MCP Apps views (it declared `io.modelcontextprotocol/ui`).
    pub renders_views: bool,
    /// When the AI last called a deploy tool, in milliseconds since 1970.
    pub seen_at: u64,
}

/// One command a step runs, as shown before and while it runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct CommandView {
    pub label: String,
    /// The command line, scrubbed, exactly as the machine engine is asked to run it.
    pub shown: String,
    pub state: StepState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /// Its output so far, scrubbed: the last [`MAX_OUTPUT_BYTES`].
    pub output: String,
    /// The output was longer, and its start is not shown.
    pub cut: bool,
}

/// One input as the view shows it: its value only when it may pass through the AI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InputView {
    pub id: String,
    pub class: InputClass,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Typed by the operator on their own page or terminal: never shown here.
    pub secret: bool,
    /// Where the operator looks it up.
    pub links: Vec<Link>,
}

/// One step as the view shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct StepView {
    pub id: String,
    pub title: String,
    pub kind: StepKind,
    pub state: StepState,
    /// A condition only the operator can say, or not decided yet, in the plan's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_when: Option<String>,
    /// What to do, in the plan's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect: Option<String>,
    /// It is shown, and waits for the operator's yes, before it runs.
    pub show_first: bool,
    /// The operator may leave it out.
    pub optional: bool,
    /// Why it has no link, when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_link: Option<String>,
    /// It has a check the engine runs when it is done.
    pub checked: bool,
    /// It asks the operator questions the AI repeats back for their yes.
    pub asks: bool,
    /// The AI has repeated the answers back.
    pub answered: bool,
    pub commands: Vec<CommandView>,
    /// The command the operator runs in their own terminal, filled in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operator_runs: Option<String>,
    pub links: Vec<Link>,
    /// Where on the hub the operator types this step's secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paste_on: Option<Link>,
    /// Why it failed, in plain words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// What to do now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    /// What the AI reported on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub attempt: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<u64>,
}

/// What happened on the run, one line each, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct EventView {
    pub seq: u64,
    pub at: u64,
    pub actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    /// What happened, in plain words, scrubbed.
    pub words: String,
}

/// A run, whole: what the AI, the view and the page are each answered with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RunView {
    pub schema: String,
    pub run: String,
    pub state: RunState,
    pub turn: Turn,
    /// What happens next, in plain words.
    pub next: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    pub driver: Driver,
    pub steps: Vec<StepView>,
    pub inputs: Vec<InputView>,
    /// The operator's claim link, once the install printed it (ADR 0020: theirs, one use).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_url: Option<String>,
    /// The hub's own address, from the claim link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub: Option<String>,
    /// Why it stopped, when it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_because: Option<String>,
    /// The newest events, oldest first.
    pub events: Vec<EventView>,
    /// The run's record on this computer.
    pub record: String,
    pub started_at: u64,
    pub updated_at: u64,
    /// Every change moves it: a watcher passes it back as `after`.
    pub seq: u64,
}

/// What the operator does in the view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Hold the run: the AI's next step waits.
    Pause,
    Resume,
    /// End the run, and stop a command that is running.
    Stop,
    /// Yes to a step shown first: run it.
    Approve,
    /// The operator's step is done, or the answers the AI repeated back are right.
    Confirm,
    /// The answers the AI repeated back are not right: it asks again.
    Change,
    /// Not for this server: the step's condition does not hold.
    Skip,
    /// Try the failed step again.
    Retry,
}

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
    pub run: String,
    pub step: String,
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
    pub run: String,
    /// What was set up, in a sentence, for the operator.
    pub note: String,
}

/// What the operator did in the chat's view (`deploy_operator_act`, the view's alone).
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ActInput {
    pub run: String,
    pub action: Act,
    /// The step it is about, for approve, confirm, change, skip and retry.
    #[serde(default)]
    pub step: Option<String>,
}

/// A refusal, the same on every surface: a code, what happened, and what to do (ADR 0024 point 5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Refusal {
    pub code: String,
    pub message: String,
    pub next: String,
}

impl Refusal {
    pub fn new(code: &str, message: impl Into<String>, next: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
            next: next.into(),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} {}", self.code, self.message, self.next)
    }
}

impl std::error::Error for Refusal {}
