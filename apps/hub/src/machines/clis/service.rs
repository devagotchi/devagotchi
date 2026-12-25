//! The person's go-ahead for an install, as an input request (`input::service`): what it asks,
//! and what their answer records.

use std::collections::{BTreeMap, BTreeSet};

use devagotchi_contracts::{BridgeError, BridgeResult, NeedClass};

use super::model::Installer;
use crate::agenticff::input::service::{Action, Ask};
use crate::agenticff::input::store::{Answer, StoredNeed};

/// The action an install's request finishes (`input::service::finish`).
pub const AI_CLI_INSTALL: &str = "ai_cli_install";
/// What finishes an install's request: the person's press, which asks no secret.
pub(crate) const INSTALL_ACTION: Action = Action {
    name: AI_CLI_INSTALL,
    kept: |_, _, _, _| Box::pin(async { Ok(BTreeSet::new()) }),
    finish: |_, _, _, _, answers| Box::pin(async move { finish(answers) }),
    line: |request| (String::new(), request.id.clone()),
};
/// The one choice that approves it.
pub const INSTALL: &str = "Install";
/// What an approved request records.
pub const APPROVED: &str = "approved";
/// The field the choice is answered in.
const GO: &str = "go";

/// The request that asks the person to approve installing `installer` on `machine`.
pub fn ask(installer: &Installer, machine: &str) -> Ask<'static> {
    Ask {
        action: AI_CLI_INSTALL,
        summary: format!(
            "Install {} on {machine} with {}'s own installer",
            installer.name, installer.vendor
        ),
        message: format!(
            "I'd like to install {} on {machine} with {}'s own installer. Open the link and press {INSTALL} to approve; nothing runs until you do. It runs: {} (from {}).",
            installer.name, installer.vendor, installer.command, installer.source
        ),
        given: BTreeMap::from([
            ("machine".to_string(), machine.to_string()),
            ("cli".to_string(), installer.name.to_string()),
            ("command".to_string(), installer.command.to_string()),
            ("source".to_string(), installer.source.to_string()),
        ]),
        needs: vec![StoredNeed {
            field: GO.to_string(),
            class: NeedClass::Ask,
            question: format!("Install {} on {machine}?", installer.name),
            choices: vec![INSTALL.to_string()],
            hint: installer.command.to_string(),
            link: Some(installer.source.to_string()),
        }],
    }
}

/// The person's answer to an install's request: their press of Install is the approval.
pub fn finish(answers: &BTreeMap<String, String>) -> BridgeResult<Answer> {
    if answers.get(GO).map(String::as_str) == Some(INSTALL) {
        Ok(Answer {
            recorded: APPROVED.to_string(),
            secrets: Vec::new(),
        })
    } else {
        Err(BridgeError::new(
            "invalid_answer",
            format!("press {INSTALL} to approve the install; to refuse it, leave it"),
        ))
    }
}
