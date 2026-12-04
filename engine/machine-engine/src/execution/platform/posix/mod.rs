//! The POSIX core of process ownership, shared by Linux and macOS: a root started in a process
//! group of its own (on a pseudo-terminal, a session), observed without reaping (`waitid` with
//! `WNOWAIT`) and signalled as a group (`kill(-pgid)`); the shell a command line runs in; the
//! pseudo-terminal (`terminal.rs`); and processes started detached (`setsid`, every descriptor
//! above stderr closed on exec).
//!
//! What differs between the two is the OS's own module: how an exit is waited for and how a
//! group's members are listed (`linux.rs`: pidfd and /proc; `macos/`: kqueue and libproc),
//! each with the `OwnedTree` built on them and the detail text naming the OS.
// Native OS calls live here and nowhere else in this crate's dependents.
#![allow(unsafe_code)]

use devagotchi_contracts::{BridgeError, BridgeResult, OperationState};
use std::fs::Metadata;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

mod terminal;
pub(crate) use terminal::{Terminal, TerminalIo, configure_terminal, piped, spawn};

#[cfg(test)]
mod tests;

/// Longest wait between SIGTERM and SIGKILL; it ends early once the group has left.
pub(super) const TERM_GRACE: Duration = Duration::from_millis(200);

pub(crate) const TERMINATION_VERIFIED_DETAIL: &str = " SIGTERM then SIGKILL were issued while the root PID was still owned; no executing members remained in its inherited process group.";
pub(crate) const OBSERVATION_FAILED_DETAIL: &str =
    "Process-group observation failed and requested cancellation. ";
pub(crate) const TERMINATION_UNVERIFIED_DETAIL: &str = " Group termination was not verified";
pub(crate) const PIPE_TIMEOUT_DETAIL: &str = " Output pipes did not close within three seconds of root settlement; a descendant may still hold them open. Reading was stopped, output is incomplete, and processes outside the owned group are not tracked or terminated.";
pub(crate) const EXECUTABLE_RULE: &str = "";

/// Both input modes are available on Linux and macOS.
pub(crate) fn supports_interactive(_mode: devagotchi_contracts::InputMode) -> bool {
    true
}

/// What a running operation's detail says: who it runs as, and where its input comes from.
/// `super::OS` names the system in it ("Linux", "macOS").
pub(crate) fn running_detail(
    account: bool,
    mode: Option<devagotchi_contracts::InputMode>,
) -> String {
    use devagotchi_contracts::InputMode;
    let os = super::OS;
    let who = if account {
        "as the broker's account with its environment"
    } else {
        "with exact argv and a cleared environment"
    };
    match mode {
        None if account => format!(
            "Root spawned as the broker's account with its environment, null stdin, and a new {os} process group. Executable behavior is not sandboxed."
        ),
        None => format!(
            "Root spawned with exact argv, cleared environment, null stdin, and a new {os} process group. Executable behavior is not sandboxed."
        ),
        Some(InputMode::Pipe) => format!(
            "Root spawned {who}, stdin a broker-held pipe for operation_input, and a new {os} process group. Executable behavior is not sandboxed."
        ),
        Some(InputMode::Terminal) => format!(
            "Root spawned {who} plus TERM=xterm-256color, leading a new session whose controlling terminal is a broker-owned pseudo-terminal (stdin, stdout and stderr). Executable behavior is not sandboxed."
        ),
    }
}

/// The shell a `command` line runs in: the account's `$SHELL` when it is one of the
/// Bourne family, else bash, else `/bin/sh`. A login shell of `nologin` or `false` (a
/// service account) is never used. It never fails; the `Result` matches Windows, where a
/// shell script needs Git Bash.
pub(crate) fn shell_command(command: &str) -> BridgeResult<(std::path::PathBuf, Vec<String>)> {
    let bourne = |path: &Path| {
        matches!(
            path.file_name().and_then(|name| name.to_str()),
            Some("bash" | "zsh" | "sh" | "dash" | "ksh")
        ) && std::fs::metadata(path).is_ok_and(|metadata| is_directly_executable(path, &metadata))
    };
    let shell = std::env::var_os("SHELL")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute() && bourne(path))
        .or_else(|| Some(std::path::PathBuf::from("/bin/bash")).filter(|path| bourne(path)))
        .unwrap_or_else(|| std::path::PathBuf::from("/bin/sh"));
    Ok((shell, vec!["-c".to_owned(), command.to_owned()]))
}

/// A grant or request target must be a regular file with an execute bit.
/// What a job without its account's environment keeps on Linux and macOS: nothing. A POSIX
/// program starts with an empty environment (its shell falls back to the system's search
/// path); only Windows needs its system variables (`windows.rs`).
pub(crate) fn system_environment() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    Vec::new()
}

pub(crate) fn is_directly_executable(_path: &Path, metadata: &Metadata) -> bool {
    metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
}

/// Starts the root in its own process group, detached from the broker's
/// terminal signals.
pub(crate) fn configure(command: &mut Command) {
    command.as_std_mut().process_group(0);
}

/// What an owned tree is: the root's process group, or (on a pseudo-terminal) the session
/// it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    Group,
    Session,
}

/// Why a spawned root could not be taken into ownership.
pub(crate) struct AdoptFailure {
    pub(crate) state: OperationState,
    pub(crate) output_complete: bool,
    pub(crate) detail: String,
}

/// Signals an operation's root group for its input (Ctrl-C and Ctrl-\\ on a pipe).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Signaller(pub(super) u32);

impl Signaller {
    pub(crate) fn interrupt(&self) -> BridgeResult<()> {
        signal_group(self.0, libc::SIGINT)
    }

    pub(crate) fn quit(&self) -> BridgeResult<()> {
        signal_group(self.0, libc::SIGQUIT)
    }
}

pub(super) fn observation(error: io::Error) -> BridgeError {
    BridgeError::new("process_observation_error", error.to_string())
}

// WNOWAIT observes the root without releasing its PID. The same owned child is
// not reaped until all process-group signals have been sent, preventing PID reuse
// from retargeting a later group signal at an unrelated process.
pub(super) fn root_exited_without_reaping(pid: u32) -> BridgeResult<bool> {
    let mut information: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let result = unsafe {
        libc::waitid(
            libc::P_PID,
            pid,
            &mut information,
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    };
    if result == -1 {
        let error = std::io::Error::last_os_error();
        if error.kind() == std::io::ErrorKind::Interrupted {
            return Ok(false);
        }
        return Err(BridgeError::new(
            "process_observation_error",
            format!("Cannot observe the owned unreaped root: {error}"),
        ));
    }
    Ok(unsafe { information.si_pid() } != 0)
}

/// `kill(-pgid)`: every member of the group the root leads.
pub(super) fn signal_group(pid: u32, signal: i32) -> BridgeResult<()> {
    if pid == 0 || pid > i32::MAX as u32 {
        return Err(BridgeError::new(
            "process_signal_error",
            "Invalid owned process group",
        ));
    }
    kill_group(pid, signal).map_err(|error| {
        BridgeError::new(
            "process_signal_error",
            format!("Cannot signal the owned process group: {error}"),
        )
    })
}

/// [`signal_group`]'s `kill(-pgid)` with the system's own error, for a caller that must tell
/// one refusal from another (macOS answers EPERM for a group of unreaped zombies). A group
/// that no longer exists (ESRCH) is not an error.
pub(super) fn kill_group(pid: u32, signal: i32) -> io::Result<()> {
    let group = i32::try_from(pid)
        .ok()
        .filter(|group| *group > 0)
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "Invalid owned process group")
        })?;
    // SAFETY: kill(2) with a negative process group ID only sends a signal.
    if unsafe { libc::kill(-group, signal) } == -1 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::ESRCH) {
            return Err(error);
        }
    }
    Ok(())
}

/// A process started by [`spawn_detached`].
pub(crate) struct DetachedChild(std::process::Child);

impl DetachedChild {
    pub(crate) fn try_wait(&mut self) -> std::io::Result<Option<i32>> {
        use std::os::unix::process::ExitStatusExt;
        Ok(self
            .0
            .try_wait()?
            .map(|status| status.code().unwrap_or(128 + status.signal().unwrap_or(0))))
    }
}

/// Start a process in a session of its own, with only its stdin (the null device) and its
/// log open: every other descriptor the caller had, an AI client's pipes among them, is
/// closed when it starts (`detached.rs`).
pub(crate) fn spawn_detached(
    spec: &crate::execution::detached::DetachedSpec<'_>,
) -> std::io::Result<DetachedChild> {
    use std::os::unix::fs::OpenOptionsExt;
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(spec.log)?;
    // An existing log keeps its mode on open; it is the user's alone either way.
    log.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    let mut command = std::process::Command::new(spec.program);
    command
        .args(spec.args)
        .env_clear()
        .envs(spec.env.iter().map(|(k, v)| (k, v)))
        .current_dir(spec.cwd)
        .stdin(std::process::Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    // SAFETY: between fork and exec this calls only async-signal-safe functions
    // (setsid, syscall, sysconf, fcntl) and allocates nothing.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            // Everything above stderr closes on exec. CLOSE_RANGE_CLOEXEC (Linux 5.11+)
            // marks them in one call; older kernels, and macOS, which has no close_range,
            // get the same one descriptor at a time.
            #[cfg(target_os = "linux")]
            let marked = libc::syscall(
                libc::SYS_close_range,
                3u32,
                u32::MAX,
                libc::CLOSE_RANGE_CLOEXEC as u32,
            );
            #[cfg(not(target_os = "linux"))]
            let marked = -1;
            if marked != 0 {
                let max = match libc::sysconf(libc::_SC_OPEN_MAX) {
                    n if n > 0 => n.min(65_536) as libc::c_int,
                    _ => 4096,
                };
                for fd in 3..max {
                    libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
                }
            }
            Ok(())
        });
    }
    command.spawn().map(DetachedChild)
}
