//! The bounded child on Windows: created suspended (as every root the broker starts), put in
//! a Job Object of its own whose limits are its process memory, one active process (it may
//! start no other), no breakaway, death on an unhandled exception (no error dialog holding
//! it), and the end of every member when the job's last handle closes; then resumed.
//! JOBOBJECT_EXTENDED_LIMIT_INFORMATION: learn.microsoft.com/windows/win32/api/winnt/ns-winnt-jobobject_extended_limit_information.
// Native OS calls live here and nowhere else in this crate's dependents.
#![allow(unsafe_code)]

use super::super::configure;
use super::super::windows::resume::resume_threads;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::null;
use std::time::Duration;
use tokio::process::{Child, Command};
use windows_sys::Win32::Foundation::FALSE;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
    JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};

/// Exit code given to a child the job ends.
const KILLED_EXIT_CODE: u32 = 1;

/// The child's Job Object; closing it ends anything still in it.
pub(super) struct Owned {
    job: OwnedHandle,
}

/// A new, unnamed, non-inheritable Job Object with the child's limits.
fn limited_job(memory_bytes: u64) -> io::Result<OwnedHandle> {
    // SAFETY: no security attributes, no name; the handle returned is owned below.
    let job = unsafe { CreateJobObjectW(null(), null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreateJobObjectW returned this handle and nothing else owns it.
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_PROCESS_MEMORY
        | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
    limits.ProcessMemoryLimit = usize::try_from(memory_bytes).unwrap_or(usize::MAX);
    // SAFETY: `limits` is an initialized struct of the size passed, read during the call.
    if unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } == FALSE
    {
        return Err(io::Error::last_os_error());
    }
    Ok(job)
}

/// Starts `command` suspended, assigns it to its limited job, and only then lets it run. On
/// any failure before it runs, the suspended child is killed (`kill_on_drop`) having executed
/// no code of its own. The deadline is the caller's wall clock; Windows needs no CPU backstop
/// beyond the job.
pub(super) async fn start(
    mut command: Command,
    memory_bytes: u64,
    _deadline: Duration,
) -> Result<(Child, Owned), String> {
    configure(&mut command);
    let child = command
        .spawn()
        .map_err(|error| format!("the child could not be started: {error}"))?;
    let (Some(process), Some(pid)) = (child.raw_handle(), child.id()) else {
        return Err("the child was started without a process handle".into());
    };
    let job = limited_job(memory_bytes)
        .map_err(|error| format!("the child's Job Object could not be made: {error}"))?;
    // SAFETY: both handles are open: the job's above, the process's for the life of `child`.
    if unsafe { AssignProcessToJobObject(job.as_raw_handle(), process) } == FALSE {
        return Err(format!(
            "the child could not be put in its Job Object: {}",
            io::Error::last_os_error()
        ));
    }
    let owned = Owned { job };
    if let Err(error) = resume_threads(process, pid) {
        let _ = owned.end();
        return Err(format!("the child could not be resumed: {error}"));
    }
    Ok((child, owned))
}

impl Owned {
    fn end(&self) -> io::Result<()> {
        // SAFETY: the job handle is open for the life of `self`.
        if unsafe { TerminateJobObject(self.job.as_raw_handle(), KILLED_EXIT_CODE) } == FALSE {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Returns when the child has exited. It is the job's only process (its limit is one),
    /// so the job is then empty.
    pub(super) async fn exited(&self, child: &mut Child) -> Result<(), String> {
        child
            .wait()
            .await
            .map(|_| ())
            .map_err(|error| format!("the child's exit could not be observed: {error}"))
    }

    /// Ends every process in the child's job.
    pub(super) async fn kill(&self) -> Result<(), String> {
        self.end()
            .map_err(|error| format!("the child's Job Object could not be ended: {error}"))
    }
}
