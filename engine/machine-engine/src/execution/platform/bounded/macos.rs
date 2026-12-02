//! The bounded child on macOS: `RLIMIT_CPU` (a CPU-time backstop under the wall clock) and
//! `RLIMIT_CORE` (no core file) set between fork and exec, as on Linux, a process group of its
//! own, and the platform's [`OwnedTree`] to observe its end without reaping it and to kill the
//! group (SIGTERM, then SIGKILL, verified).
//!
//! XNU accepts `RLIMIT_AS` and does not enforce it, so the memory cap is a watchdog in the
//! broker: every [`WATCH_INTERVAL`] it adds up the physical footprint of every process in the
//! child's group (`proc_pid_rusage` with `RUSAGE_INFO_V4`, `ri_phys_footprint`: the memory
//! Activity Monitor shows, compressed pages included) and sends the group SIGKILL once the sum
//! passes the cap. The child then ends as one a signal killed, a failure, as on Linux. An
//! allocation can overshoot the cap between two looks; the deadline and `RLIMIT_CPU` stay the
//! backstops. A member of another account (a set-user-ID program) does not show its
//! footprint and is not counted.
// Native OS calls live here and nowhere else in this crate's dependents.
#![allow(unsafe_code)]

use super::super::{OwnedTree, Scope, configure, signal_group};
use std::io;
use std::time::Duration;
use tokio::process::{Child, Command};

/// How often the watchdog adds up the group's footprint.
const WATCH_INTERVAL: Duration = Duration::from_millis(20);

/// The child, owned as the root of its process group, and its memory cap.
pub(super) struct Owned {
    tree: OwnedTree,
    group: u32,
    memory_bytes: u64,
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
    let cpu = (deadline.as_secs() + 2) as libc::rlim_t;
    let limits = move || -> std::io::Result<()> {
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
    // Dropping the child kills it (`kill_on_drop`).
    let Some(group) = child.id() else {
        return Err("the child has no process identity".into());
    };
    match OwnedTree::adopt(&mut child, Scope::Group).await {
        Ok(tree) => Ok((
            child,
            Owned {
                tree,
                group,
                memory_bytes,
            },
        )),
        Err(failure) => Err(failure.detail),
    }
}

impl Owned {
    /// Returns when the child has exited, without reaping it, so its group stays its own
    /// until [`Owned::kill`] has signalled it. Until then the watchdog looks at its memory,
    /// and kills the group past the cap.
    pub(super) async fn exited(&self, child: &mut Child) -> Result<(), String> {
        tokio::select! {
            ended = self.tree.root_exit(child) => return ended.map_err(|error| error.message),
            over = self.watch() => over?,
        }
        // Killed past its cap: its end is awaited as any other.
        self.tree
            .root_exit(child)
            .await
            .map_err(|error| error.message)
    }

    /// Ends the child's whole process group and verifies that nothing in it still runs.
    pub(super) async fn kill(&self) -> Result<(), String> {
        self.tree.terminate().await.map_err(|error| error.message)
    }

    /// Returns once the group's footprint has passed the cap and the group was sent SIGKILL.
    async fn watch(&self) -> Result<(), String> {
        let mut looks = tokio::time::interval(WATCH_INTERVAL);
        loop {
            looks.tick().await;
            let used = footprint(self.group)
                .map_err(|error| format!("the child's memory could not be read: {error}"))?;
            if used > self.memory_bytes {
                return signal_group(self.group, libc::SIGKILL).map_err(|error| error.message);
            }
        }
    }
}

/// The physical footprint, in bytes, of every process in `group` that shows it.
fn footprint(group: u32) -> io::Result<u64> {
    let group =
        libc::pid_t::try_from(group).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let mut pids: Vec<libc::pid_t> = vec![0; 64];
    // The call answers how many PIDs it wrote; a full buffer may mean more.
    let count = loop {
        let bytes = libc::c_int::try_from(pids.len() * size_of::<libc::pid_t>())
            .map_err(|_| io::Error::other("too many processes in the child's group"))?;
        // SAFETY: the buffer and its length in bytes are this vector's.
        let count = unsafe { libc::proc_listpgrppids(group, pids.as_mut_ptr().cast(), bytes) };
        if count < 0 {
            return Err(io::Error::last_os_error());
        }
        let count = count as usize;
        if count < pids.len() {
            break count;
        }
        pids.resize(pids.len() * 4, 0);
    };
    let mut total = 0u64;
    for &pid in &pids[..count] {
        if pid <= 0 {
            continue;
        }
        // SAFETY: a zeroed rusage_info_v4 is a valid value of that plain C struct.
        let mut usage: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
        // SAFETY: RUSAGE_INFO_V4 writes one rusage_info_v4 into `usage`, which outlives the
        // call.
        let read =
            unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, (&raw mut usage).cast()) };
        if read == 0 {
            total = total.saturating_add(usage.ri_phys_footprint);
            continue;
        }
        let error = io::Error::last_os_error();
        match error.raw_os_error() {
            // Gone since it was listed, or another account's.
            Some(libc::ESRCH | libc::EPERM) => {}
            _ => return Err(error),
        }
    }
    Ok(total)
}
