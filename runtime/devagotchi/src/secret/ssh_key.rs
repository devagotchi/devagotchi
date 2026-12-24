//! `devagotchi secret ssh-key [--file PATH]`: the person's own SSH key, for the setup run to install
//! on their server once it signed in with their password (`deploy/setup.json`, step `ssh_key`). A
//! key that is there is kept as it is; with none, an Ed25519 key is made where SSH looks for one
//! by itself (`~/.ssh/id_ed25519`), so `ssh user@server` works from their own terminal after
//! password logins are turned off. It prints `ssh_key=` (made or kept), `ssh_key_file=` and
//! `ssh_public_key=` (the public line, no secret), one per line.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use crate::paths;

fn failed(why: &str) -> ExitCode {
    eprintln!("devagotchi secret ssh-key: {why}");
    ExitCode::from(1)
}

pub fn cli(words: &[String]) -> ExitCode {
    let file = match words {
        [] => match paths::home() {
            Some(home) => home.join(".ssh").join("id_ed25519"),
            None => return failed("no home directory in the environment; pass --file PATH"),
        },
        [flag, path] if flag == "--file" => PathBuf::from(path),
        _ => return super::usage("ssh-key takes only --file PATH"),
    };
    let public = public_of(&file);
    let made = if file.exists() {
        false
    } else {
        if let Some(dir) = file.parent()
            && let Err(error) = private_dir(dir)
        {
            return failed(&format!("{} could not be made: {error}", dir.display()));
        }
        // No passphrase: the setup signs in with it unattended, as an agent's key does; it is
        // yours, in your own folder, and only you may read it.
        let made = Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "devagotchi", "-f"])
            .arg(&file)
            .stdin(Stdio::null())
            .output();
        match made {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                return failed(&format!(
                    "ssh-keygen could not make the key: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ));
            }
            Err(error) => {
                return failed(&format!(
                    "ssh-keygen could not be run ({error}): install OpenSSH's client here"
                ));
            }
        }
        true
    };
    let line = match std::fs::read_to_string(&public) {
        Ok(line) => line.trim().to_string(),
        Err(_) => match derive_public(&file) {
            Ok(line) => line,
            Err(why) => return failed(&why),
        },
    };
    if line.is_empty() || line.contains("PRIVATE KEY") || line.lines().count() != 1 {
        return failed(&format!("{} is not one public key line", public.display()));
    }
    println!("ssh_key={}", if made { "made" } else { "kept" });
    println!("ssh_key_file={}", file.display());
    println!("ssh_public_key={line}");
    ExitCode::SUCCESS
}

/// `<key>.pub`.
fn public_of(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(".pub");
    PathBuf::from(name)
}

/// The public line of a key whose `.pub` is missing, from the key itself (`ssh-keygen -y`).
fn derive_public(file: &Path) -> Result<String, String> {
    let out = Command::new("ssh-keygen")
        .arg("-y")
        .arg("-f")
        .arg(file)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("ssh-keygen could not be run: {error}"))?;
    if !out.status.success() {
        return Err(format!(
            "{} has no .pub beside it, and ssh-keygen could not read its public half (a key with a passphrase needs ssh-agent): {}",
            file.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn private_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir_all(dir)
    }
}
