//! How a step on the server signs in: with the SSH key ssh finds by itself, or, when the run knows
//! the SSH user's password (its reference, [`crate::secret::LOGIN`]), with that password through
//! OpenSSH's own askpass. Then the program is this binary (`devagotchi secret ssh <reference> --
//! ssh …`), which resolves the reference through the one seam (`devagotchi_vault::source`), on
//! this computer, and answers ssh's prompt once; the command line carries the reference, never the
//! value.

use super::command::{Command, Target};

/// SSH's options when it signs in with a password: it may ask, its askpass answers once, and a
/// refused password ends it at once (no second prompt, which nothing would answer).
pub const SSH_PASSWORD_OPTIONS: [&str; 8] = [
    "-o",
    "BatchMode=no",
    "-o",
    "NumberOfPasswordPrompts=1",
    "-o",
    "ConnectTimeout=15",
    "-o",
    "StrictHostKeyChecking=accept-new",
];

/// This binary: ssh's askpass, and what a plan's `devagotchi` command here runs. Set once, where
/// `devagotchi mcp --deploy` starts; a run without it signs in with no password.
static HELPER: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Use `path` (this binary) as ssh's askpass, and for the plan's `devagotchi` commands here.
pub fn use_helper(path: String) {
    let _ = HELPER.set(path);
}

/// The binary that is ssh's askpass, when one was set.
pub fn helper() -> Option<&'static str> {
    HELPER.get().map(String::as_str)
}

/// `program` with `args`, signing in with `target`'s password when it has one: then this binary
/// runs it (`secret ssh NAME -- program args`), and the line shown says so.
pub(super) fn signed(
    target: &Target<'_>,
    label: &str,
    program: &str,
    args: Vec<String>,
    shown: String,
) -> Command {
    match (&target.password, helper()) {
        (Some(reference), Some(helper)) => {
            let mut through = vec![
                "secret".to_string(),
                "ssh".to_string(),
                reference.clone(),
                "--".to_string(),
                program.to_string(),
            ];
            through.extend(args);
            Command {
                label: label.to_string(),
                program: helper.to_string(),
                args: through,
                shown: format!(
                    "{shown}   # signs in with the password {reference}, through ssh's askpass"
                ),
                password: Some(reference.clone()),
            }
        }
        _ => Command {
            label: label.to_string(),
            program: program.to_string(),
            args,
            shown,
            password: None,
        },
    }
}
