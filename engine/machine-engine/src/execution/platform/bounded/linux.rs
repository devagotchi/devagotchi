//! The bounded child on Linux: `RLIMIT_AS` (memory), `RLIMIT_CPU` (a CPU-time backstop under
//! the wall clock) and `RLIMIT_CORE` (no core file) set between fork and exec, a process
//! group of its own, and the platform's [`OwnedTree`] to observe its end without reaping it
//! and to kill the group (SIGTERM, then SIGKILL, verified). setrlimit(2):
//! man7.org/linux/man-pages/man2/setrlimit.2.html.
// Native OS calls live here and nowhere else in this crate's dependents.
#![allow(unsafe_code)]

use super::super::{OwnedTree, Scope, configure};
use std::time::Duration;
use tokio::process::{Child, Command};

/// The child, owned as the root of its process group.
pub(super) struct Owned(OwnedTree);

/// Sets `resource` to at most `soft` and `hard`, never above the limit this process already
/// has (an unprivileged process may only lower a hard limit). A macro, not a function: the
/// resource's type differs between C libraries.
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

/// Starts `command` in its own process group with its limits set before it runs, and owns
/// it. The CPU limit is the deadline rounded up plus one second (SIGXCPU), and SIGKILL a
/// second later: a backstop should the wall-clock kill not come.
pub(super) async fn start(
    mut command: Command,
    memory_bytes: u64,
    deadline: Duration,
) -> Result<(Child, Owned), String> {
    configure(&mut command);
    let memory = memory_bytes as libc::rlim_t;
    let cpu = (deadline.as_secs() + 2) as libc::rlim_t;
    let limits = move || -> std::io::Result<()> {
        lower!(libc::RLIMIT_AS, memory, memory);
        lower!(libc::RLIMIT_CPU, cpu, cpu + 1);
        lower!(libc::RLIMIT_CORE, 0, 0);
        Ok(())
    };
    // SAFETY: between fork and exec `limits` calls only getrlimit and setrlimit, which are
    // async-signal-safe, and allocates nothing.
    unsafe {
        command.pre_exec(limits);
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("the child could not be started: {error}"))?;
    match OwnedTree::adopt(&mut child, Scope::Group).await {
        Ok(tree) => Ok((child, Owned(tree))),
        // Dropping the child kills it (`kill_on_drop`).
        Err(failure) => Err(failure.detail),
    }
}

impl Owned {
    /// Returns when the child has exited, without reaping it, so its group stays its own
    /// until [`Owned::kill`] has signalled it.
    pub(super) async fn exited(&self, child: &mut Child) -> Result<(), String> {
        self.0.root_exit(child).await.map_err(|error| error.message)
    }

    /// Ends the child's whole process group and verifies that nothing in it still runs.
    pub(super) async fn kill(&self) -> Result<(), String> {
        self.0.terminate().await.map_err(|error| error.message)
    }
}
