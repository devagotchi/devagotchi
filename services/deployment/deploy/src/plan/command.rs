//! A step's command, from the plan and the run's inputs only: the template filled, each value
//! quoted for the shell that reads it, and the whole made into the exact program and arguments
//! the machine engine starts (no shell on this computer). A step on the server is one `ssh` with
//! the filled command as the remote shell's line; a step here is the template's own words.
//!
//! When the run knows the SSH user's password (a reference to it in the person's vault,
//! [`crate::secret::LOGIN`]), every `ssh` and `scp` signs in with it through OpenSSH's own askpass:
//! the program is this binary (`devagotchi secret ssh NAME -- ssh …`), which opens the vault on
//! this computer and answers ssh's prompt once; the command line carries the name, never the value.
//! A step that `signs_in_with` `key` signs in with the key alone, to prove it works.
//!
//! Nothing here runs anything; [`Command`] is what the run shows before it runs and what the
//! machine engine is asked to start.

use std::collections::BTreeMap;

use super::login::{helper, signed};
use super::{PlanError, Step, Where};

/// SSH's options for every command on the server: never ask a question (no terminal is there to
/// answer it), give up on a server that does not answer, and take a new server's host key the
/// first time (said in the view), refusing one that changed.
pub const SSH_OPTIONS: [&str; 6] = [
    "-o",
    "BatchMode=yes",
    "-o",
    "ConnectTimeout=15",
    "-o",
    "StrictHostKeyChecking=accept-new",
];

/// An SSH configuration file every `ssh` and `scp` reads instead of the user's own (`-F`), when
/// the entry point names one (`DEVAGOTCHI_DEPLOY_SSH_CONFIG`, for a test's own keys and known
/// hosts). Set once, before the first run; the view says it beside the commands.
static SSH_CONFIG: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Use `path` as the SSH configuration of every command from now on.
pub fn use_ssh_config(path: String) {
    let _ = SSH_CONFIG.set(path);
}

/// SSH's options, for a password sign-in or not, with the configuration file when one is named.
fn ssh_options(password: bool) -> Vec<String> {
    let options: &[&str] = if password {
        &super::login::SSH_PASSWORD_OPTIONS
    } else {
        &SSH_OPTIONS
    };
    let mut options: Vec<String> = options.iter().map(|s| s.to_string()).collect();
    if let Some(path) = SSH_CONFIG.get() {
        options.push("-F".to_string());
        options.push(path.clone());
    }
    options
}

/// The SSH configuration file every command reads, when one is named: the view says it once.
pub fn ssh_config() -> Option<&'static str> {
    SSH_CONFIG.get().map(String::as_str)
}

/// Where an upload goes on the server: a folder of its own per step and attempt, so a step run
/// again never copies into the last attempt's folder, and a step that signs in as another user
/// (the admin the run made) never copies into one an earlier step made as root.
pub fn upload_dir(run: &str, step: &str, attempt: u32, folder: &str) -> String {
    let name = folder.rsplit('/').next().unwrap_or(folder);
    format!("/tmp/devagotchi-deploy-{run}-{step}-{attempt}/{name}")
}

/// The label of the check that sudo on the server needs no password, before a step that runs as root.
pub const SUDO_CHECK: &str = "Check that sudo needs no password";

/// One program the machine engine starts for a step, and how the view shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// What it is for, in a few words (Copy the installer, Check sudo, Run).
    pub label: String,
    pub program: String,
    pub args: Vec<String>,
    /// The command line as a person reads it.
    pub shown: String,
    /// The reference of the password it signs in with, when it signs in with one.
    pub password: Option<String>,
}

/// What a step needs to run on the server.
pub struct Target<'a> {
    pub user: &'a str,
    pub server: &'a str,
    /// The reference of the password it signs in with, when it signs in with one.
    pub password: Option<String>,
}

/// `value` as one word for a POSIX shell: itself when it holds nothing a shell reads, else in
/// single quotes.
pub fn quote(value: &str) -> String {
    let plain = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "@%+=:,./_-".contains(c));
    if plain {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', r"'\''"))
    }
}

/// `template` with each `{name}` replaced by `value(name)`; a name with no value refuses.
pub fn fill(
    template: &str,
    inputs: &BTreeMap<String, String>,
    value: impl Fn(&str) -> String,
) -> Result<String, PlanError> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            return Err(PlanError(format!(
                "{template:?} opens a {{ it never closes"
            )));
        };
        let name = &after[..close];
        let named = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !named {
            return Err(PlanError(format!(
                "{template:?} has {{{name}}}, which is no input's name"
            )));
        }
        match inputs.get(name) {
            Some(known) => out.push_str(&value(known)),
            None => {
                return Err(PlanError(format!(
                    "the command needs {name}, which the run does not have yet"
                )));
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// `line` split into words as a POSIX shell would (single and double quotes, backslashes), for a
/// command that runs here with no shell. Anything only a shell can do (a pipe, `;`, `&&`, a
/// redirection, `$(…)`, a backquote) refuses: there is no shell to do it.
pub fn words(line: &str) -> Result<Vec<String>, PlanError> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                started = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(inner) => word.push(inner),
                        None => return Err(PlanError(format!("{line:?} leaves a ' open"))),
                    }
                }
            }
            '"' => {
                started = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some(escaped) => word.push(escaped),
                            None => return Err(PlanError(format!("{line:?} ends in \\"))),
                        },
                        Some('$' | '`') => {
                            return Err(PlanError(format!(
                                "{line:?} asks a shell to expand something; a command here runs with none"
                            )));
                        }
                        Some(inner) => word.push(inner),
                        None => return Err(PlanError(format!("{line:?} leaves a \" open"))),
                    }
                }
            }
            '\\' => match chars.next() {
                Some(escaped) => {
                    started = true;
                    word.push(escaped);
                }
                None => return Err(PlanError(format!("{line:?} ends in \\"))),
            },
            '|' | '&' | ';' | '<' | '>' | '`' | '$' | '(' | ')' | '*' | '?' => {
                return Err(PlanError(format!(
                    "{line:?} needs a shell ({c}); a command here runs with none"
                )));
            }
            c if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            c => {
                started = true;
                word.push(c);
            }
        }
    }
    if started {
        words.push(word);
    }
    Ok(words)
}

/// `ssh` with its options to `target`, running `remote` there.
pub fn ssh(target: &Target<'_>, label: &str, remote: &str) -> Command {
    let mut args = ssh_options(target.password.is_some());
    args.push(format!("{}@{}", target.user, target.server));
    args.push(remote.to_string());
    let shown = format!("ssh {}@{} {}", target.user, target.server, quote(remote));
    signed(target, label, "ssh", args, shown)
}

/// The label of the check, on the server, that every uploaded file is this build's.
pub const VERIFY: &str = "Check each copied file's SHA-256";

/// The label of a step's check, after its command or after the operator says it is done.
pub const CHECK: &str = "Check it";

/// `template` as the commands that run it at `place`: on the server one `ssh` (first sudo's check
/// when it runs as root and the user is not), here its own words. `cd` is a folder on the server
/// it runs inside.
fn at(
    step: &Step,
    place: Option<Where>,
    as_root: bool,
    template: &str,
    label: &str,
    inputs: &BTreeMap<String, String>,
    cd: Option<&str>,
) -> Result<Vec<Command>, PlanError> {
    match place {
        Some(Where::Here) => {
            if cd.is_some() || as_root {
                return Err(PlanError(format!(
                    "step {:?} runs here, so it can neither run inside an upload nor as root",
                    step.id
                )));
            }
            let words = words(template)?;
            let mut filled = Vec::with_capacity(words.len());
            for word in &words {
                filled.push(fill(word, inputs, str::to_string)?);
            }
            let Some((program, args)) = filled.split_first() else {
                return Err(PlanError(format!(
                    "step {:?} has an empty command",
                    step.id
                )));
            };
            // The plan's `devagotchi` is this very binary, wherever it is installed.
            let program = match helper() {
                Some(helper) if program == "devagotchi" => helper.to_string(),
                _ => program.clone(),
            };
            Ok(vec![Command {
                label: label.to_string(),
                program,
                args: args.to_vec(),
                shown: filled
                    .iter()
                    .map(|w| quote(w))
                    .collect::<Vec<_>>()
                    .join(" "),
                password: None,
            }])
        }
        Some(Where::Server) => {
            let target = target(step, inputs)?;
            let mut line = fill(template, inputs, quote)?;
            if let Some(dir) = cd {
                line = format!("cd {} && {line}", quote(dir));
            }
            let mut out = Vec::new();
            if as_root && target.user != "root" {
                out.push(ssh(&target, SUDO_CHECK, "sudo -n true"));
                line = format!("sudo -n sh -c {}", quote(&line));
            }
            out.push(ssh(&target, label, &line));
            Ok(out)
        }
        None => Err(PlanError(format!(
            "step {:?} names no `where` for its command",
            step.id
        ))),
    }
}

/// The SSH user and server a step on the server needs: `ssh_user`, or the user the step signs in
/// as (`signs_in_as`).
fn target<'a>(step: &Step, inputs: &'a BTreeMap<String, String>) -> Result<Target<'a>, PlanError> {
    let needed = |name: &str| {
        inputs.get(name).map(String::as_str).ok_or_else(|| {
            PlanError(format!(
                "step {:?} runs on the server and needs {name}, which the run does not have yet",
                step.id
            ))
        })
    };
    let user = needed(step.signs_in_as.as_deref().unwrap_or("ssh_user"))?;
    // One word for ssh: never an option (`-o…`), never a second host.
    if user.is_empty() || user.starts_with('-') || user.contains(['@', ' ', '\'', '"']) {
        return Err(PlanError(format!(
            "step {:?} would sign in as {user:?}, which is no user name",
            step.id
        )));
    }
    // The password it signs in with, by its reference: the run's, unless the step proves the key
    // alone or signs in as another user than the one the password is for.
    let password = match (
        step.signs_in_with.as_deref(),
        &step.signs_in_as,
        inputs.get(crate::secret::LOGIN),
    ) {
        (Some(super::KEY), _, _) | (_, Some(_), _) | (_, _, None) => None,
        (_, None, Some(reference)) => {
            Some(crate::secret::resolve(reference, &BTreeMap::new())?.to_string())
        }
    };
    if password.is_some() && helper().is_none() {
        return Err(PlanError(format!(
            "step {:?} signs in with a saved password, and this run has no askpass to hand it to ssh (devagotchi mcp --deploy has one)",
            step.id
        )));
    }
    Ok(Target {
        user,
        server: needed("server")?,
        password,
    })
}

/// `text` with each `{name}` the run knows filled in, and the rest left as they are: words for
/// the operator, never a command.
pub fn fill_known(text: &str, inputs: &BTreeMap<String, String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after
            .find('}')
            .and_then(|close| inputs.get(&after[..close]).map(|v| (close, v)))
        {
            Some((close, value)) => {
                out.push_str(value);
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The commands that do `step` for `edition`, in order: the upload when it has one (its folder made,
/// then copied), its command, then its check when it has one. `local_upload` is where the upload's
/// files were laid out on this computer; `attempt` numbers this try of the step.
pub fn commands(
    step: &Step,
    edition: Option<&str>,
    inputs: &BTreeMap<String, String>,
    run: &str,
    attempt: u32,
    local_upload: Option<&std::path::Path>,
) -> Result<Vec<Command>, PlanError> {
    let template = step
        .run
        .as_ref()
        .and_then(|text| text.for_edition(edition))
        .ok_or_else(|| {
            PlanError(format!(
                "step {:?} has no command for the edition {}",
                step.id,
                edition.unwrap_or("not chosen yet")
            ))
        })?;
    let mut out = Vec::new();
    let mut cd = None;
    if let Some(folder) = &step.upload {
        if step.place != Some(Where::Server) {
            return Err(PlanError(format!(
                "step {:?} uploads but does not run on the server",
                step.id
            )));
        }
        let local = local_upload.ok_or_else(|| {
            PlanError(format!(
                "step {:?} uploads {folder}, which was not laid out",
                step.id
            ))
        })?;
        let target = target(step, inputs)?;
        let remote = upload_dir(run, &step.id, attempt, folder);
        let parent = remote.rsplit_once('/').map_or("/tmp", |(parent, _)| parent);
        out.push(ssh(
            &target,
            "Make the upload's folder",
            &format!("mkdir -p {}", quote(parent)),
        ));
        let mut args = ssh_options(target.password.is_some());
        args.push("-r".to_string());
        args.push(local.display().to_string());
        args.push(format!("{}@{}:{}", target.user, target.server, remote));
        let shown = format!(
            "scp -r {} {}@{}:{}",
            quote(&local.display().to_string()),
            target.user,
            target.server,
            remote
        );
        out.push(signed(
            &target,
            &format!("Copy {folder} to the server"),
            "scp",
            args,
            shown,
        ));
        // What was copied is this build's: each file's SHA-256, checked on the server.
        let sums: String = crate::upload::hashes(folder)
            .iter()
            .map(|(file, hash)| format!("{hash}  {file}\\n"))
            .collect();
        out.push(ssh(
            &target,
            VERIFY,
            &format!("cd {} && printf '{sums}' | sha256sum -c -", quote(&remote)),
        ));
        cd = Some(remote);
    }
    let root = step.run_as.as_deref() == Some("root");
    out.extend(at(
        step,
        step.place,
        root,
        template,
        "Run",
        inputs,
        cd.as_deref(),
    )?);
    if step.check.is_some() {
        out.extend(check(step, inputs)?);
    }
    Ok(out)
}

/// The commands of `step`'s check alone: run after the operator says their step is done.
pub fn check(step: &Step, inputs: &BTreeMap<String, String>) -> Result<Vec<Command>, PlanError> {
    let template = step
        .check
        .as_deref()
        .ok_or_else(|| PlanError(format!("step {:?} has no check", step.id)))?;
    let root = step.check_as.as_deref() == Some("root");
    at(step, step.check_where, root, template, CHECK, inputs, None)
}

/// What the plan expects the last command's output to say, filled in; `None` when it expects nothing.
pub fn expected(
    step: &Step,
    inputs: &BTreeMap<String, String>,
) -> Result<Option<String>, PlanError> {
    step.expect
        .as_deref()
        .map(|text| fill(text, inputs, str::to_string))
        .transpose()
}
