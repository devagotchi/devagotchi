//! A hub whose build has no macOS archive (release.yml `custom-hub-image` makes one when the
//! run's macOS builds never ran): the folder as `deploy/scripts/stage-downloads.sh` lays it down, with
//! `MISSING` naming the two Mac archives and the release page. A Mac that runs either line is
//! told plainly that this build has no Mac download and where to get one, before anything
//! downloads; `/dist` answers 404 with the same; a Mac already joined is not asked to update to
//! it (`Downloads::lacking`, the link's update gate: `machines/link/tests/updates.rs`). Linux and
//! Windows are served as ever.

use std::sync::Arc;

use axum::http::{StatusCode, header};
use sha2::{Digest, Sha256};

use crate::machines::downloads::{Downloads, MISSING, archive_for};
use crate::machines::join::{Shell, http::add_script, script};
use crate::ui::web::tests::*;

const RELEASES: &str = "https://github.com/devagotchi/devagotchi/releases/latest";
const CODE: &str = "dvg-0123456789abcdef0123456789abcdef";
const MAC_ARCHIVES: [&str; 2] = [
    "devagotchi-aarch64-apple-darwin.tar.xz",
    "devagotchi-x86_64-apple-darwin.tar.xz",
];

/// The builds of a run whose macOS builds never ran: the Linux and Windows archives, the three
/// installers, VERSION, and MISSING with the release page for each Mac archive.
fn staged_without_macos() -> (tempfile::TempDir, Downloads) {
    let dir = tempfile::tempdir().unwrap();
    let mut sums = String::new();
    for name in [
        "devagotchi-x86_64-unknown-linux-gnu.tar.xz",
        "devagotchi-aarch64-unknown-linux-gnu.tar.xz",
        "devagotchi-x86_64-pc-windows-msvc.zip",
        "devagotchi-aarch64-pc-windows-msvc.zip",
        "install-devagotchi.sh",
        "install-devagotchi-macos.sh",
        "install-devagotchi.ps1",
    ] {
        std::fs::write(dir.path().join(name), name.as_bytes()).unwrap();
        sums.push_str(&format!(
            "{}  {name}\n",
            hex::encode(Sha256::digest(name.as_bytes()))
        ));
    }
    std::fs::write(dir.path().join("SHA256SUMS"), sums).unwrap();
    std::fs::write(dir.path().join("VERSION"), "main-f7f77d7\n").unwrap();
    let missing: String = MAC_ARCHIVES
        .iter()
        .map(|name| format!("{name} {RELEASES}\n"))
        .collect();
    std::fs::write(dir.path().join(MISSING), missing).unwrap();
    let downloads = Downloads::open(dir.path()).unwrap();
    (dir, downloads)
}

/// The Mac's branch of a served shell script: from its `if` to the Linux `else`.
fn mac_branch(sh: &str) -> &str {
    sh.split("if [ \"$os\" = macos ]; then")
        .nth(1)
        .and_then(|rest| rest.split("\nelse\n").next())
        .unwrap()
}

#[test]
fn a_build_without_macos_says_what_it_lacks_and_where_to_get_it() {
    let (dir, downloads) = staged_without_macos();
    assert_eq!(downloads.missing().collect::<Vec<_>>(), MAC_ARCHIVES);
    assert_eq!(downloads.elsewhere(MAC_ARCHIVES[1]), Some(RELEASES));
    assert_eq!(
        downloads.elsewhere("devagotchi-x86_64-unknown-linux-gnu.tar.xz"),
        None
    );
    assert!(downloads.builds_for("linux") && downloads.builds_for("windows"));
    assert!(!downloads.builds_for("macos"));
    assert!(downloads.path(MISSING).is_none(), "MISSING is not served");
    // What the update gate is handed: a line per Mac platform, none for the others.
    let lacking = downloads.lacking();
    assert_eq!(
        lacking.keys().map(String::as_str).collect::<Vec<_>>(),
        ["macos-aarch64", "macos-x86_64"]
    );
    assert_eq!(
        lacking["macos-aarch64"],
        format!(
            "this hub's build main-f7f77d7 has no macos-aarch64 download; get one from {RELEASES}"
        )
    );
    for platform in [
        "linux-x86_64",
        "linux-aarch64",
        "windows-aarch64",
        "plan9-x86_64",
    ] {
        assert_eq!(downloads.lacks(platform), None, "{platform}");
    }
    assert_eq!(
        archive_for("macos-x86_64").as_deref(),
        Some(MAC_ARCHIVES[1])
    );
    assert_eq!(archive_for("macos-riscv64"), None);
    // Without MISSING, an archive the build lacks is still said, with no page.
    std::fs::remove_file(dir.path().join(MISSING)).unwrap();
    let bare = Downloads::open(dir.path()).unwrap();
    assert_eq!(bare.missing().count(), 0);
    assert_eq!(
        bare.lacks("macos-aarch64").as_deref(),
        Some("this hub's build main-f7f77d7 has no macos-aarch64 download")
    );
}

/// A MISSING line goes into a script as is: a page that is not plain https, a name that is not
/// servable, or a file the build has after all stops the hub at start.
#[test]
fn a_missing_line_that_could_not_be_written_safely_stops_the_hub_at_start() {
    let (dir, _) = staged_without_macos();
    for line in [
        "devagotchi-x86_64-apple-darwin.tar.xz https://evil.example/'; id #",
        "devagotchi-x86_64-apple-darwin.tar.xz http://plain.example/releases",
        "devagotchi-x86_64-apple-darwin.tar.xz",
        "../devagotchi-x86_64-apple-darwin.tar.xz https://example.com/r",
        "devagotchi-x86_64-unknown-linux-gnu.tar.xz https://example.com/r",
    ] {
        std::fs::write(dir.path().join(MISSING), format!("{line}\n")).unwrap();
        assert_eq!(
            Downloads::open(dir.path()).err().map(|e| e.code),
            Some("invalid_downloads".to_string()),
            "{line}"
        );
    }
}

/// Both lines a Mac runs (`/join/<code>`, `/add/<name>`) say it in the Mac's branch, with the
/// release page, before any download; Linux and Windows keep their checksums.
#[test]
fn a_build_without_macos_tells_a_mac_where_to_get_one() {
    let (_dir, downloads) = staged_without_macos();
    let hub = "https://app.devagotchi.com";
    let join = script(Shell::Sh, hub, "mac-1", "mac-1", CODE, &downloads).unwrap();
    let add = add_script(Shell::Sh, hub, Some("mac-1"), &downloads).unwrap();
    for sh in [&join, &add] {
        assert!(
            !sh.contains("@MACOS_RELEASES@") && !sh.contains("@SHA_"),
            "{sh}"
        );
        let mac = mac_branch(sh);
        for wanted in [
            "arm64) target=aarch64-apple-darwin; sum=''",
            "x86_64) target=x86_64-apple-darwin; sum=''",
            &format!("releases='{RELEASES}'"),
            "has no Mac download, so nothing was installed${releases:+; get one for your Mac from $releases}",
        ] {
            assert!(mac.contains(wanted), "{wanted} missing:\n{mac}");
        }
        assert!(sh.find("has no Mac download").unwrap() < sh.find("get \"$archive\"").unwrap());
        let linux = downloads
            .sha256("devagotchi-x86_64-unknown-linux-gnu.tar.xz")
            .unwrap();
        assert!(
            sh.contains(&format!(
                "x86_64|amd64) target=x86_64-unknown-linux-gnu; sum='{linux}'"
            )),
            "{sh}"
        );
    }
    let ps = script(Shell::PowerShell, hub, "pc-1", "pc-1", CODE, &downloads).unwrap();
    let windows = downloads
        .sha256("devagotchi-aarch64-pc-windows-msvc.zip")
        .unwrap();
    assert!(ps.contains(windows), "{ps}");
    // A build that has its Mac archive names no release page.
    let full = tempfile::tempdir().unwrap();
    let mut sums = String::new();
    for name in [
        "install-devagotchi.sh",
        "install-devagotchi-macos.sh",
        MAC_ARCHIVES[0],
    ] {
        std::fs::write(full.path().join(name), name).unwrap();
        sums.push_str(&format!(
            "{}  {name}\n",
            hex::encode(Sha256::digest(name.as_bytes()))
        ));
    }
    std::fs::write(full.path().join("SHA256SUMS"), sums).unwrap();
    std::fs::write(full.path().join("VERSION"), "v1\n").unwrap();
    let full = Downloads::open(full.path()).unwrap();
    let sh = script(Shell::Sh, hub, "mac-1", "mac-1", CODE, &full).unwrap();
    assert!(mac_branch(&sh).contains("releases=''"), "{sh}");
}

/// The scripts themselves, run as a Mac would (`uname` says Darwin, Apple silicon and Intel):
/// one plain line, exit 1, and nothing fetched.
#[cfg(unix)]
#[test]
fn a_mac_running_the_line_of_a_build_without_macos_is_told_plainly() {
    use std::os::unix::fs::PermissionsExt;
    let (_dir, downloads) = staged_without_macos();
    let hub = "https://app.devagotchi.com";
    for (machine, sh) in [
        (
            "arm64",
            script(Shell::Sh, hub, "mac-1", "mac-1", CODE, &downloads).unwrap(),
        ),
        (
            "x86_64",
            add_script(Shell::Sh, hub, Some("mac-1"), &downloads).unwrap(),
        ),
    ] {
        let bin = tempfile::tempdir().unwrap();
        let fetched = bin.path().join("fetched");
        let stub = |name: &str, body: String| {
            let path = bin.path().join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        stub(
            "uname",
            format!("case \"$1\" in -s) echo Darwin ;; -m) echo {machine} ;; *) echo mac ;; esac"),
        );
        stub("id", "echo 501".into());
        stub("sysctl", "echo 0".into());
        for tool in ["curl", "shasum", "tar"] {
            stub(tool, format!("echo {tool} >> '{}'", fetched.display()));
        }
        let out = std::process::Command::new("sh")
            .args(["-c", &sh])
            .env("PATH", format!("{}:/usr/bin:/bin", bin.path().display()))
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{machine}: {said}");
        assert!(
            said.contains(&format!(
                "this hub's build main-f7f77d7 has no Mac download, so nothing was installed; get one for your Mac from {RELEASES}"
            )),
            "{machine}: {said}"
        );
        assert_eq!(said.lines().count(), 1, "one plain line: {said}");
        assert!(!fetched.exists(), "{machine}: nothing was fetched");
    }
}

/// Through the router: the join script of a real code, and `/dist` for each Mac archive (404
/// with where to get it, so `curl -f` saves nothing). `/healthz`'s `downloads.missing` is read
/// from the real image by `tests/compose_join.py` (image.yml).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hub_whose_build_has_no_macos_says_so_at_join_and_dist() {
    let (_dir, downloads) = staged_without_macos();
    let w = or_skip!(world_with(Some(Arc::new(downloads))));
    let other = w.sign_in("tok-other").await;
    let page = w
        .http
        .post(format!("{}/machines/add", w.url))
        .header(header::COOKIE, &other)
        .header("sec-fetch-site", "same-origin")
        .form(&[("name", "mac-1")])
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let code = page
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .find(|word| word.starts_with("dvg-") && word.len() == 36)
        .unwrap_or_else(|| panic!("no code on the page:\n{page}"))
        .to_string();
    let joined = w.get(&format!("/join/{code}"), None).await;
    assert_eq!(joined.status(), StatusCode::OK);
    let sh = joined.text().await.unwrap();
    assert!(
        mac_branch(&sh).contains(&format!("releases='{RELEASES}'")),
        "{sh}"
    );
    for name in MAC_ARCHIVES {
        let answer = w.get(&format!("/dist/{name}"), None).await;
        assert_eq!(answer.status(), StatusCode::NOT_FOUND, "{name}");
        assert_eq!(
            answer.text().await.unwrap(),
            format!("this hub's build main-f7f77d7 has no {name}; get one from {RELEASES}\n")
        );
    }
    // A file no build lists or lacks is only "no such file".
    let unknown = w
        .get("/dist/devagotchi-riscv64-unknown-linux-gnu.tar.xz", None)
        .await;
    assert_eq!(unknown.status(), StatusCode::NOT_FOUND);
    assert_eq!(unknown.text().await.unwrap(), "no such file\n");
    let linux = w
        .get("/dist/devagotchi-x86_64-unknown-linux-gnu.tar.xz", None)
        .await;
    assert_eq!(linux.status(), StatusCode::OK);
}
