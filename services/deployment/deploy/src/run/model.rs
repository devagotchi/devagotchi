//! The run's wire shapes: what the deploy tools take (closed: an unknown field refuses), and what
//! the AI, the view and the page are answered with (open: answers only gain fields). The view's
//! TypeScript is generated from these (devtool/api-codegen, `apps/web/src/api/generated/deploy.ts`), so
//! the UI keeps no second model of a run (ADR 0024 point 3).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::plan::{InputClass, StepKind, links::Link};

/// The identifier every answer about a run carries.
pub const RUN_SCHEMA: &str = "devagotchi.deploy-run/v1";
/// The tool the view follows a run with, in a chat (its own: `visibility: ["app"]`).
pub const WATCH_TOOL: &str = "deploy_run_watch";
/// The tool the view sends the operator's acts with, in a chat (its own).
pub const ACT_TOOL: &str = "deploy_operator_act";
/// The tool the view reads a run with, when a chat hands it only the run's id.
pub const GET_TOOL: &str = "deploy_run_get";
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
/// Longest value an AI gives for an input: one SSH public key line (an RSA 4096 key is about 740).
pub const MAX_INPUT_CHARS: usize = 1_024;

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
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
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

/// A folder a step copies to the server, from this build, each file with its SHA-256 (checked on
/// the server after the copy).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct UploadView {
    pub folder: String,
    pub files: Vec<FileSum>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FileSum {
    pub name: String,
    pub sha256: String,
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
    /// What the operator can do on it now, as the run would take it.
    pub acts: Vec<Act>,
    /// It asks the operator questions the AI repeats back for their yes.
    pub asks: bool,
    /// The AI has repeated the answers back.
    pub answered: bool,
    pub commands: Vec<CommandView>,
    /// What it will run, every command filled in, before it has run (empty until the questions
    /// it needs are answered).
    pub preview: Vec<String>,
    /// What it copies to the server first: this build's own files, each with its SHA-256.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload: Option<UploadView>,
    /// The command the operator runs in their own terminal, filled in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operator_runs: Option<String>,
    pub links: Vec<Link>,
    /// Where on the hub the operator types this step's secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paste_on: Option<Link>,
    /// The secret this step asks the operator to type on this computer's page, by its name in
    /// their vault: never its value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<crate::secret::SecretAsk>,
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
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub started_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub ended_at: Option<u64>,
}

/// What happened on the run, one line each, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct EventView {
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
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
    /// The operator approved the whole plan: nothing reaches their server before.
    pub plan_approved: bool,
    /// The secrets the AI asked the operator to type on this computer's page, by name.
    pub secrets: Vec<crate::secret::SecretAsk>,
    /// What the operator can do to the whole run now: approve the plan, pause, resume, stop.
    pub acts: Vec<Act>,
    /// The newest events, oldest first.
    pub events: Vec<EventView>,
    /// The run's record on this computer.
    pub record: String,
    /// Where the plan came from: the one this build carries, or a file named for a test.
    pub plan_source: String,
    /// The SSH configuration file every command reads (`ssh -F`), when one was named for a test.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssh_config: Option<String>,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub started_at: u64,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub updated_at: u64,
    /// Every change moves it: a watcher passes it back as `after`.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub seq: u64,
}

/// What the AI follows on every run, said once in `deploy_plan_get` (deploy/SETUP.md, "Rules you
/// follow").
pub const RULES: &[&str] = &[
    "Start a run with deploy_run_start and paste its view_url to the operator at once: the operator watches every step there and acts there.",
    "Never assume an input: ask the operator each `ask` input and report exactly what they said with deploy_step_report on the step that asks it; they confirm your read-back in the view.",
    "Never ask for a secret in the conversation: a `secret` or `page` input is typed by the operator on their own page or terminal. If they paste one into the chat, tell them to make a new one.",
    "A secret is used by its name in the operator's vault on this computer (secret_list): ask for one that is missing with secret_ask, which puts a field for it on the run's page; you never see a value, and no tool answers one.",
    "Every command is the plan's: run a step with deploy_step_run, never by hand, and never another command in its place.",
    "Between steps, call deploy_run_wait: it answers when the operator acts or a running step ends.",
    "When the install prints the claim link, paste it to the operator as it is: it is theirs, one use, one hour (ADR 0020).",
    "When a step fails, tell the operator what failed in plain words and wait: they try it again or stop the run. Do not try another way on your own.",
    "Connect only to the server the operator named.",
];

/// One input as `deploy_plan_get` answers it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PlanInput {
    pub id: String,
    pub class: InputClass,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// How the AI works it out, for a derived input with no template.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// Never given through the AI.
    pub secret: bool,
}

/// One step as `deploy_plan_get` answers it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PlanStep {
    pub id: String,
    pub kind: StepKind,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    pub optional: bool,
    pub show_first: bool,
    /// It has a command the machine engine runs (deploy_step_run).
    pub runs: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
}

/// `deploy_plan_get`'s answer: the rules, the inputs and the steps, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PlanView {
    pub schema: String,
    pub source: String,
    pub rules: Vec<String>,
    pub inputs: Vec<PlanInput>,
    pub steps: Vec<PlanStep>,
}

impl PlanView {
    pub fn of(plan: &crate::plan::Plan, source: &str) -> Self {
        Self {
            schema: plan.schema.clone(),
            source: source.to_string(),
            rules: RULES.iter().map(|rule| rule.to_string()).collect(),
            inputs: plan
                .inputs
                .iter()
                .map(|input| PlanInput {
                    id: input.id.clone(),
                    class: input.class,
                    prompt: input.prompt.clone(),
                    how: input.how.clone(),
                    choices: input.choices.clone(),
                    when: input.when.clone(),
                    secret: !input.may_pass_through_the_ai() && input.class != InputClass::Exposed,
                })
                .collect(),
            steps: plan
                .steps
                .iter()
                .map(|step| PlanStep {
                    id: step.id.clone(),
                    kind: step.kind,
                    title: step.title.clone(),
                    what: step.what.clone().or_else(|| step.operator_does.clone()),
                    when: step.when.clone(),
                    optional: step.optional,
                    show_first: step.show_first,
                    runs: step.run.is_some() || step.check.is_some(),
                    needs: step.needs.clone(),
                })
                .collect(),
        }
    }
}

/// `deploy_run_start`'s answer: the run, and the link to paste to the operator now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Started {
    /// The page on this computer that shows the run live: paste it to the operator now.
    pub view_url: String,
    /// What to say with it.
    pub tell_the_operator: String,
    pub run: RunView,
}

/// `deploy_view_link`'s answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ViewLink {
    pub run: String,
    pub view_url: String,
    pub tell_the_operator: String,
}

/// What to say with a view link.
pub const TELL_THE_OPERATOR: &str = "Open this link on this computer to watch the setup live and to act on it: every command shows there before it runs, and you can pause or stop the run there. It works once; ask me for a new one if you need it.";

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
    /// Approve the whole plan, every command filled in, before the first reaches the server.
    ApprovePlan,
    /// Run this step now, through the machine engine: the operator's yes to a step shown first,
    /// or the operator running one of the AI's steps (or a check) themselves.
    Run,
    /// The operator's step is done, or the answers the AI repeated back are right.
    Confirm,
    /// The answers the AI repeated back are not right: it asks again.
    Change,
    /// Not for this server: the step's condition does not hold.
    Skip,
    /// Try the failed step again.
    Retry,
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
