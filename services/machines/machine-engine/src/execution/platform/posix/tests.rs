//! The POSIX core on the real OS, Linux and macOS alike: processes started detached
//! (`spawn_detached`), which outlive the broker, and a program on a pseudo-terminal.

use super::*;
use crate::execution::detached::DetachedSpec;
use std::{ffi::OsString, os::fd::AsRawFd};

/// What the detached shell prints on its second line: its session on Linux (/proc), and on
/// macOS, which has no /proc, whether it leads a process group of its own (`setsid` makes it
/// lead both a session and a group).
#[cfg(target_os = "linux")]
const SESSION_LINE: &str = "cut -d' ' -f6 /proc/$$/stat";
#[cfg(target_os = "macos")]
const SESSION_LINE: &str =
    "[ \"$(ps -o pgid= -p $$ | tr -d ' ')\" = \"$$\" ] && echo leader || echo member";

/// Where the shell's own descriptors are listed.
#[cfg(target_os = "linux")]
const FD_DIR: &str = "/proc/self/fd";
#[cfg(target_os = "macos")]
const FD_DIR: &str = "/dev/fd";

#[test]
fn a_detached_process_holds_nothing_of_its_callers_and_has_a_session_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    // A descriptor the caller left inheritable, as an AI client's pipe to it may be.
    let extra = std::fs::File::open("/dev/null").unwrap();
    let fd = extra.as_raw_fd();
    // SAFETY: clears close-on-exec on a descriptor this test owns.
    assert_eq!(unsafe { libc::fcntl(fd, libc::F_SETFD, 0) }, 0);
    let log = dir.path().join("log");
    let script = format!(
        "[ -e {FD_DIR}/{fd} ] && echo leaked || echo closed; {SESSION_LINE}; echo \"secret=${{SECRET:-none}}\"; pwd"
    );
    let env = vec![(
        OsString::from("PATH"),
        std::env::var_os("PATH").unwrap_or_default(),
    )];
    let args = [OsString::from("-c"), OsString::from(script)];
    let mut child = spawn_detached(&DetachedSpec {
        program: Path::new("/bin/sh"),
        args: &args,
        env: &env,
        cwd: dir.path(),
        log: &log,
    })
    .unwrap();
    let began = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        assert!(began.elapsed() < Duration::from_secs(10), "never exited");
        std::thread::sleep(Duration::from_millis(20));
    }
    let out = std::fs::read_to_string(&log).unwrap();
    let lines: Vec<&str> = out.lines().map(str::trim).collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert_eq!(
        lines[0], "closed",
        "the caller's descriptor reached it: {out}"
    );
    #[cfg(target_os = "linux")]
    {
        // SAFETY: getsid(0) reads this process's own session id.
        let ours = unsafe { libc::getsid(0) };
        assert_ne!(
            lines[1],
            ours.to_string(),
            "it shares the caller's session: {out}"
        );
    }
    #[cfg(target_os = "macos")]
    assert_eq!(lines[1], "leader", "it has no session of its own: {out}");
    assert_eq!(lines[2], "secret=none", "only the given environment: {out}");
    assert_eq!(
        lines[3],
        std::fs::canonicalize(dir.path()).unwrap().to_str().unwrap()
    );
    let mode = std::fs::metadata(&log).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    drop(extra);
}

/// A program on a broker-owned pseudo-terminal: it sees the size set, the terminal is its
/// session's controlling terminal (`/dev/tty` opens), and once it exits the master reads to an
/// end (EIO on Linux; EIO or end of file on macOS) rather than failing.
#[tokio::test]
async fn a_program_on_the_terminal_sees_its_size_and_its_exit_ends_the_output() {
    use tokio::io::AsyncReadExt;
    let (terminal, program_side) = Terminal::open(100, 30).await.unwrap();
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "stty size; : < /dev/tty && echo controlling; exit 0"]);
    configure_terminal(&mut command, &program_side).unwrap();
    drop(program_side);
    let mut child = spawn(&mut command, Some(&terminal), false, None).unwrap();
    // The broker's copies of the program side close with the command, as after any spawn.
    drop(command);
    let mut output = Vec::new();
    let mut io = terminal.io();
    tokio::time::timeout(Duration::from_secs(20), io.read_to_end(&mut output))
        .await
        .expect("the output ended")
        .unwrap();
    let text = String::from_utf8_lossy(&output);
    assert!(text.contains("30 100"), "{text}");
    assert!(text.contains("controlling"), "{text}");
    assert!(child.wait().await.unwrap().success());
}
