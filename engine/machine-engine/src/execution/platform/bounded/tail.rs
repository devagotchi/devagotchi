//! A root step's child (the root helper, C6): one program with stdout and stderr on one pipe,
//! in the order written, the last bytes of it kept, its stdin empty, killed with everything it
//! started at its deadline. The same start as [`super::run_bounded`] (a process group of its
//! own, observed and killed through the platform's tree), without a memory cap: a root step is
//! the person's own command. Linux and macOS: the helper runs on neither Windows yet.

use std::ffi::OsString;
use std::os::fd::OwnedFd;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::Command;

use super::{BoundedFailure, os};

/// How long the pipe is read after the child's group has ended: something that left the
/// group (a daemon that made its own session) may hold it open for ever.
const PIPE_GRACE: Duration = Duration::from_secs(1);

/// One child to run, and its bounds.
#[derive(Debug, Clone, Copy)]
pub struct TailChild<'a> {
    pub program: &'a Path,
    pub args: &'a [OsString],
    /// The child's whole environment; nothing of the caller's is inherited.
    pub env: &'a [(OsString, OsString)],
    pub cwd: &'a Path,
    /// The longest it may run.
    pub deadline: Duration,
    /// How many of the output's last bytes are kept.
    pub kept: usize,
}

/// How the child ended, and what it wrote.
#[derive(Debug)]
pub struct Ended {
    /// Its exit code; none when a signal ended it or it ran past its deadline.
    pub code: Option<i32>,
    pub timed_out: bool,
    /// The last `kept` bytes it wrote, stdout and stderr together.
    pub output: Vec<u8>,
    /// Whether it wrote more than that.
    pub truncated: bool,
}

/// The last `limit` bytes of a stream, and whether there were more.
struct Tail {
    bytes: Vec<u8>,
    limit: usize,
    truncated: bool,
}

impl Tail {
    fn push(&mut self, more: &[u8]) {
        self.bytes.extend_from_slice(more);
        if self.bytes.len() > self.limit.saturating_mul(2).max(64 * 1024) {
            self.cut();
        }
    }

    fn cut(&mut self) {
        if self.bytes.len() > self.limit {
            self.truncated = true;
            self.bytes.drain(..self.bytes.len() - self.limit);
        }
    }
}

/// Runs `child` and returns once it and its group have ended (see the module docs). Only a
/// child that could not start, or whose end could not be verified, is an error.
pub async fn run_tail(child: TailChild<'_>) -> Result<Ended, BoundedFailure> {
    let start = |error: std::io::Error| BoundedFailure::Start(error.to_string());
    let (reader, writer) = std::io::pipe().map_err(start)?;
    let second = writer.try_clone().map_err(start)?;
    let mut command = Command::new(child.program);
    command
        .args(child.args)
        .current_dir(child.cwd)
        .env_clear()
        .envs(child.env.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::null())
        .stdout(Stdio::from(writer))
        .stderr(Stdio::from(second))
        // A child this call stops owning is never left running.
        .kill_on_drop(true);
    // `start` takes the command, and with it this process's copies of the pipe's write end:
    // the pipe ends when the child and what it started have closed theirs.
    let (mut process, owned) = os::start(command, u64::MAX, child.deadline)
        .await
        .map_err(BoundedFailure::Start)?;
    let mut pipe = tokio::net::unix::pipe::Receiver::from_owned_fd(OwnedFd::from(reader))
        .map_err(|error| BoundedFailure::Broken(error.to_string()))?;
    let mut tail = Tail {
        bytes: Vec::new(),
        limit: child.kept,
        truncated: false,
    };
    let mut buffer = vec![0_u8; 16 * 1024];
    let mut open = true;
    let deadline = tokio::time::Instant::now() + child.deadline;
    let watched = {
        let exited = owned.exited(&mut process);
        tokio::pin!(exited);
        loop {
            tokio::select! {
                ended = &mut exited => break ended.map(|()| false),
                read = pipe.read(&mut buffer), if open => match read {
                    Ok(0) => open = false,
                    Ok(n) => tail.push(&buffer[..n]),
                    Err(error) => break Err(error.to_string()),
                },
                () = tokio::time::sleep_until(deadline) => break Ok(true),
            }
        }
    };
    // Whatever happened, nothing the child started outlives this call.
    if let Err(why) = owned.kill().await {
        return Err(BoundedFailure::Broken(format!(
            "the child's end could not be verified: {why}"
        )));
    }
    let timed_out = watched.map_err(BoundedFailure::Broken)?;
    if open {
        let _ = tokio::time::timeout(PIPE_GRACE, async {
            while let Ok(n @ 1..) = pipe.read(&mut buffer).await {
                tail.push(&buffer[..n]);
            }
        })
        .await;
    }
    let status = process
        .wait()
        .await
        .map_err(|error| BoundedFailure::Broken(error.to_string()))?;
    tail.cut();
    Ok(Ended {
        code: if timed_out { None } else { status.code() },
        timed_out,
        output: tail.bytes,
        truncated: tail.truncated,
    })
}
