//! Secrets by reference in a setup run (POA&M 324): the plan names a secret as Vaultix names it,
//! `vaultix://<project>/<environment>/<path>#<NAME>` (`devagotchi_vault::reference`), never its
//! value, and the run uses it on this computer only, through the one seam every consumer uses
//! (`devagotchi_vault::source::SecretSource`, the local store until the person has Vaultix). An
//! input in braces inside a plan's reference is filled from the run's answers: lower-case in the
//! path's words, upper-case in the name (`vaultix://local/setup/servers/{server}#{server}_SSH_PASSWORD`
//! is `vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD` for the server `vm140`). A plan's
//! `page` input that is `secret` may hold one as its `value`.
//!
//! The one the run signs in with is [`LOGIN`]'s: once it is known, every command on the server
//! signs in with that password through OpenSSH's own askpass (`plan::command`), and the operator
//! types it on the run's page ([`SecretAsk`], `view::page`). The AI asks for any other one by name
//! (`deploy_secret_ask`): the run's page shows a field for it. A plan whose command names a secret
//! is refused ([`check`]): a secret never goes on a command line.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use devagotchi_vault::name::{folder_word, name_word};
use devagotchi_vault::reference::{Reference, SCHEME};
use schemars::JsonSchema;
use serde::Serialize;

use crate::plan::{Plan, PlanError, Text};

/// The input the run signs in with over SSH, when it is known: a reference to the SSH user's
/// password (as `ssh_user` and `server` name the user and the host).
pub const LOGIN: &str = "ssh_password";

/// Whether `text` is a reference, filled or not.
pub fn is_reference(text: &str) -> bool {
    text.starts_with(SCHEME) && text.contains('#')
}

/// The inputs a reference's template names (`server` in `vaultix://local/setup/servers/{server}#…`).
pub fn names_in(template: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { break };
        names.push(after[..close].to_string());
        rest = &after[close + 1..];
    }
    names
}

/// `word` with each `{input}` replaced by `fill(the input's value)`.
fn filled(
    word: &str,
    inputs: &BTreeMap<String, String>,
    fill: fn(&str) -> String,
) -> Result<String, PlanError> {
    let mut out = String::new();
    let mut rest = word;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after
            .find('}')
            .ok_or_else(|| PlanError(format!("{word:?} opens a {{ it never closes")))?;
        let name = &after[..close];
        let value = inputs.get(name).ok_or_else(|| {
            PlanError(format!(
                "the secret's reference needs {name}, which the run does not have yet"
            ))
        })?;
        out.push_str(&fill(value));
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// The reference `template` names, its inputs filled from `inputs`; refused when it is no
/// reference, an input it needs is not known yet, or what it makes is not a reference.
pub fn resolve(template: &str, inputs: &BTreeMap<String, String>) -> Result<Reference, PlanError> {
    let (folder, name) = template
        .strip_prefix(SCHEME)
        .and_then(|rest| rest.split_once('#'))
        .ok_or_else(|| {
            PlanError(format!(
                "{template:?} is no vaultix://<project>/<environment>/<path>#<NAME> reference"
            ))
        })?;
    let mut words = Vec::new();
    for word in folder.split('/') {
        words.push(filled(word, inputs, folder_word)?);
    }
    let name = filled(name, inputs, name_word)?;
    Reference::parse(&format!("{SCHEME}{}#{name}", words.join("/")))
        .map_err(|error| PlanError(error.message))
}

/// A secret never reaches a command: no command, check or operator's line names a secret
/// input or a `vaultix://` reference, and a secret input's `value` is a reference whose inputs
/// the plan declares.
pub fn check(plan: &Plan) -> Result<(), PlanError> {
    for input in plan.inputs.iter().filter(|input| input.secret) {
        let Some(value) = &input.value else { continue };
        if !is_reference(value) {
            return Err(PlanError(format!(
                "input {:?} is secret, so its value is a vaultix://<project>/<environment>/<path>#<NAME> reference, not {value:?}",
                input.id
            )));
        }
        if let Some(missing) = names_in(value)
            .into_iter()
            .find(|name| plan.input(name).is_none())
        {
            return Err(PlanError(format!(
                "input {:?}'s reference names {missing:?}, which is no input of the plan",
                input.id
            )));
        }
    }
    for step in &plan.steps {
        let mut texts: Vec<&str> = Vec::new();
        for text in [&step.run, &step.operator_runs].into_iter().flatten() {
            match text {
                Text::One(one) => texts.push(one),
                Text::PerEdition(each) => texts.extend(each.values().map(String::as_str)),
            }
        }
        texts.extend(step.check.as_deref());
        for text in texts {
            let secret = plan
                .inputs
                .iter()
                .filter(|input| input.secret)
                .find(|input| text.contains(&format!("{{{}}}", input.id)));
            if text.contains(SCHEME) || secret.is_some() {
                return Err(PlanError(format!(
                    "step {:?}'s command names a secret: a secret never goes on a command line (ssh signs in with one through its askpass)",
                    step.id
                )));
            }
        }
    }
    Ok(())
}

/// A secret the operator is asked to type on the run's page, by its name in the vault: never its
/// value, here or anywhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SecretAsk {
    /// Its reference: `vaultix://<project>/<environment>/<path>#<NAME>`.
    pub reference: String,
    /// Its name, in environment-variable style: what the plan and the AI say.
    pub name: String,
    /// Its path inside its environment, by what it is for (`servers/vm140`).
    pub folder: String,
    /// What it is and why it is needed, for the operator.
    pub prompt: String,
    /// The plan's input it is, when a step asks for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// When it was saved, once it is, in milliseconds since 1970: typing it again replaces it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub saved_at: Option<u64>,
}

/// One secret as `deploy_secret_list` answers it: its name, folder and time, never its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SecretKept {
    /// `vaultix://<project>/<environment>/<path>#<NAME>`.
    pub reference: String,
    pub name: String,
    pub folder: String,
    /// When it was saved, in milliseconds since 1970.
    pub saved_at: u64,
    /// Its file does not open where it is: why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damaged: Option<String>,
}

/// `deploy_secret_list`'s answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SecretList {
    /// Where they are kept on this computer.
    pub vault: String,
    /// Where its key is, in words: the keychain, or the file and why.
    pub key: String,
    pub secrets: Vec<SecretKept>,
}

/// `deploy_secret_ask`'s answer: the field on the run's page, or that it is saved already.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SecretAsked {
    pub run: String,
    pub reference: String,
    pub name: String,
    pub folder: String,
    /// It is in the vault already: nothing to type.
    pub saved: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_at: Option<u64>,
    /// A one-time link to the run's page, where the field is: paste it to the operator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_url: Option<String>,
    pub tell_the_operator: String,
}

/// What to say when it is saved already.
pub const ALREADY_SAVED: &str = "It is saved on this computer already: the setup uses it by name. To change it, type it again in its field, or run devagotchi secret set REFERENCE in a terminal here.";

/// What to tell the operator with a field's link.
pub const TELL_THE_OPERATOR: &str = "Open this link on this computer and type it in the field there: it is kept encrypted on this computer, and never reaches me or the chat. Do not paste it here.";
