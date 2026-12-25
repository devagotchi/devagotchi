//! A pseudo-terminal for an interactive operation (`InputMode::Terminal`): the broker holds
//! the master, the program the slave as its controlling terminal in a session of its own.
//! The same calls on Linux and macOS (`/dev/ptmx`, `grantpt`, `unlockpt`, `TIOCSCTTY`,
//! `TIOCSWINSZ`) but one: the program side's name, `ptsname_r` on Linux and the
//! `TIOCPTYGNAME` ioctl on macOS (what its `ptsname` calls, into a buffer of this call's own).
// Native OS calls live here and nowhere else in this crate's dependents.
#![allow(unsafe_code)]

use std::ffi::{CStr, OsString};
use std::io;
use std::io::{Read as _, Write as _};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::Arc;
use std::task::{Context, Poll, ready};
use tokio::io::unix::AsyncFd;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::process::{Child, Command};

/// The broker's side (the master) of a pseudo-terminal an operation runs on.
pub(crate) struct Terminal {
    master: Arc<AsyncFd<std::fs::File>>,
}

impl Terminal {
    /// A new pseudo-terminal of `cols` by `rows`, and its program side for the root.
    pub(crate) async fn open(cols: u16, rows: u16) -> io::Result<(Self, OwnedFd)> {
        use std::os::unix::fs::OpenOptionsExt;
        // std opens with O_CLOEXEC: no program inherits the master.
        let master = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY)
            .open("/dev/ptmx")?;
        let fd = master.as_raw_fd();
        // SAFETY: `fd` is the open ptmx descriptor `master` owns.
        if unsafe { libc::grantpt(fd) } != 0 || unsafe { libc::unlockpt(fd) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let program_side = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY)
            .open(program_side_name(fd)?)?;
        set_size(fd, cols, rows)?;
        // SAFETY: F_GETFL and F_SETFL on a descriptor `master` owns.
        let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
        if flags == -1 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } == -1
        {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `master` is an open File the AsyncFd owns from here on; its descriptor stays
        // open and unchanged until the AsyncFd drops it.
        let master = unsafe { AsyncFd::register(master) }.map_err(io::Error::from)?;
        Ok((
            Self {
                master: Arc::new(master),
            },
            program_side.into(),
        ))
    }

    /// Reads what the program writes; writes what is typed to it.
    pub(crate) fn io(&self) -> TerminalIo {
        TerminalIo(self.master.clone())
    }

    /// The program's foreground process group gets SIGWINCH from the kernel.
    pub(crate) fn resize(&self, cols: u16, rows: u16) -> io::Result<()> {
        set_size(self.master.get_ref().as_raw_fd(), cols, rows)
    }
}

/// The path of the program side of the pseudo-terminal whose master is `fd`.
#[cfg(target_os = "linux")]
fn program_side_name(fd: i32) -> io::Result<OsString> {
    let mut name = [0 as libc::c_char; 128];
    // SAFETY: the buffer and its length are this array's.
    let failed = unsafe { libc::ptsname_r(fd, name.as_mut_ptr(), name.len()) };
    if failed != 0 {
        return Err(io::Error::from_raw_os_error(failed));
    }
    // SAFETY: ptsname_r succeeded, so it wrote a NUL-terminated name into the buffer.
    let path = unsafe { CStr::from_ptr(name.as_ptr()) };
    Ok(std::ffi::OsStr::from_bytes(path.to_bytes()).to_owned())
}

/// The path of the program side of the pseudo-terminal whose master is `fd`.
#[cfg(target_os = "macos")]
fn program_side_name(fd: i32) -> io::Result<OsString> {
    // TIOCPTYGNAME writes the name into a buffer of exactly 128 bytes (sys/ttycom.h).
    let mut name = [0 as libc::c_char; 128];
    // SAFETY: the ioctl writes at most 128 bytes, a NUL-terminated name, into this array.
    if unsafe { libc::ioctl(fd, libc::TIOCPTYGNAME as libc::c_ulong, name.as_mut_ptr()) } == -1 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the ioctl succeeded, so it wrote a NUL-terminated name into the buffer.
    let path = unsafe { CStr::from_ptr(name.as_ptr()) };
    Ok(std::ffi::OsStr::from_bytes(path.to_bytes()).to_owned())
}

/// TIOCSCTTY as `ioctl` takes it: libc gives it in the request type on Linux, as a `c_uint`
/// on macOS.
#[cfg(target_os = "linux")]
const SET_CONTROLLING_TERMINAL: libc::Ioctl = libc::TIOCSCTTY;
#[cfg(target_os = "macos")]
const SET_CONTROLLING_TERMINAL: libc::c_ulong = libc::TIOCSCTTY as libc::c_ulong;

fn set_size(fd: i32, cols: u16, rows: u16) -> io::Result<()> {
    let size = libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCSWINSZ reads one winsize through the pointer, which outlives the call.
    if unsafe { libc::ioctl(fd, libc::TIOCSWINSZ, &raw const size) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// The master side, as a stream. Once every program side has closed, a read fails with
/// EIO (Linux, and macOS, which may answer end of file instead): that is the end of the
/// program's output, read here as end of file.
pub(crate) struct TerminalIo(Arc<AsyncFd<std::fs::File>>);

impl AsyncRead for TerminalIo {
    fn poll_read(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        loop {
            let mut guard = ready!(self.0.poll_read_ready(context))?;
            let unfilled = buffer.initialize_unfilled();
            match guard.try_io(|master| {
                let mut file: &std::fs::File = master.get_ref();
                file.read(unfilled)
            }) {
                Ok(Ok(length)) => {
                    buffer.advance(length);
                    return Poll::Ready(Ok(()));
                }
                Ok(Err(error)) if error.raw_os_error() == Some(libc::EIO) => {
                    return Poll::Ready(Ok(()));
                }
                Ok(Err(error)) => return Poll::Ready(Err(error)),
                Err(_would_block) => continue,
            }
        }
    }
}

impl AsyncWrite for TerminalIo {
    fn poll_write(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        loop {
            let mut guard = ready!(self.0.poll_write_ready(context))?;
            match guard.try_io(|master| {
                let mut file: &std::fs::File = master.get_ref();
                file.write(bytes)
            }) {
                Ok(result) => return Poll::Ready(result),
                Err(_would_block) => continue,
            }
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

/// Puts the root on the terminal: its stdin, stdout and stderr are the program side, and
/// it leads a new session whose controlling terminal that is.
pub(crate) fn configure_terminal(command: &mut Command, program_side: &OwnedFd) -> io::Result<()> {
    command
        .stdin(Stdio::from(program_side.try_clone()?))
        .stdout(Stdio::from(program_side.try_clone()?))
        .stderr(Stdio::from(program_side.try_clone()?));
    // SAFETY: between fork and exec this calls only async-signal-safe setsid and ioctl, and
    // allocates nothing.
    unsafe {
        command.as_std_mut().pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            if libc::ioctl(0, SET_CONTROLLING_TERMINAL, 0 as libc::c_int) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    Ok(())
}

/// The root as the broker holds it. On Linux and macOS every root is a spawned child, a
/// terminal's too:
/// the program side of its pseudo-terminal is the child's stdio.
pub(crate) type Root = Child;

/// Spawn the root `command` describes; on Linux and macOS a terminal is already in `command`
/// (`configure_terminal`). A `raw_tail` (Windows' cmd sets one; nothing here does) is one more
/// argument: an argument vector reaches the program exactly as given.
pub(crate) fn spawn(
    command: &mut Command,
    _terminal: Option<&Terminal>,
    _account_environment: bool,
    raw_tail: Option<&str>,
) -> io::Result<Root> {
    if let Some(tail) = raw_tail {
        command.arg(tail);
    }
    command.spawn()
}

/// The root's piped stdio, where it has any.
pub(crate) fn piped(root: &mut Root) -> Option<&mut Child> {
    Some(root)
}
