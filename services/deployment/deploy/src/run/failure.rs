//! What the operator is told when a step fails: the plan's own words for it (`if_it_fails`), or
//! the engine's, by how its command ended, naming the saved password it signed in with when it
//! signed in with one.

use super::steps::Ended;
use crate::plan::{self, command};

/// The way on after `step` failed: the plan's own words for it (`if_it_fails`), filled with what
/// the run knows, else `general`.
pub(super) fn way_on(
    step: &plan::Step,
    inputs: &std::collections::BTreeMap<String, String>,
    general: String,
) -> String {
    step.if_it_fails
        .as_deref()
        .map(|words| command::fill_known(words, inputs))
        .unwrap_or(general)
}

/// Why a command failed and what to do, in plain words; `password` names the saved password it
/// signed in with (its reference), when it signed in with one.
pub(super) fn failure(
    label: &str,
    password: Option<&str>,
    ended: &Ended,
    output: &str,
) -> (String, String) {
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
        Ended::Exited(255) if password.is_some() => {
            let name = password.unwrap_or_default();
            (
                format!(
                    "{label}: the server did not take the password saved as {name}, or could not be reached over SSH{}.",
                    said(": ")
                ),
                format!(
                    "Check the server's address and user. If its password changed, type it again in the field of the step that asks for it (or run devagotchi secret set {name} in a terminal here). Then press Try again."
                ),
            )
        }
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
