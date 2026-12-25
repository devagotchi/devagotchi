//! The bounded child: one program run with the given stdin, its stdout collected up to a cap,
//! under a memory cap and a wall-clock deadline, and killed with everything it started when
//! it passes either (`.ai/machines/patterns/documents.md`, D3). A document job runs here so that a
//! hostile or huge file can kill the child, never the broker.
//!
//! The child's environment is exactly what the caller passes (Windows adds `SystemRoot`, as
//! for every root the broker starts). Whatever happens, the call returns only once the child
//! has ended: a child past its deadline is reported as [`BoundedFailure::Timeout`], one that
//! wrote more than its cap as [`BoundedFailure::OutputTooLarge`], and one that exited
//! unsuccessfully (its memory cap reached, a crash, a CPU limit) as
//! [`BoundedFailure::Failed`].
//!
//! Owns: no state; each call owns one child until it has ended.
//! Serves: [`run_bounded`], for the broker's document jobs (`devagotchi render`, DOC2).
//! Settings: none of its own; the caller passes the bounds (the broker's
//! `documents.deadline_ms` and `documents.memory_mib`, broker.json, deploy-time).
//! Depends on: tokio's process and pipes; `linux.rs` (`RLIMIT_AS`, `RLIMIT_CPU` and
//! `RLIMIT_CORE` set in the child before it runs, its own process group, observed and
//! killed through the platform's `OwnedTree`); `macos.rs` (the same without `RLIMIT_AS`,
//! which macOS accepts and does not enforce, and a watchdog on the group's physical footprint
//! in its place); `windows.rs` (a Job Object with
//! `JOB_OBJECT_LIMIT_PROCESS_MEMORY`, one active process and `KILL_ON_JOB_CLOSE`, assigned
//! while the child is still suspended).

use std::ffi::OsString;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

/// Sets `resource` to at most `soft` and `hard`, never above the limit this process already
/// has (an unprivileged process may only lower a hard limit), in a child between fork and
/// exec (Linux and macOS). A macro, not a function: the resource's type differs between C
/// libraries.
#[cfg(unix)]
macro_rules! lower {
    ($resource:expr, $soft:expr, $hard:expr) => {{
        let mut current = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: getrlimit and setrlimit are async-signal-safe and only read or write the
        // struct on this stack frame.
        if unsafe { libc::getrlimit($resource, &mut current) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let hard: libc::rlim_t = std::cmp::min($hard, current.rlim_max);
        let soft: libc::rlim_t = std::cmp::min($soft, hard);
        let next = libc::rlimit {
            rlim_cur: soft,
            rlim_max: hard,
        };
        if unsafe { libc::setrlimit($resource, &next) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }};
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as os;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as os;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as os;
/// A root step's child: one combined pipe, its tail kept (the root helper, C6).
#[cfg(unix)]
pub mod tail;

/// The first bytes of the child's stderr kept for the caller; the rest is read and dropped
/// so the child never blocks on it.
pub const STDERR_KEPT: usize = 8 * 1024;

/// One child to run, and its bounds.
#[derive(Debug, Clone, Copy)]
pub struct BoundedChild<'a> {
    pub program: &'a Path,
    pub args: &'a [OsString],
    /// The child's whole environment; nothing of the caller's is inherited.
    pub env: &'a [(OsString, OsString)],
    /// Written to the child's stdin, which is then closed.
    pub stdin: &'a [u8],
    /// The most memory the child may use (Linux: address space; macOS: the physical footprint
    /// of its process group, polled; Windows: committed memory).
    pub memory_bytes: u64,
    /// The longest the child may run, from its start to the end of its output.
    pub deadline: Duration,
    /// The most stdout bytes kept; one more ends the child.
    pub stdout_limit: usize,
}

/// A child that exited successfully: what it wrote.
#[derive(Debug)]
pub struct Finished {
    pub stdout: Vec<u8>,
    /// Its first [`STDERR_KEPT`] bytes of stderr.
    pub stderr: Vec<u8>,
}

/// Why a bounded child gave no answer.
#[derive(Debug)]
pub enum BoundedFailure {
    /// It could not be started or put under its bounds; it never ran unbounded.
    Start(String),
    /// It ran past its deadline and was killed.
    Timeout,
    /// It wrote more than its stdout limit and was killed.
    OutputTooLarge,
    /// It exited unsuccessfully: a code, or none when a signal ended it (its memory cap,
    /// a crash, its CPU limit).
    Failed { code: Option<i32>, stderr: Vec<u8> },
    /// Its pipes or its observation failed, or its end could not be verified.
    Broken(String),
}

impl BoundedFailure {
    /// Whether the child was killed for passing its deadline.
    pub fn is_timeout(&self) -> bool {
        matches!(self, Self::Timeout)
    }
}

/// What stopped the work before the child ended on its own.
enum Stop {
    Overflow,
    Broken(String),
}

fn broken(error: std::io::Error) -> Stop {
    Stop::Broken(error.to_string())
}

/// Runs `child` under its bounds and returns once it has ended (see the module docs).
pub async fn run_bounded(child: BoundedChild<'_>) -> Result<Finished, BoundedFailure> {
    let mut command = Command::new(child.program);
    command
        .args(child.args)
        .env_clear()
        .envs(child.env.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // A child this call stops owning is never left running.
        .kill_on_drop(true);
    let (mut process, owned) = os::start(command, child.memory_bytes, child.deadline)
        .await
        .map_err(BoundedFailure::Start)?;
    let (Some(mut stdin), Some(mut stdout), Some(mut stderr)) = (
        process.stdin.take(),
        process.stdout.take(),
        process.stderr.take(),
    ) else {
        let _ = owned.kill().await;
        return Err(BoundedFailure::Start(
            "the child's pipes were not opened".into(),
        ));
    };
    let write = async move {
        match stdin.write_all(child.stdin).await {
            // A child that ends without reading all its input is judged by how it ended.
            Err(error) if error.kind() != std::io::ErrorKind::BrokenPipe => {
                return Err(broken(error));
            }
            _ => {}
        }
        // Closing stdin tells the child its input is complete.
        drop(stdin);
        Ok(())
    };
    let limit = child.stdout_limit;
    let read_out = async move {
        let mut kept = Vec::new();
        (&mut stdout)
            .take(limit as u64 + 1)
            .read_to_end(&mut kept)
            .await
            .map_err(broken)?;
        if kept.len() > limit {
            return Err(Stop::Overflow);
        }
        Ok(kept)
    };
    let read_err = async move {
        let mut kept = Vec::new();
        (&mut stderr)
            .take(STDERR_KEPT as u64)
            .read_to_end(&mut kept)
            .await
            .map_err(broken)?;
        tokio::io::copy(&mut stderr, &mut tokio::io::sink())
            .await
            .map_err(broken)?;
        Ok(kept)
    };
    let ended = async { owned.exited(&mut process).await.map_err(Stop::Broken) };
    let outcome = tokio::time::timeout(child.deadline, async {
        tokio::try_join!(write, read_out, read_err, ended)
    })
    .await;
    // Whatever happened, nothing the child started outlives this call.
    if let Err(why) = owned.kill().await {
        return Err(BoundedFailure::Broken(format!(
            "the child's end could not be verified: {why}"
        )));
    }
    let status = process.wait().await;
    let (stdout, stderr) = match outcome {
        Err(_) => return Err(BoundedFailure::Timeout),
        Ok(Err(Stop::Overflow)) => return Err(BoundedFailure::OutputTooLarge),
        Ok(Err(Stop::Broken(why))) => return Err(BoundedFailure::Broken(why)),
        Ok(Ok(((), stdout, stderr, ()))) => (stdout, stderr),
    };
    let status = status.map_err(|error| BoundedFailure::Broken(error.to_string()))?;
    if !status.success() {
        return Err(BoundedFailure::Failed {
            code: status.code(),
            stderr,
        });
    }
    Ok(Finished { stdout, stderr })
}

#[cfg(test)]
mod tests;
