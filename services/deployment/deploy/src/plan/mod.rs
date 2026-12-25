//! The plan: the runbook's steps as data (`deploy/setup.json`, schema `devagotchi.setup/v1`, which
//! `deploy/SETUP.md` says in prose). What each input is and how it is asked (its class), and what
//! each step is: the AI's, the operator's or a check, where its command runs, what it uploads first,
//! whether it runs as root and must be shown before it runs, and the links the operator follows.
//!
//! The plan is read, never written here: a field this build does not know is ignored, so the data
//! can grow ahead of the reader; a field it needs and does not find refuses the plan by name
//! ([`PlanError`]). The commands come from the plan only, filled from the run's inputs
//! ([`command`]); nothing an AI types becomes a command.

pub mod command;
pub mod links;
pub mod login;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The schema this build reads.
pub const SCHEMA: &str = "devagotchi.setup/v1";

/// What a step's `signs_in_with` may say: `key`, the SSH key alone, never the password.
pub const KEY: &str = "key";

/// The plan this build carries: the repository's `deploy/setup.json` as it was when it was built.
pub const BUILT_IN: &str = include_str!("../../../../../deploy/setup.json");

/// How an input is asked for, and whether it may pass through the AI (deploy/SETUP.md, "The
/// inputs"; plan A2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "kebab-case")]
pub enum InputClass {
    /// The operator states it in the conversation; the AI never infers it.
    Ask,
    /// A secret the operator types on their own page or terminal: never in the chat or the AI.
    Page,
    /// Worked out from other inputs, and shown before it is used.
    Derived,
    /// May pass through the AI by design (the claim link, ADR 0020).
    Exposed,
    /// Made by the server and shown to the operator once.
    ShownOnce,
}

/// One input of the plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Input {
    pub id: String,
    pub class: InputClass,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub choices: Vec<String>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
    /// A template filled from other inputs (`hub.{domain}`): the engine works it out.
    #[serde(default)]
    pub value: Option<String>,
    /// How the AI works it out when there is no template.
    #[serde(default)]
    pub how: Option<String>,
    /// Never passes through the chat or the AI, whatever its class.
    #[serde(default)]
    pub secret: bool,
    /// Where the operator looks it up.
    #[serde(default)]
    pub links: Vec<LinkSpec>,
    /// Why no link helps with it.
    #[serde(default)]
    pub no_link: Option<String>,
    /// The start of the line of a step's output that carries it (`login=`), when a step
    /// `produces` it; else `<id>=`.
    #[serde(default)]
    pub line: Option<String>,
}

impl Input {
    /// Whether the AI may hand this input's value to the run.
    pub fn may_pass_through_the_ai(&self) -> bool {
        !self.secret && matches!(self.class, InputClass::Ask | InputClass::Derived)
    }

    /// Whether `value` is one this input takes: one of its `choices`, and its `pattern` matched;
    /// else what it must be, in words.
    pub fn takes(&self, value: &str) -> Result<(), String> {
        if !self.choices.is_empty() && !self.choices.iter().any(|c| c == value) {
            return Err(format!(
                "{} is one of {}.",
                self.id,
                self.choices.join(", ")
            ));
        }
        if let Some(pattern) = &self.pattern {
            let rule = regex::Regex::new(pattern)
                .map_err(|error| format!("{}'s pattern does not read: {error}", self.id))?;
            if !rule.is_match(value) {
                return Err(format!(
                    "{} does not take {value:?}: {}",
                    self.id,
                    self.prompt.as_deref().unwrap_or("ask the operator again")
                ));
            }
        }
        Ok(())
    }

    /// The start of the output line that carries it.
    pub fn line(&self) -> String {
        self.line.clone().unwrap_or_else(|| format!("{}=", self.id))
    }
}

/// Whose step it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    /// The AI does it: runs its command through the machine engine, or does it in the chat and
    /// reports it.
    Ai,
    /// The operator does it, on their own page or in their own terminal; the run waits for them.
    Operator,
    /// A command whose output is read against what is expected.
    Check,
}

/// Where a step's command runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Where {
    /// On this computer, as written.
    Here,
    /// On the server, over SSH as the operator's user (`ssh -o BatchMode=yes {ssh_user}@{server}`).
    Server,
}

/// A command for every edition, or one per edition.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Text {
    One(String),
    PerEdition(BTreeMap<String, String>),
}

impl Text {
    /// The text for `edition`; `None` when it has none for that edition.
    pub fn for_edition(&self, edition: Option<&str>) -> Option<&str> {
        match self {
            Text::One(text) => Some(text),
            Text::PerEdition(each) => edition
                .and_then(|edition| each.get(edition))
                .map(String::as_str),
        }
    }
}

/// What a link is for, so the view says it in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    /// Where to make something: a token, an account.
    Create,
    /// Where to paste what was made: the hub's own page.
    Paste,
    /// Where to check that it worked.
    Verify,
    /// Something to read first.
    Read,
}

/// One link of a step or an input, as the plan names it: by `ref` (a catalog entry's link
/// `catalog:<kind>/<entry>#<id>`, the plan's own `setup:<id>`, an input's value `input:<id>`, a
/// repository file `file:<path>`) or by `route`, a page of the hub being set up (`/cloud/settings/…`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkSpec {
    pub purpose: Purpose,
    pub label: String,
    #[serde(default, rename = "ref")]
    pub reference: Option<String>,
    #[serde(default)]
    pub route: Option<String>,
}

/// One step of the plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub id: String,
    pub kind: StepKind,
    /// One plain line for the view.
    pub title: String,
    #[serde(default)]
    pub needs: Vec<String>,
    /// Earlier steps it follows (the plan's order already holds them).
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub when: Option<String>,
    /// The operator may leave it out.
    #[serde(default)]
    pub optional: bool,
    /// The command the machine engine runs, when the step has one.
    #[serde(default)]
    pub run: Option<Text>,
    #[serde(default, rename = "where")]
    pub place: Option<Where>,
    /// A repository folder copied to the server first; the command runs inside it.
    #[serde(default)]
    pub upload: Option<String>,
    /// `root`: run with `sudo -n` when the SSH user is not root.
    #[serde(default, rename = "as")]
    pub run_as: Option<String>,
    /// A command the operator runs in their own terminal.
    #[serde(default)]
    pub operator_runs: Option<Text>,
    /// What to do, in words.
    #[serde(default, rename = "do")]
    pub what: Option<String>,
    #[serde(default)]
    pub operator_does: Option<String>,
    /// Shown to the operator, who says yes, before it runs.
    #[serde(default)]
    pub show_first: bool,
    #[serde(default)]
    pub produces: Vec<String>,
    /// What the output of its check (else of its command) must say, inputs filled in.
    #[serde(default)]
    pub expect: Option<String>,
    /// A command that shows the step is done: after its own command, or after the operator says so.
    #[serde(default)]
    pub check: Option<String>,
    #[serde(default)]
    pub check_where: Option<Where>,
    /// `root`: the check runs with `sudo -n` when the SSH user is not root.
    #[serde(default)]
    pub check_as: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub links: Vec<LinkSpec>,
    /// Why the step has no link.
    #[serde(default)]
    pub no_link: Option<String>,
    /// The hub's page where the operator types this step's secret.
    #[serde(default)]
    pub paste_on: Option<String>,
    /// The hub's own setup step that marks this one done (read from the hub; not used here yet).
    #[serde(default)]
    pub hub_setup: Option<String>,
    /// The input naming the user this step signs in as over SSH, in place of `ssh_user`; once the
    /// step is done, every later step signs in as that user too (the admin the run made, its
    /// login proven).
    #[serde(default)]
    pub signs_in_as: Option<String>,
    /// What the operator is told to do when the step fails, in place of the engine's general
    /// words: what was and was not changed, and the way on.
    #[serde(default)]
    pub if_it_fails: Option<String>,
    /// `key`: this step signs in with the SSH key alone, never the saved password, so its success
    /// proves the key works (before password logins are turned off).
    #[serde(default)]
    pub signs_in_with: Option<String>,
}

/// A page the plan links that belongs to no provider (`setup:<id>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupLink {
    pub url: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub docs: Option<String>,
    #[serde(default)]
    pub read: Option<String>,
}

/// The plan: its inputs and its steps, in order.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub schema: String,
    #[serde(default)]
    pub about: String,
    pub inputs: Vec<Input>,
    pub steps: Vec<Step>,
    #[serde(default)]
    pub links: BTreeMap<String, SetupLink>,
}

/// Why a plan cannot be followed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanError(pub String);

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PlanError {}

/// What a step's `when` says about an edition: it holds, it does not, or it is a condition only
/// the operator can say (`the domain's DNS is at Cloudflare`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum When {
    Holds,
    DoesNot,
    /// It names an input not known yet (the edition before the operator says it).
    Unknown,
    Ask(String),
}

impl Plan {
    /// The plan in `text`, checked: its schema, every step's kind and title, a `where` on every
    /// step with a command, ids unique, and every input a step needs declared.
    pub fn read(text: &str) -> Result<Plan, PlanError> {
        let plan: Plan = serde_json::from_str(text)
            .map_err(|error| PlanError(format!("the plan does not read: {error}")))?;
        if plan.schema != SCHEMA {
            return Err(PlanError(format!(
                "the plan's schema is {:?}; this build reads {SCHEMA:?}",
                plan.schema
            )));
        }
        for input in &plan.inputs {
            if let Some(pattern) = &input.pattern {
                regex::Regex::new(pattern).map_err(|error| {
                    PlanError(format!(
                        "input {:?}'s pattern does not read: {error}",
                        input.id
                    ))
                })?;
            }
        }
        crate::secret::check(&plan)?;
        let mut seen = std::collections::BTreeSet::new();
        for step in &plan.steps {
            for id in step.produces.iter().chain(&step.signs_in_as) {
                if plan.input(id).is_none() {
                    return Err(PlanError(format!(
                        "step {:?} names {id:?}, which is no input of the plan",
                        step.id
                    )));
                }
            }
            if step.signs_in_as.is_some() && step.place != Some(Where::Server) {
                return Err(PlanError(format!(
                    "step {:?} signs in as another user but runs no command on the server",
                    step.id
                )));
            }
            if let Some(how) = &step.signs_in_with
                && (how != KEY || step.place != Some(Where::Server))
            {
                return Err(PlanError(format!(
                    "step {:?} signs in with {how:?}: a step on the server may sign in with \"{KEY}\" alone",
                    step.id
                )));
            }
            if !seen.insert(step.id.as_str()) {
                return Err(PlanError(format!(
                    "step {:?} is in the plan twice",
                    step.id
                )));
            }
            if step.run.is_some() && step.place.is_none() {
                return Err(PlanError(format!(
                    "step {:?} has a command but no `where` (here or server)",
                    step.id
                )));
            }
            if step.run.is_none() && (step.upload.is_some() || step.run_as.is_some()) {
                return Err(PlanError(format!(
                    "step {:?} uploads or runs as root but has no command",
                    step.id
                )));
            }
            for user in [&step.run_as, &step.check_as].into_iter().flatten() {
                if user != "root" {
                    return Err(PlanError(format!(
                        "step {:?} runs as {user:?}; this build runs a step as root or as the SSH user",
                        step.id
                    )));
                }
            }
            if step.check.is_some() && step.check_where.is_none() {
                return Err(PlanError(format!(
                    "step {:?} has a check but no `check_where` (here or server)",
                    step.id
                )));
            }
            if let Some(later) = step
                .depends_on
                .iter()
                .find(|id| !seen.contains(id.as_str()))
            {
                return Err(PlanError(format!(
                    "step {:?} depends on {later:?}, which is not an earlier step",
                    step.id
                )));
            }
            if let Some(folder) = step
                .upload
                .as_deref()
                .filter(|f| !crate::upload::carried(f))
            {
                return Err(PlanError(format!(
                    "step {:?} uploads {folder}, which this build does not carry",
                    step.id
                )));
            }
            for link in &step.links {
                if link.reference.is_some() == link.route.is_some() {
                    return Err(PlanError(format!(
                        "a link of step {:?} ({:?}) names neither or both a ref and a route",
                        step.id, link.label
                    )));
                }
            }
        }
        Ok(plan)
    }

    /// The plan this build carries.
    pub fn built_in() -> Result<Plan, PlanError> {
        Plan::read(BUILT_IN)
    }

    pub fn input(&self, id: &str) -> Option<&Input> {
        self.inputs.iter().find(|input| input.id == id)
    }

    pub fn step(&self, id: &str) -> Option<&Step> {
        self.steps.iter().find(|step| step.id == id)
    }

    /// The step whose output gives input `id` (`produces`), when one does: the server's to say,
    /// never the AI's.
    pub fn produced_by(&self, id: &str) -> Option<&Step> {
        self.steps
            .iter()
            .find(|step| step.produces.iter().any(|p| p == id))
    }
}

/// What `when` says, given the inputs known: `edition == commercial` (or `!=`) is decided from
/// the inputs; anything else is the operator's to say.
pub fn when(condition: Option<&str>, inputs: &BTreeMap<String, String>) -> When {
    let Some(condition) = condition.map(str::trim).filter(|c| !c.is_empty()) else {
        return When::Holds;
    };
    for (operator, equal) in [("==", true), ("!=", false)] {
        if let Some((left, right)) = condition.split_once(operator) {
            let (left, right) = (left.trim(), right.trim());
            let simple = |word: &str| {
                !word.is_empty()
                    && word
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            };
            if simple(left) && simple(right) {
                return match inputs.get(left) {
                    Some(value) if (value == right) == equal => When::Holds,
                    Some(_) => When::DoesNot,
                    None => When::Unknown,
                };
            }
        }
    }
    When::Ask(condition.to_string())
}
