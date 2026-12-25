//! A saved password used by OpenSSH's own askpass, never written where anyone reads it: not on a
//! command line, not in an environment variable, not in a file. [`run`] starts `ssh` (or `scp`)
//! with `SSH_ASKPASS` naming this binary itself and `SSH_ASKPASS_REQUIRE=force` (OpenSSH 8.4 and
//! later: the helper answers even with no display), and [`ENV`] naming a one-time channel on
//! 127.0.0.1 that this process alone serves while ssh runs: a port and a 256-bit token, no value.
//! When ssh asks for the password it runs the helper with its prompt; the helper ([`ask`]) gives
//! the channel the token and the prompt, and prints what it answers for ssh to read. The channel
//! answers one password prompt, once, and nothing else (a passphrase, a yes/no question), and dies
//! with ssh. Everything ssh prints passes through [`Scrubber`] first, the value taken out.
//!
//! What this keeps the value from: the AI and every tool, the setup run's view and record, the
//! machine engine's journal, `ps`, and the environment of every other process. What it cannot keep
//! it from: a program that already runs as the same account with a shell of its own, which can
//! read whatever that account can (the keychain too), as it can with any password manager.

mod channel;
mod scrub;
#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use zeroize::Zeroizing;

pub use channel::{Channel, ask};
pub use scrub::Scrubber;

/// The environment variable that names the channel, in ssh's environment only: `127.0.0.1:<port>/<token>`.
pub const ENV: &str = "DEVAGOTCHI_ASKPASS";

/// Whether `prompt` is ssh asking for a password (`user@host's password:`, keyboard-interactive's
/// `(user@host) Password:`): not a key's passphrase, a new password, or a yes/no question.
pub fn password_prompt(prompt: &str) -> bool {
    let words = prompt.to_ascii_lowercase();
    words.contains("password")
        && !words.contains("passphrase")
        && !words.contains("new password")
        && !words.contains("yes/no")
}

/// Whether `program` is `ssh` or `scp`, the programs that ask through `SSH_ASKPASS`.
pub fn signs_in(program: &OsStr) -> bool {
    Path::new(program)
        .file_stem()
        .and_then(OsStr::to_str)
        .is_some_and(|stem| stem.eq_ignore_ascii_case("ssh") || stem.eq_ignore_ascii_case("scp"))
}

/// Run `program` (ssh or scp) with `args`, signing in with `value` through `helper`, this
/// binary, as ssh's askpass; what it prints reaches this process's stdout and stderr with the value
/// taken out. Its exit code, or 255 when it was ended by a signal (ssh's own code for a failure).
pub fn run(
    helper: &Path,
    program: &OsStr,
    args: &[OsString],
    value: Zeroizing<String>,
) -> std::io::Result<i32> {
    if !signs_in(program) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "{} is not ssh or scp: a saved password is handed only to OpenSSH's own askpass",
                program.to_string_lossy()
            ),
        ));
    }
    let channel = Channel::open(value.clone(), 1)?;
    let mut child = Command::new(program)
        .args(args)
        .env("SSH_ASKPASS", helper)
        .env("SSH_ASKPASS_REQUIRE", "force")
        .env(ENV, channel.address())
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let out = child.stdout.take().map(|pipe| {
        let value = value.clone();
        std::thread::spawn(move || pass(pipe, std::io::stdout(), &value))
    });
    let err = child.stderr.take().map(|pipe| {
        let value = value.clone();
        std::thread::spawn(move || pass(pipe, std::io::stderr(), &value))
    });
    let status = child.wait()?;
    for copier in [out, err].into_iter().flatten() {
        copier
            .join()
            .map_err(|_| std::io::Error::other("a copy of ssh's output stopped"))??;
    }
    drop(channel);
    Ok(status.code().unwrap_or(255))
}

/// Copy `from` to `to`, `value` taken out, as it arrives.
fn pass(mut from: impl Read, mut to: impl Write, value: &str) -> std::io::Result<()> {
    let mut scrubber = Scrubber::new(value);
    let mut buffer = [0u8; 8192];
    loop {
        let read = from.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let clean = scrubber.push(&buffer[..read]);
        to.write_all(&clean)?;
        to.flush()?;
    }
    to.write_all(&scrubber.finish())?;
    to.flush()
}
