//! `devagotchi secret`, driven as a person and the setup run drive it, against this computer's own
//! keychain (Windows Credential Manager here, the macOS keychain, a Linux desktop's Secret
//! Service, or the key file where a system has none): a value piped in is saved and listed by its
//! Vaultix-shaped reference only, written nowhere in the clear, and handed to a stand-in ssh
//! through the askpass helper, once, and taken out of what it prints; the key goes with the last
//! secret.

use std::path::Path;
use std::process::{Command, Output, Stdio};

const VALUE: &str = "Tr0ub4dor-and-3-horses";
const VM140: &str = "vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD";

fn devagotchi(state: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_devagotchi"));
    command
        .env("DEVAGOTCHI_STATE_DIR", state)
        .env_remove("DEVAGOTCHI_ASKPASS");
    command
}

fn run(state: &Path, args: &[&str], stdin: Option<&str>) -> Output {
    let mut command = devagotchi(state);
    command
        .args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    if let Some(text) = stdin {
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// Every byte of every file under `dir`, searched for `needle`.
fn anywhere(dir: &Path, needle: &str) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let path = entry.path();
            if path.is_dir() {
                anywhere(&path, needle)
            } else {
                let bytes = std::fs::read(&path).unwrap_or_default();
                bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
            }
        })
}

/// The two that use this computer's keychain run one after the other: Credential Manager was
/// seen to lose a credential written beside many others at once (1 in 480 with eight processes
/// writing; `services/security/vault/src/key/os.rs`), and a test must say what the code does, not that.
#[test]
fn a_secret_is_saved_by_reference_used_by_ssh_once_and_forgotten() {
    a_value_piped_in_is_saved_listed_by_name_and_its_key_goes_with_the_last_one();
    the_password_reaches_ssh_through_its_askpass_once_and_never_its_output();
}

fn a_value_piped_in_is_saved_listed_by_name_and_its_key_goes_with_the_last_one() {
    let state = tempfile::tempdir().unwrap();
    let saved = run(
        state.path(),
        &[
            "secret",
            "set",
            "VM140_SSH_PASSWORD",
            "--for",
            "servers/vm140",
        ],
        Some(&format!("{VALUE}\n")),
    );
    assert!(saved.status.success(), "{}", text(&saved));
    let said = text(&saved);
    assert!(said.contains(&format!("Saved {VM140}.")), "{said}");
    assert!(
        said.contains("its key kept by") || said.contains("no keychain"),
        "{said}"
    );
    if cfg!(windows) {
        assert!(said.contains("Windows Credential Manager"), "{said}");
    }
    let vault = state.path().join(".userdata").join("secrets");
    assert!(
        vault
            .join("local")
            .join("setup")
            .join("servers")
            .join("vm140")
            .join("VM140_SSH_PASSWORD.sealed")
            .is_file(),
        "kept at the reference's own words"
    );
    assert!(
        !anywhere(state.path(), VALUE),
        "the value is written nowhere in the clear"
    );

    for args in [&["secret", "list"][..], &["secret", "list", "--json"][..]] {
        let listed = run(state.path(), args, None);
        assert!(listed.status.success(), "{}", text(&listed));
        let said = text(&listed);
        assert!(said.contains(VM140), "{said}");
        assert!(!said.contains(VALUE), "a list never shows a value: {said}");
    }
    let json: serde_json::Value =
        serde_json::from_slice(&run(state.path(), &["secret", "list", "--json"], None).stdout)
            .unwrap();
    assert_eq!(json["secrets"][0]["reference"], VM140);
    assert_eq!(json["secrets"][0]["name"], "VM140_SSH_PASSWORD");
    assert!(json["secrets"][0]["saved_at"].as_u64().unwrap() > 0);

    // What a name and a folder must be, and the value never as an argument.
    for (args, code) in [
        (&["secret", "set", "vm140_password"][..], 65),
        (
            &["secret", "set", "OK_NAME", "--for", "Servers/VM140"][..],
            65,
        ),
        (&["secret", "set", "OK_NAME", "the-value"][..], 64),
        (&["secret", "set", "vaultix://local#OK_NAME"][..], 65),
        (&["secret", "remove", "NOT_KEPT"][..], 65),
    ] {
        let out = run(state.path(), args, Some("x\n"));
        assert_eq!(out.status.code(), Some(code), "{args:?}: {}", text(&out));
    }
    // The same name in a second place: a name alone no longer says which.
    let second = "vaultix://local/ci#VM140_SSH_PASSWORD";
    let saved = run(
        state.path(),
        &["secret", "set", second],
        Some("other-value\n"),
    );
    assert!(saved.status.success(), "{}", text(&saved));
    let which = run(
        state.path(),
        &["secret", "remove", "VM140_SSH_PASSWORD"],
        None,
    );
    assert_eq!(which.status.code(), Some(65), "{}", text(&which));
    assert!(
        text(&which).contains(second) && text(&which).contains(VM140),
        "{}",
        text(&which)
    );
    let removed = run(state.path(), &["secret", "remove", second], None);
    assert!(removed.status.success(), "{}", text(&removed));

    let meta: serde_json::Value =
        serde_json::from_slice(&std::fs::read(vault.join("vault.json")).unwrap()).unwrap();
    // Windows: the key is one generic credential of Credential Manager, kept on this computer.
    let held = |target: &str| {
        let listed = Command::new("cmdkey")
            .arg(format!("/list:{target}"))
            .output()
            .unwrap();
        String::from_utf8_lossy(&listed.stdout).contains("Target:")
    };
    let target = format!("devagotchi-vault/{}", meta["id"].as_str().unwrap());
    if cfg!(windows) {
        assert_eq!(meta["key"], "keychain");
        assert!(held(&target), "Credential Manager holds {target}");
    }
    let removed = run(
        state.path(),
        &["secret", "remove", "VM140_SSH_PASSWORD"],
        None,
    );
    assert!(
        removed.status.success(),
        "the one left, by its name: {}",
        text(&removed)
    );
    assert!(
        !vault.join("vault.json").exists(),
        "the empty store keeps nothing"
    );
    if cfg!(windows) {
        assert!(
            !held(&target),
            "Credential Manager no longer holds {target}"
        );
    }
}

/// A stand-in for ssh: asks the askpass helper twice, as ssh would for a password, and prints what
/// it was told; exits 7.
fn stand_in_ssh(dir: &Path) -> std::path::PathBuf {
    if cfg!(windows) {
        let path = dir.join("ssh.cmd");
        let script = [
            "@echo off",
            "for /f \"delims=\" %%p in ('call \"%SSH_ASKPASS%\" \"pat@vm140 password:\"') do set GOT=%%p",
            "echo got=%GOT%",
            "call \"%SSH_ASKPASS%\" \"pat@vm140 password:\" >nul 2>nul && echo second=answered || echo second=refused",
            "if \"%SSH_ASKPASS_REQUIRE%\"==\"force\" echo require=force",
            "exit /b 7",
        ]
        .join("\r\n");
        std::fs::write(&path, script).unwrap();
        path
    } else {
        let path = dir.join("ssh");
        let script = [
            "#!/bin/sh",
            "got=$(\"$SSH_ASKPASS\" \"pat@vm140's password: \")",
            "echo \"got=$got\"",
            "\"$SSH_ASKPASS\" \"pat@vm140's password: \" >/dev/null 2>&1 && echo second=answered || echo second=refused",
            "[ \"$SSH_ASKPASS_REQUIRE\" = force ] && echo require=force",
            "case \"$DEVAGOTCHI_ASKPASS\" in *\"$got\"*) echo env=holds-it ;; *) echo env=clean ;; esac",
            "exit 7",
        ]
        .join("\n");
        std::fs::write(&path, script + "\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        path
    }
}

fn the_password_reaches_ssh_through_its_askpass_once_and_never_its_output() {
    let state = tempfile::tempdir().unwrap();
    let saved = run(
        state.path(),
        &[
            "secret",
            "set",
            "VM140_SSH_PASSWORD",
            "--for",
            "servers/vm140",
            "--stdin",
        ],
        Some(VALUE),
    );
    assert!(saved.status.success(), "{}", text(&saved));
    let bin = tempfile::tempdir().unwrap();
    let ssh = stand_in_ssh(bin.path());
    let ssh = ssh.to_str().unwrap();
    let out = run(
        state.path(),
        &[
            "secret",
            "ssh",
            "VM140_SSH_PASSWORD",
            "--",
            ssh,
            "pat@vm140",
            "true",
        ],
        None,
    );
    let said = text(&out);
    assert_eq!(out.status.code(), Some(7), "ssh's own exit code: {said}");
    assert!(
        said.contains("got=[removed]"),
        "ssh got the value, and its output shows none: {said}"
    );
    assert!(!said.contains(VALUE), "{said}");
    assert!(said.contains("second=refused"), "one answer only: {said}");
    assert!(said.contains("require=force"), "{said}");
    if !cfg!(windows) {
        assert!(
            said.contains("env=clean"),
            "the environment names a channel, not the value: {said}"
        );
    }

    // Only ssh or scp, and only a name the vault holds.
    let other = run(
        state.path(),
        &[
            "secret",
            "ssh",
            "VM140_SSH_PASSWORD",
            "--",
            "sh",
            "-c",
            "true",
        ],
        None,
    );
    assert_eq!(other.status.code(), Some(64), "{}", text(&other));
    let missing = run(
        state.path(),
        &["secret", "ssh", "NOT_KEPT", "--", ssh, "x"],
        None,
    );
    assert_eq!(missing.status.code(), Some(65), "{}", text(&missing));
    assert!(
        text(&missing).contains("devagotchi secret set vaultix://local/setup#NOT_KEPT"),
        "{}",
        text(&missing)
    );
    let by_reference = run(
        state.path(),
        &["secret", "ssh", VM140, "--", ssh, "pat@vm140", "true"],
        None,
    );
    assert!(
        text(&by_reference).contains("got=[removed]"),
        "by its reference: {}",
        text(&by_reference)
    );

    // The helper alone, with no channel of its own: nothing.
    let mut alone = devagotchi(state.path());
    let alone = alone
        .env(
            "DEVAGOTCHI_ASKPASS",
            format!("127.0.0.1:9/{}", "0".repeat(64)),
        )
        .arg("pat@vm140's password: ")
        .output()
        .unwrap();
    assert_eq!(alone.status.code(), Some(1));
    assert!(alone.stdout.is_empty(), "{}", text(&alone));

    let removed = run(
        state.path(),
        &["secret", "remove", "VM140_SSH_PASSWORD"],
        None,
    );
    assert!(removed.status.success(), "{}", text(&removed));
}

#[test]
fn an_ssh_key_is_made_when_there_is_none_and_kept_when_there_is() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join(".ssh").join("id_ed25519");
    let file = file.to_str().unwrap();
    let first = run(home.path(), &["secret", "ssh-key", "--file", file], None);
    assert!(first.status.success(), "{}", text(&first));
    let said = String::from_utf8_lossy(&first.stdout).into_owned();
    assert!(said.contains("ssh_key=made"), "{said}");
    let line = said
        .lines()
        .find_map(|l| l.strip_prefix("ssh_public_key="))
        .unwrap()
        .to_string();
    assert!(line.starts_with("ssh-ed25519 "), "{line}");
    let again = run(home.path(), &["secret", "ssh-key", "--file", file], None);
    let said = String::from_utf8_lossy(&again.stdout).into_owned();
    assert!(said.contains("ssh_key=kept"), "{said}");
    assert!(said.contains(&format!("ssh_public_key={line}")), "{said}");
    assert!(!said.contains("PRIVATE KEY"));
}
