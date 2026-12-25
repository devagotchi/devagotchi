use sha2::{Digest, Sha256};

use super::*;

const CODE: &str = "dvg-0123456789abcdef0123456789abcdef";

/// Whether a placeholder is left (`"$@"` in the shell script is not one).
fn unfilled(text: &str) -> bool {
    [
        "@HUB@",
        "@PROTO@",
        "@DEVICE@",
        "@NAME@",
        "@VERSION@",
        "@CODE@",
        "@SHA_",
        "@MACOS_RELEASES@",
    ]
    .iter()
    .any(|placeholder| text.contains(placeholder))
}

fn downloads(files: &[&str]) -> (tempfile::TempDir, Downloads) {
    let dir = tempfile::tempdir().unwrap();
    let mut sums = String::new();
    for name in files {
        std::fs::write(dir.path().join(name), name.as_bytes()).unwrap();
        sums.push_str(&format!(
            "{}  {name}\n",
            hex::encode(Sha256::digest(name.as_bytes()))
        ));
    }
    std::fs::write(dir.path().join("SHA256SUMS"), sums).unwrap();
    std::fs::write(dir.path().join("VERSION"), "main-9842d39\n").unwrap();
    let downloads = Downloads::open(dir.path()).unwrap();
    (dir, downloads)
}

#[test]
fn a_script_carries_the_name_the_version_every_checksum_and_the_code() {
    let (_dir, downloads) = downloads(&[
        "install-devagotchi.sh",
        "install-devagotchi.ps1",
        "devagotchi-x86_64-unknown-linux-gnu.tar.xz",
        "devagotchi-x86_64-pc-windows-msvc.zip",
    ]);
    // On a hosted hub the machine joins under its stored name (tenant tag first) and the
    // person is told the name `machines` shows them.
    let sh = script(
        Shell::Sh,
        "https://app.devagotchi.com/",
        "t0123456789ab-web-1",
        "web-1",
        CODE,
        &downloads,
    )
    .unwrap();
    assert!(!unfilled(&sh), "every placeholder is filled:\n{sh}");
    let done = sh.lines().find(|line| line.contains("done:")).unwrap();
    assert!(
        done.contains("web-1 is connected to $hub and starts with the computer. Tell your AI to use \\\"web-1\\\"."),
        "{done}"
    );
    assert!(
        !done.contains("t0123456789ab"),
        "the tag is not the person's word: {done}"
    );
    for wanted in [
        "hub='https://app.devagotchi.com'",
        "device='t0123456789ab-web-1'",
        "version='main-9842d39'",
        "--proto '=https'",
        &format!("printf '%s\\n' '{CODE}' | \"$runner\""),
        "installer=install-devagotchi.sh; installer_sum='",
        downloads
            .sha256("devagotchi-x86_64-unknown-linux-gnu.tar.xz")
            .unwrap(),
        downloads.sha256("install-devagotchi.sh").unwrap(),
    ] {
        assert!(sh.contains(wanted), "{wanted} missing:\n{sh}");
    }
    // No aarch64 build here, nor any Mac's: the script says so on such a machine instead of
    // guessing.
    assert!(sh.contains("target=aarch64-unknown-linux-gnu; sum=''"));
    assert!(sh.contains("target=aarch64-apple-darwin; sum=''"));
    assert!(sh.contains("installer=install-devagotchi-macos.sh; installer_sum=''"));
    // The code reaches the installer on stdin only, never as an argument.
    assert_eq!(sh.matches(CODE).count(), 1);
    let ps = script(
        Shell::PowerShell,
        "https://app.devagotchi.com",
        "t0123456789ab-web-1",
        "web-1",
        CODE,
        &downloads,
    )
    .unwrap();
    assert!(!unfilled(&ps), "every placeholder is filled:\n{ps}");
    let done = ps.lines().find(|line| line.contains("done:")).unwrap();
    assert!(done.contains("web-1 is connected to $hub and starts with the computer. Tell your AI to use `\"web-1`\"."), "{done}");
    assert!(!done.contains("t0123456789ab"), "{done}");
    assert!(
        ps.contains("$device = 't0123456789ab-web-1'"),
        "--device keeps the stored name"
    );
    assert!(ps.contains(&format!("$env:DEVAGOTCHI_ENROLL_CODE = '{CODE}'")));
    assert!(ps.contains(downloads.sha256("install-devagotchi.ps1").unwrap()));
    assert!(
        !ps.contains("-EnrollCode"),
        "the code never goes on a command line"
    );
    // No machine- or person-specific path (.ai/machines/patterns/link.md rule 11): the person's own
    // choice, else their local app data.
    assert!(!ps.contains("localdev") && !ps.contains("D:\\"), "{ps}");
    assert!(ps.contains("$env:DEVAGOTCHI_ROOT") && ps.contains("$env:LOCALAPPDATA"));
}

#[test]
fn nothing_unsafe_is_ever_written_into_a_script() {
    let (_dir, downloads) = downloads(&["install-devagotchi.sh"]);
    let hub = "https://app.devagotchi.com";
    for (hub, device, code) in [
        ("https://evil.example/'; rm -rf / #", "lab", CODE),
        ("ftp://hub.example", "lab", CODE),
        (hub, "Plat'inum", CODE),
        (hub, "lab", "dvg-0123456789ABCDEF0123456789abcdef"),
        (hub, "lab", "dvg-'$(id)'"),
    ] {
        assert!(
            script(Shell::Sh, hub, device, "lab", code, &downloads).is_none(),
            "{hub} {device} {code}"
        );
    }
    assert!(script(Shell::Sh, hub, "lab", "la'b", CODE, &downloads).is_none());
    // A hub without the PowerShell installer writes no PowerShell script.
    assert!(script(Shell::PowerShell, hub, "lab", "lab", CODE, &downloads).is_none());
    assert!(valid_code(CODE) && !valid_code("dvg-") && !valid_code(&format!("{CODE}0")));
}

#[cfg(unix)]
#[test]
fn the_shell_script_parses_and_refuses_a_machine_it_cannot_serve() {
    let (_dir, downloads) = downloads(&["install-devagotchi.sh"]);
    let sh = script(
        Shell::Sh,
        "http://127.0.0.1:9",
        "lab",
        "lab",
        CODE,
        &downloads,
    )
    .unwrap();
    assert!(sh.contains("--proto '=http'"));
    let checked = std::process::Command::new("sh")
        .args(["-n", "-c", &sh])
        .status()
        .unwrap();
    assert!(checked.success(), "sh -n rejects the script");
    // With no build for this machine here it stops before downloading anything, and says
    // so; as any user, root or not.
    let out = std::process::Command::new("sh")
        .args(["-c", &sh])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(
        said.contains("devagotchi join:") && !said.contains(CODE),
        "{said}"
    );
    let refused = refusal(Shell::Sh, "https://app.devagotchi.com");
    let out = std::process::Command::new("sh")
        .args(["-c", &refused])
        .output()
        .unwrap();
    assert!(
        !out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Add a machine")
    );
}

#[test]
fn the_code_line_installs_for_its_user_without_root_and_for_a_server_with_it() {
    let (_dir, downloads) = downloads(&["install-devagotchi.sh"]);
    let sh = script(
        Shell::Sh,
        "https://app.devagotchi.com",
        "lab",
        "lab",
        CODE,
        &downloads,
    )
    .unwrap();
    assert!(!sh.contains("run it as root"), "{sh}");
    assert!(sh.contains("if [ \"$(id -u)\" = 0 ]; then scope=system; else scope=user; fi"));
    assert!(sh.contains("--scope \"$scope\""));
    assert!(
        !sh.contains("systemctl"),
        "a machine with no systemd user manager still installs"
    );
    let hub = "https://hub.example";
    assert_eq!(
        crate::clients::mcp::join_line(hub, "linux", CODE),
        format!("curl -fsSL {hub}/join/{CODE} | sh")
    );
    assert_eq!(
        crate::clients::mcp::join_line(hub, "server", CODE),
        format!("curl -fsSL {hub}/join/{CODE} | sudo sh")
    );
}

#[test]
fn an_add_script_carries_the_name_and_every_checksum_but_no_code() {
    let (_dir, downloads) = downloads(&[
        "install-devagotchi.sh",
        "install-devagotchi.ps1",
        "devagotchi-x86_64-unknown-linux-gnu.tar.xz",
        "devagotchi-x86_64-pc-windows-msvc.zip",
    ]);
    let hub = "https://app.devagotchi.com/";
    let sh = http::add_script(Shell::Sh, hub, Some("web-1"), &downloads).unwrap();
    assert!(!unfilled(&sh), "every placeholder is filled:\n{sh}");
    for wanted in [
        "hub='https://app.devagotchi.com'",
        "name='web-1'",
        "version='main-9842d39'",
        "--proto '=https'",
        "--scope user",
        "--connect",
        "</dev/null",
        downloads
            .sha256("devagotchi-x86_64-unknown-linux-gnu.tar.xz")
            .unwrap(),
        downloads.sha256("install-devagotchi.sh").unwrap(),
    ] {
        assert!(sh.contains(wanted), "{wanted} missing:\n{sh}");
    }
    // No secret and no root: the person's approval lets it in.
    assert!(!sh.contains("dvg-") && !sh.contains("sudo sh") && !sh.contains("--enroll"));
    let ps = http::add_script(Shell::PowerShell, hub, Some("web-1"), &downloads).unwrap();
    assert!(!unfilled(&ps), "every placeholder is filled:\n{ps}");
    assert!(ps.contains("$name = 'web-1'") && ps.contains("-Connect") && ps.contains("-Autostart"));
    assert!(ps.contains(downloads.sha256("install-devagotchi.ps1").unwrap()));
    assert!(!ps.contains("DEVAGOTCHI_ENROLL_CODE") && !ps.contains("dvg-"));
    assert!(
        ps.contains("$env:LOCALAPPDATA") && !ps.contains("D:\\"),
        "{ps}"
    );
    // Without a name, the machine's own name.
    let unnamed = http::add_script(Shell::Sh, hub, None, &downloads).unwrap();
    assert!(unnamed.contains("name=''") && unnamed.contains("uname -n"));
    let unnamed = http::add_script(Shell::PowerShell, hub, None, &downloads).unwrap();
    assert!(unnamed.contains("$name = ''") && unnamed.contains("$env:COMPUTERNAME"));
    // Nothing unsafe is written in.
    assert!(http::add_script(Shell::Sh, hub, Some("We'b"), &downloads).is_none());
    assert!(
        http::add_script(Shell::Sh, "https://evil.example/'; id #", None, &downloads).is_none()
    );
    assert_eq!(
        http::add_line("https://hub.example/", "linux", "web-1"),
        "curl -fsSL https://hub.example/add/web-1 | sh"
    );
    assert_eq!(
        http::add_line("https://hub.example", "windows", "web-1"),
        "irm https://hub.example/add/web-1.ps1 | iex"
    );
}

#[cfg(unix)]
#[test]
fn the_add_script_parses_needs_no_root_and_names_the_machine_after_its_host() {
    let (_dir, downloads) = downloads(&["install-devagotchi.sh"]);
    for name in [Some("lab"), None] {
        let sh = http::add_script(Shell::Sh, "http://127.0.0.1:9", name, &downloads).unwrap();
        let checked = std::process::Command::new("sh")
            .args(["-n", "-c", &sh])
            .status()
            .unwrap();
        assert!(checked.success(), "sh -n rejects the script");
        // No build for this machine here, or the hub out of reach: it stops before
        // installing anything, says why, and never asks for root.
        let out = std::process::Command::new("sh")
            .args(["-c", &sh])
            .output()
            .unwrap();
        assert!(!out.status.success());
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(
            said.contains("devagotchi:") && !said.contains("root"),
            "{said}"
        );
    }
    // The host name, as a machine name: what the script computes.
    let derive = "name='My_Box.example.com'; name=${name%%.*}; name=$(printf '%s' \"$name\" | tr '[:upper:]' '[:lower:]' | tr -c 'a-z0-9-' '-' | sed 's/^-*//' | cut -c1-40 | sed 's/-*$//'); printf '%s' \"$name\"";
    let out = std::process::Command::new("sh")
        .args(["-c", derive])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "my-box");
}

/// The macOS branch of both scripts: the Mac's own installer and archives, checked with the
/// `shasum` stock macOS has (it has no `sha256sum` or `xz`), run with `sh` for the user, never
/// as root.
#[test]
fn a_mac_gets_its_own_installer_and_archive_checked_with_shasum() {
    let (_dir, downloads) = downloads(&[
        "install-devagotchi.sh",
        "install-devagotchi-macos.sh",
        "devagotchi-x86_64-unknown-linux-gnu.tar.xz",
        "devagotchi-aarch64-apple-darwin.tar.xz",
        "devagotchi-x86_64-apple-darwin.tar.xz",
    ]);
    let hub = "https://app.devagotchi.com";
    let join = script(Shell::Sh, hub, "mac-1", "mac-1", CODE, &downloads).unwrap();
    let add = http::add_script(Shell::Sh, hub, Some("mac-1"), &downloads).unwrap();
    for sh in [&join, &add] {
        assert!(!unfilled(sh), "every placeholder is filled:\n{sh}");
        for wanted in [
            "Darwin) os=macos ;;",
            "need curl shasum tar\n",
            "shasum -a 256 \"$1\"",
            "sysctl -n sysctl.proc_translated",
            "runner='sh'",
            &format!(
                "installer=install-devagotchi-macos.sh; installer_sum='{}'",
                downloads.sha256("install-devagotchi-macos.sh").unwrap()
            ),
            &format!(
                "arm64) target=aarch64-apple-darwin; sum='{}'",
                downloads
                    .sha256("devagotchi-aarch64-apple-darwin.tar.xz")
                    .unwrap()
            ),
            &format!(
                "x86_64) target=x86_64-apple-darwin; sum='{}'",
                downloads
                    .sha256("devagotchi-x86_64-apple-darwin.tar.xz")
                    .unwrap()
            ),
            // Linux keeps its own: sha256sum, xz and bash.
            "need curl sha256sum tar xz bash\n",
            "runner='bash'",
            "\"$runner\" \"$work/$installer\" --scope",
        ] {
            assert!(sh.contains(wanted), "{wanted} missing:\n{sh}");
        }
        // The Mac's branch needs no xz: macOS's tar unpacks .xz itself.
        let mac = sh
            .split("if [ \"$os\" = macos ]; then")
            .nth(1)
            .and_then(|rest| rest.split("\nelse\n").next())
            .unwrap();
        let needs: Vec<&str> = mac
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("need "))
            .collect();
        assert_eq!(needs, ["need curl shasum tar"], "{mac}");
        assert!(
            !mac.contains("sha256sum") && !mac.contains("runner='bash'"),
            "{mac}"
        );
    }
    // The code line on a Mac refuses root (a Mac has no dedicated account; its LaunchAgents
    // are the user's) and installs for the user; the code still goes in once, on stdin.
    assert!(join.contains("on a Mac, run the same line without sudo"));
    assert!(join.contains("scope=user\n"));
    assert_eq!(join.matches(CODE).count(), 1);
    assert!(add.contains("--connect") && !add.contains("dvg-"));
    // One line for Linux and macOS, from machine_add and the pages alike.
    assert_eq!(
        http::add_line(hub, "macos", "mac-1"),
        http::add_line(hub, "linux", "mac-1")
    );
    assert_eq!(
        crate::clients::mcp::join_line(hub, "macos", CODE),
        format!("curl -fsSL {hub}/join/{CODE} | sh")
    );
}

/// The installer the Mac's branch runs takes what the scripts hand it:
/// deploy/macos/install-devagotchi.sh accepts `--scope user` and the rest, refuses root, and
/// is POSIX sh with LF line ends (macOS ships bash 3.2; a CR breaks sh).
#[test]
fn the_mac_installer_takes_what_the_scripts_hand_it() {
    let installer = include_str!("../../../../../deploy/macos/install-devagotchi.sh");
    for option in [
        "--scope)",
        "--version)",
        "--artifact-dir)",
        "--hub)",
        "--device)",
        "--connect)",
        "--enroll)",
        "--exec-policy)",
    ] {
        assert!(installer.contains(option), "{option}");
    }
    assert!(installer.contains("run it without sudo"));
    assert!(installer.contains("launchctl bootstrap"));
    assert!(installer.contains("shasum -a 256"));
    assert!(installer.starts_with("#!/bin/sh\n") && !installer.contains('\r'));
}
