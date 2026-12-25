//! macOS process ownership: the root's inherited process group, on the POSIX core
//! (`posix/`: the group, `waitid`, `kill(-pgid)`, the pseudo-terminal, detached processes).
//! This is the kqueue and libproc part, macOS's answer to Linux's pidfd and /proc.
//!
//! The root stays unreaped while it is observed and signalled, so its PID and group identity
//! cannot be reused by an unrelated process.
//!
//! Exits are events, not polls: a kqueue holding one `EVFILT_PROC`/`NOTE_EXIT` filter becomes
//! readable when the process it names exits, and the runtime waits on that kqueue as on any
//! descriptor. The event comes as the process exits, a moment before `waitid` can see it, so
//! the root is then looked at every millisecond until it can; and while the root runs it is
//! looked at every quarter second besides, so an exit the filter missed (one under way when it
//! was added) is still seen. A system that refuses the filter falls back to looking every
//! 20 ms.
//!
//! Members are listed by libproc: a group by `proc_listpgrppids`, a session by
//! `proc_listallpids` and `getsid`. A member that has exited and is unreaped (`SZOMB` in
//! `proc_pidinfo`'s BSD information) no longer counts. macOS has no pidfd, so a session's
//! member is signalled by number right after it was checked to be one (Linux does the same
//! when it has no pidfd); a group is signalled with one `kill(-pgid)`, as on Linux.
// Native OS calls live here and nowhere else in this crate's dependents.
#![allow(unsafe_code)]

use super::posix::*;
use crate::execution::GROUP_SETTLE;
use devagotchi_contracts::{BridgeError, BridgeResult, OperationState};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::time::Duration;
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;
use tokio::process::Child;
use tokio::time::{sleep, timeout};

/// Members watched at once. Settlement re-reads the group once all of them have ended, so
/// a larger group is watched in turns.
const MAX_WATCHED: usize = 64;
/// The look interval when the system refuses an exit filter.
const NO_WATCH_INTERVAL: Duration = Duration::from_millis(20);
/// An exit filter says only when its process exits. A member can leave the group without
/// exiting (`setsid`, as a daemon does), so the group is read again at least this often.
const MEMBERSHIP_RECHECK: Duration = Duration::from_millis(100);
/// After the root's exit event, how often it is looked at until `waitid` sees it.
const EXIT_SEEN_INTERVAL: Duration = Duration::from_millis(1);
/// While the root runs, the longest wait for its exit event between looks.
const EXIT_BACKSTOP: Duration = Duration::from_millis(250);

/// The system's name in the detail text the POSIX core writes.
pub(crate) const OS: &str = "macOS";
pub(crate) const SCOPE: &str = "macOS root process and inherited process group; excludes processes that leave the group. This is not OS containment.";
/// An operation on a pseudo-terminal: its root leads a new session, and job control may put
/// its children in process groups of their own, so the session is what is owned.
pub(crate) const SCOPE_TERMINAL: &str = "macOS root process and the session it leads on a broker-owned pseudo-terminal, every process group in it included; excludes processes that start a session of their own. This is not OS containment.";

/// The root's PID and inherited process group, held while the root is unreaped, and a
/// kqueue watching the root's exit when the system allows one.
pub(crate) struct OwnedTree {
    pid: u32,
    root: Option<AsyncFd<OwnedFd>>,
    scope: Scope,
}

impl OwnedTree {
    pub(crate) async fn adopt(child: &mut Child, scope: Scope) -> Result<Self, AdoptFailure> {
        let Some(pid) = child.id() else {
            return Err(AdoptFailure {
                state: OperationState::Unknown,
                output_complete: false,
                detail: "Spawn returned no process identity; resource status cannot be certified."
                    .into(),
            });
        };
        // The root is this broker's unreaped child, so its PID names it alone.
        let root = match exit_watch(pid) {
            Ok(root) => root,
            Err(error) if watch_refused(&error) => None,
            Err(error) => {
                return Err(AdoptFailure {
                    state: OperationState::Unknown,
                    output_complete: false,
                    detail: format!("Cannot watch the owned root's exit with kqueue: {error}"),
                });
            }
        };
        Ok(Self { pid, root, scope })
    }

    /// Signals the root's process group on the operation's behalf (Ctrl-C on a pipe). Only
    /// while the root is unreaped, which the job guarantees by stopping input first.
    pub(crate) fn signaller(&self) -> Signaller {
        Signaller(self.pid)
    }

    /// Returns when the root has exited, without reaping it.
    pub(crate) async fn root_exit(&self, _child: &mut Child) -> BridgeResult<()> {
        let mut reported = false;
        loop {
            if root_ended(self.pid)? {
                return Ok(());
            }
            match &self.root {
                Some(root) if !reported => {
                    if let Ok(ready) = timeout(EXIT_BACKSTOP, root.readable()).await {
                        ready.map_err(observation)?.retain_ready();
                        reported = true;
                    }
                }
                Some(_) => sleep(EXIT_SEEN_INTERVAL).await,
                None => sleep(NO_WATCH_INTERVAL).await,
            }
        }
    }

    /// Returns when no member of the owned group is executing. It lists the group, sleeps
    /// until every member it found has exited (or the recheck comes), and lists again: a
    /// member may have started another before it ended.
    pub(crate) async fn members_settled(&self) -> BridgeResult<()> {
        loop {
            let members = members(self.pid, self.scope)?;
            if members.is_empty() {
                return Ok(());
            }
            if self.root.is_none() {
                sleep(NO_WATCH_INTERVAL).await;
                continue;
            }
            let mut watched = Vec::new();
            for member in members.into_iter().take(MAX_WATCHED) {
                let fd = match exit_watch(member) {
                    Ok(Some(fd)) => fd,
                    Ok(None) => continue,
                    // Another account's process (a set-user-ID program): not watched, and
                    // the recheck below lists it again.
                    Err(error) if watch_refused(&error) => continue,
                    Err(error) => return Err(observation(error)),
                };
                // Watched by number: keep it only if that number still names a member.
                if member_state(member, self.pid, self.scope)? {
                    watched.push(fd);
                }
            }
            let all_ended = async {
                for fd in &watched {
                    fd.readable().await.map_err(observation)?.retain_ready();
                }
                Ok::<_, BridgeError>(())
            };
            if let Ok(ended) = timeout(MEMBERSHIP_RECHECK, all_ended).await {
                ended?;
            }
        }
    }

    /// SIGTERM, up to a short grace for the group to leave, SIGKILL, then verified
    /// settlement of the group.
    pub(crate) async fn terminate(&self) -> BridgeResult<()> {
        let term_error = self.signal_all(libc::SIGTERM).err();
        let _ = timeout(TERM_GRACE, self.members_settled()).await;
        let kill_error = self.signal_all(libc::SIGKILL).err();
        if let Some(error) = term_error.or(kill_error) {
            return Err(error);
        }
        match timeout(GROUP_SETTLE, self.members_settled()).await {
            Ok(settled) => settled,
            Err(_) => Err(BridgeError::new(
                "termination_unverified",
                "Executing members remained in the owned process group after SIGKILL",
            )),
        }
    }

    /// Every owned member: the group with one call, a session member by member (job control
    /// gives a terminal's pipelines groups of their own), each by number right after it was
    /// checked to be one.
    fn signal_all(&self, signal: i32) -> BridgeResult<()> {
        if self.scope == Scope::Group {
            return match kill_group(self.pid, signal) {
                Ok(()) => Ok(()),
                // macOS refuses kill(-pgid) with EPERM, not ESRCH, when every process left in
                // the group is an unreaped zombie, as the root is kept on purpose: when no
                // member executes, nothing was there to signal. A member that runs and
                // refuses (another account's) is still an error.
                Err(error)
                    if error.raw_os_error() == Some(libc::EPERM)
                        && members(self.pid, self.scope)?.is_empty() =>
                {
                    Ok(())
                }
                Err(error) => Err(BridgeError::new(
                    "process_signal_error",
                    format!("Cannot signal the owned process group: {error}"),
                )),
            };
        }
        for member in members(self.pid, self.scope)? {
            if !member_state(member, self.pid, self.scope)? {
                continue;
            }
            // SAFETY: plain kill(2) of a member just checked to be one.
            if unsafe { libc::kill(member as libc::pid_t, signal) } == -1 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() != Some(libc::ESRCH) {
                    return Err(BridgeError::new(
                        "process_signal_error",
                        format!("Cannot signal an owned session member: {error}"),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// A kqueue watching `pid`'s exit, registered with the runtime: readable once that process
/// has exited. None when no such process exists any more.
fn exit_watch(pid: u32) -> io::Result<Option<AsyncFd<OwnedFd>>> {
    let pid =
        libc::pid_t::try_from(pid).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: kqueue takes nothing and returns a new descriptor, or -1.
    let queue = unsafe { libc::kqueue() };
    if queue == -1 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: kqueue returned a new descriptor that nothing else owns; the OwnedFd keeps it
    // open, unreplaced, for as long as the runtime has it registered.
    let queue = unsafe { OwnedFd::from_raw_fd(queue) };
    // A kqueue is never inherited across fork; close-on-exec keeps it from any exec too.
    // SAFETY: F_SETFD on a descriptor `queue` owns.
    if unsafe { libc::fcntl(queue.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } == -1 {
        return Err(io::Error::last_os_error());
    }
    let change = libc::kevent {
        // A pid_t that is not negative, as `try_from` above made sure.
        ident: pid as libc::uintptr_t,
        filter: libc::EVFILT_PROC,
        flags: libc::EV_ADD | libc::EV_ONESHOT,
        fflags: libc::NOTE_EXIT,
        data: 0,
        udata: std::ptr::null_mut(),
    };
    // SAFETY: one change, read from this frame; no event is written back, no timeout.
    let added = unsafe {
        libc::kevent(
            queue.as_raw_fd(),
            &change,
            1,
            std::ptr::null_mut(),
            0,
            std::ptr::null(),
        )
    };
    if added == -1 {
        let error = io::Error::last_os_error();
        return match error.raw_os_error() {
            Some(libc::ESRCH) => Ok(None),
            _ => Err(error),
        };
    }
    // SAFETY: `queue` stays open and unchanged until the AsyncFd drops it.
    Ok(Some(unsafe {
        AsyncFd::register_with_interest(queue, Interest::READABLE)
    }?))
}

/// The system refused an exit filter: a sandbox, or another account's process.
fn watch_refused(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::ENOSYS | libc::EPERM | libc::EACCES)
    )
}

/// Whether the root has exited: `waitid` sees it, or libproc reports it a zombie (it has
/// exited and waits, unreaped, for this broker).
fn root_ended(pid: u32) -> BridgeResult<bool> {
    Ok(root_exited_without_reaping(pid)? || exited(pid)?)
}

/// The executing members of the owned group, listed while the root remains unreaped.
#[cfg(test)]
fn group_members(group: u32) -> BridgeResult<Vec<u32>> {
    members(group, Scope::Group)
}

/// The executing members of the root's group or session, listed while the root remains
/// unreaped.
fn members(root: u32, scope: Scope) -> BridgeResult<Vec<u32>> {
    let group = libc::pid_t::try_from(root).map_err(|_| {
        BridgeError::new("process_observation_error", "Invalid owned process group")
    })?;
    let candidates = match scope {
        // SAFETY: the buffer and its length in bytes are the caller's vector's.
        Scope::Group => {
            listed(|buffer, bytes| unsafe { libc::proc_listpgrppids(group, buffer, bytes) })?
        }
        // SAFETY: as above.
        Scope::Session => listed(|buffer, bytes| unsafe { libc::proc_listallpids(buffer, bytes) })?,
    };
    let mut members = Vec::new();
    for pid in candidates {
        if member_state(pid, root, scope)? {
            members.push(pid);
        }
    }
    Ok(members)
}

/// The PIDs a libproc list call names. Such a call takes a buffer and its length in bytes
/// and answers how many PIDs it wrote, or -1; a full buffer may mean more, so it is asked
/// again with a larger one.
fn listed(list: impl Fn(*mut libc::c_void, libc::c_int) -> libc::c_int) -> BridgeResult<Vec<u32>> {
    let mut capacity = 256usize;
    loop {
        let mut pids: Vec<libc::pid_t> = vec![0; capacity];
        let bytes = libc::c_int::try_from(capacity * size_of::<libc::pid_t>()).map_err(|_| {
            BridgeError::new("process_observation_error", "Too many processes to list")
        })?;
        let count = list(pids.as_mut_ptr().cast(), bytes);
        if count < 0 {
            return Err(BridgeError::new(
                "process_observation_error",
                format!(
                    "Cannot list processes with libproc: {}",
                    io::Error::last_os_error()
                ),
            ));
        }
        let count = count as usize;
        if count < capacity {
            pids.truncate(count);
            return Ok(pids
                .into_iter()
                .filter_map(|pid| u32::try_from(pid).ok().filter(|pid| *pid != 0))
                .collect());
        }
        capacity *= 4;
    }
}

/// Whether `pid` is an executing member of the root's group (or session) now; a process
/// that is gone, or has exited and waits to be reaped, is not.
fn member_state(pid: u32, root: u32, scope: Scope) -> BridgeResult<bool> {
    let Ok(id) = libc::pid_t::try_from(pid) else {
        return Ok(false);
    };
    // SAFETY: getpgid and getsid take a process ID and only read the process table.
    let owner = unsafe {
        match scope {
            Scope::Group => libc::getpgid(id),
            Scope::Session => libc::getsid(id),
        }
    };
    if owner == -1 {
        let error = io::Error::last_os_error();
        return match error.raw_os_error() {
            Some(libc::ESRCH) => Ok(false),
            _ => Err(BridgeError::new(
                "process_observation_error",
                format!("Cannot read a process's group or session: {error}"),
            )),
        };
    }
    if u32::try_from(owner).ok() != Some(root) {
        return Ok(false);
    }
    Ok(!exited(pid)?)
}

/// Whether `pid` has exited: gone, or a zombie waiting to be reaped. Another account's
/// process (a set-user-ID program in the group) does not show its status and counts as
/// running, so settlement waits for it rather than passing it by.
fn exited(pid: u32) -> BridgeResult<bool> {
    let Ok(id) = libc::c_int::try_from(pid) else {
        return Ok(true);
    };
    // SAFETY: a zeroed proc_bsdinfo is a valid value of that plain C struct.
    let mut information: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: the buffer is `information`, `size` bytes, alive for the call.
    let filled = unsafe {
        libc::proc_pidinfo(
            id,
            libc::PROC_PIDTBSDINFO,
            0,
            (&raw mut information).cast(),
            size,
        )
    };
    if filled == size {
        return Ok(information.pbi_status == libc::SZOMB);
    }
    if filled > 0 {
        return Err(BridgeError::new(
            "process_observation_error",
            "Incomplete libproc process information",
        ));
    }
    // libproc answers 0 for a failure and sets errno.
    let error = io::Error::last_os_error();
    match error.raw_os_error() {
        Some(libc::ESRCH) => Ok(true),
        Some(libc::EPERM) => Ok(false),
        _ => Err(BridgeError::new(
            "process_observation_error",
            format!("Cannot inspect a process with libproc: {error}"),
        )),
    }
}

#[cfg(test)]
mod tests;
