//! The builds this hub hands to machines that join it (increment 29b): a directory laid
//! down at deploy from the GitHub build the hub itself runs, holding `VERSION` (one line),
//! `SHA256SUMS` (`<hex>  <file>` per line) and the files it lists. At start every listed
//! file is hashed and must match, so the hub never serves a byte its own list does not
//! vouch for; only listed names are served (`/dist/<file>`). `/join/<code>` writes those
//! sums into the script it serves, and the script checks each download against them.
//!
//! The hub image carries the Linux, macOS and Windows builds of its own commit in [`BUILT_IN`]
//! (increment 71), so a hub from the image hands out builds with nothing configured;
//! `downloads` in the config, or [`DOWNLOADS_ENV`] over it, names another directory.
//!
//! An image whose run had no macOS build (GitHub's macOS runners sometimes never start, and the
//! image does not wait on them: release.yml `custom-hub-image`) carries no Mac archive, and its
//! [`MISSING`] file says so: `<file> <release page>` per archive the build lacks. A Mac that
//! joins is then told that this build has no Mac download and where to get one, and a Mac
//! already joined is not asked to update to it ([`Downloads::lacking`]).

use std::{
    collections::BTreeMap,
    io::Read,
    path::{Path, PathBuf},
};

use devagotchi_contracts::{
    BridgeError, BridgeResult, PLATFORM_ARCHES, PLATFORM_OSES, valid_build_name,
};
use sha2::{Digest, Sha256};

/// The file in a downloads directory that names each archive this build lacks and where to get
/// one (`deploy/scripts/stage-downloads.sh`). Optional: a directory without it lacks nothing it says.
pub const MISSING: &str = "MISSING";

/// Where the hub image keeps the builds of its own commit (`deploy/compose/Dockerfile`).
/// Used when neither the config nor the environment names a directory and this one holds
/// a `SHA256SUMS`; anywhere else it does not exist, and nothing changes.
pub const BUILT_IN: &str = "/usr/share/devagotchi/downloads";

/// The environment variable that names the downloads directory over the config's.
pub const DOWNLOADS_ENV: &str = "DEVAGOTCHI_HUB_DOWNLOADS";

/// The directory this hub hands builds out of: the environment's, else the config's, else
/// `built_in` when it holds a `SHA256SUMS` (a hub from the image), else none.
pub fn choose(
    configured: Option<String>,
    from_env: Option<String>,
    built_in: Option<&Path>,
) -> Option<String> {
    from_env
        .map(|dir| dir.trim().to_string())
        .filter(|dir| !dir.is_empty())
        .or(configured)
        .or_else(|| {
            built_in
                .filter(|dir| dir.join("SHA256SUMS").is_file())
                .map(|dir| dir.display().to_string())
        })
}

/// [`BUILT_IN`] where the image runs (Linux); elsewhere there is none.
pub fn built_in() -> Option<&'static Path> {
    cfg!(unix).then(|| Path::new(BUILT_IN))
}

pub struct Downloads {
    dir: PathBuf,
    pub version: String,
    sums: BTreeMap<String, String>,
    /// Each archive this build lacks, with the page to get one ([`MISSING`]).
    missing: BTreeMap<String, String>,
}

/// A page safe to put in single quotes in a script: https, then nothing but the characters
/// of a plain URL path (`deploy/scripts/stage-downloads.sh` holds it to the same rule).
fn plain_page(url: &str) -> bool {
    url.strip_prefix("https://").is_some_and(|rest| {
        !rest.is_empty()
            && rest.len() <= 192
            && rest.bytes().all(|b| {
                b.is_ascii_alphanumeric() || matches!(b, b'.' | b':' | b'/' | b'_' | b'~' | b'-')
            })
    })
}

/// The archive a machine on `platform` (its hello's `<os>-<arch>`, `machine_platform`) installs.
pub fn archive_for(platform: &str) -> Option<String> {
    let (os, arch) = platform.split_once('-')?;
    if !PLATFORM_ARCHES.contains(&arch) {
        return None;
    }
    match os {
        "linux" => Some(format!("devagotchi-{arch}-unknown-linux-gnu.tar.xz")),
        "macos" => Some(format!("devagotchi-{arch}-apple-darwin.tar.xz")),
        "windows" => Some(format!("devagotchi-{arch}-pc-windows-msvc.zip")),
        _ => None,
    }
}

fn invalid(dir: &Path, why: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("invalid_downloads", format!("{}: {why}", dir.display()))
}

/// A file name the hub will serve: no paths, no hidden files, nothing odd.
pub fn servable(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

fn file_sha256(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

impl Downloads {
    /// The builds in `dir` for `hub serve`, each step said in its log: what it hands out, what
    /// the build lacks, or why `/join` is off when the directory does not check out.
    pub fn load(dir: Option<&str>) -> Option<Self> {
        let dir = dir?;
        match Self::open(Path::new(dir)) {
            Ok(downloads) => {
                tracing::info!(
                    target: "hub",
                    announce = true,
                    "devagotchi hub: handing out build {} to joining machines ({} files checked in {dir})",
                    downloads.version,
                    downloads.files().count()
                );
                let missing: Vec<&str> = downloads.missing().collect();
                if !missing.is_empty() {
                    tracing::warn!(
                        target: "hub",
                        announce = true,
                        "devagotchi hub: build {} has no {}; a machine that needs one is told where to get it",
                        downloads.version,
                        missing.join(", ")
                    );
                }
                Some(downloads)
            }
            Err(error) => {
                tracing::warn!(target: "hub", announce = true, "devagotchi hub: /join is off: {error}");
                None
            }
        }
    }

    pub fn open(dir: &Path) -> BridgeResult<Self> {
        let read = |name: &str| {
            std::fs::read_to_string(dir.join(name))
                .map_err(|error| invalid(dir, format!("{name}: {error}")))
        };
        let version = read("VERSION")?.trim().to_string();
        if !valid_build_name(&version) {
            return Err(invalid(
                dir,
                format!("VERSION {version:?} is not a plain version"),
            ));
        }
        let mut sums = BTreeMap::new();
        for line in read("SHA256SUMS")?.lines().filter(|l| !l.trim().is_empty()) {
            let (sum, name) = line
                .split_once(char::is_whitespace)
                .map(|(sum, name)| {
                    (
                        sum.to_ascii_lowercase(),
                        name.trim().trim_start_matches('*'),
                    )
                })
                .ok_or_else(|| invalid(dir, format!("SHA256SUMS line {line:?}")))?;
            if sum.len() != 64 || !sum.bytes().all(|b| b.is_ascii_hexdigit()) || !servable(name) {
                return Err(invalid(dir, format!("SHA256SUMS line {line:?}")));
            }
            let actual = file_sha256(&dir.join(name))
                .map_err(|error| invalid(dir, format!("{name}: {error}")))?;
            if actual != sum {
                return Err(invalid(
                    dir,
                    format!("{name} has sha256 {actual}, SHA256SUMS says {sum}"),
                ));
            }
            sums.insert(name.to_string(), sum);
        }
        if sums.is_empty() {
            return Err(invalid(dir, "SHA256SUMS lists nothing"));
        }
        let missing = match std::fs::read_to_string(dir.join(MISSING)) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(invalid(dir, format!("{MISSING}: {error}"))),
        };
        let mut lacks = BTreeMap::new();
        for line in missing.lines().filter(|l| !l.trim().is_empty()) {
            let bad = || invalid(dir, format!("{MISSING} line {line:?}"));
            let (name, page) = line.trim().split_once(' ').ok_or_else(bad)?;
            // A file is in this build or lacking from it, never both.
            if !servable(name) || sums.contains_key(name) || !plain_page(page.trim()) {
                return Err(bad());
            }
            lacks.insert(name.to_string(), page.trim().to_string());
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            version,
            sums,
            missing: lacks,
        })
    }

    /// Where to get `name` when this build lacks it ([`MISSING`]); `None` when it has it, or
    /// nothing says.
    pub fn elsewhere(&self, name: &str) -> Option<&str> {
        self.missing.get(name).map(String::as_str)
    }

    /// The archives this build lacks, as [`MISSING`] names them.
    pub fn missing(&self) -> impl Iterator<Item = &str> {
        self.missing.keys().map(String::as_str)
    }

    /// What a machine on `platform` is told when this build has no archive for it, and where to
    /// get one when [`MISSING`] says; `None` when it has one, or `platform` is not one it knows.
    pub fn lacks(&self, platform: &str) -> Option<String> {
        let archive = archive_for(platform)?;
        if self.sha256(&archive).is_some() {
            return None;
        }
        let version = &self.version;
        Some(match self.elsewhere(&archive) {
            Some(page) => {
                format!(
                    "this hub's build {version} has no {platform} download; get one from {page}"
                )
            }
            None => format!("this hub's build {version} has no {platform} download"),
        })
    }

    /// [`Self::lacks`] for every platform the contracts know: what the links refuse to update.
    pub fn lacking(&self) -> BTreeMap<String, String> {
        PLATFORM_OSES
            .iter()
            .flat_map(|os| {
                PLATFORM_ARCHES
                    .iter()
                    .map(move |arch| format!("{os}-{arch}"))
            })
            .filter_map(|platform| self.lacks(&platform).map(|why| (platform, why)))
            .collect()
    }

    /// The checksum of a file this hub serves, or `None` when it serves no such file.
    pub fn sha256(&self, name: &str) -> Option<&str> {
        self.sums.get(name).map(String::as_str)
    }

    /// Where a served file is, when it is one. `SHA256SUMS` is not a payload file;
    /// [`Self::sha256sums_text`] is what `/dist/SHA256SUMS` returns.
    pub fn path(&self, name: &str) -> Option<PathBuf> {
        self.sums.contains_key(name).then(|| self.dir.join(name))
    }

    /// The checksum list this hub checked at start, in the `sha256sum` form.
    pub fn sha256sums_text(&self) -> String {
        let mut out = String::new();
        for (name, sum) in &self.sums {
            out.push_str(sum);
            out.push_str("  ");
            out.push_str(name);
            out.push('\n');
        }
        out
    }

    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.sums.keys().map(String::as_str)
    }

    /// Whether a machine on `os` (a workflow's `MACHINE_OS`) can join with this build: its
    /// line's installers and at least one archive for it. Linux, Docker and a Proxmox or Incus
    /// host all run the Linux join script; a Mac the same script, which hands it the macOS
    /// installer; Windows its PowerShell one.
    pub fn builds_for(&self, os: &str) -> bool {
        let (installers, archives): (&[&str], [&str; 2]) = match os {
            "windows" => (
                &["install-devagotchi.ps1"],
                [
                    "devagotchi-x86_64-pc-windows-msvc.zip",
                    "devagotchi-aarch64-pc-windows-msvc.zip",
                ],
            ),
            "macos" => (
                &["install-devagotchi.sh", "install-devagotchi-macos.sh"],
                [
                    "devagotchi-aarch64-apple-darwin.tar.xz",
                    "devagotchi-x86_64-apple-darwin.tar.xz",
                ],
            ),
            _ => (
                &["install-devagotchi.sh"],
                [
                    "devagotchi-x86_64-unknown-linux-gnu.tar.xz",
                    "devagotchi-aarch64-unknown-linux-gnu.tar.xz",
                ],
            ),
        };
        installers.iter().all(|name| self.sha256(name).is_some())
            && archives.iter().any(|name| self.sha256(name).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lay_down(files: &[(&str, &[u8])], version: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let mut sums = String::new();
        for (name, bytes) in files {
            std::fs::write(dir.path().join(name), bytes).unwrap();
            sums.push_str(&format!("{}  {name}\n", hex::encode(Sha256::digest(bytes))));
        }
        std::fs::write(dir.path().join("SHA256SUMS"), sums).unwrap();
        std::fs::write(dir.path().join("VERSION"), format!("{version}\n")).unwrap();
        dir
    }

    #[test]
    fn a_mac_needs_both_shell_installers_and_a_mac_archive() {
        let files = |names: &[&'static str]| -> Vec<(&'static str, &'static [u8])> {
            names.iter().map(|name| (*name, name.as_bytes())).collect()
        };
        let linux = [
            "install-devagotchi.sh",
            "devagotchi-x86_64-unknown-linux-gnu.tar.xz",
        ];
        let dir = lay_down(&files(&linux), "v1");
        let downloads = Downloads::open(dir.path()).unwrap();
        assert!(downloads.builds_for("linux") && downloads.builds_for("docker"));
        assert!(!downloads.builds_for("macos") && !downloads.builds_for("windows"));
        // The Mac's installer and archive, but its line is the Linux script's: both needed.
        let mac_only = [
            "install-devagotchi-macos.sh",
            "devagotchi-aarch64-apple-darwin.tar.xz",
        ];
        let dir = lay_down(&files(&mac_only), "v1");
        assert!(!Downloads::open(dir.path()).unwrap().builds_for("macos"));
        let both = [linux[0], linux[1], mac_only[0], mac_only[1]];
        let dir = lay_down(&files(&both), "v1");
        let downloads = Downloads::open(dir.path()).unwrap();
        assert!(downloads.builds_for("macos") && downloads.builds_for("linux"));
    }

    #[test]
    fn listed_files_that_match_are_served_and_nothing_else() {
        let dir = lay_down(
            &[
                ("install-devagotchi.sh", b"#!/bin/sh\n"),
                ("devagotchi-x.tar.xz", b"xz"),
            ],
            "main-abc1234",
        );
        std::fs::write(dir.path().join("secret.txt"), b"not listed").unwrap();
        let downloads = Downloads::open(dir.path()).unwrap();
        assert_eq!(downloads.version, "main-abc1234");
        assert_eq!(
            downloads.sha256("devagotchi-x.tar.xz"),
            Some(hex::encode(Sha256::digest(b"xz")).as_str())
        );
        assert!(downloads.path("install-devagotchi.sh").is_some());
        let listed = downloads.sha256sums_text();
        assert!(listed.contains("install-devagotchi.sh"), "{listed}");
        assert!(
            listed.contains(&hex::encode(Sha256::digest(b"xz"))),
            "{listed}"
        );
        assert!(!listed.contains("SHA256SUMS"), "{listed}");
        for name in ["secret.txt", "SHA256SUMS", "VERSION", "../etc/passwd"] {
            assert!(downloads.path(name).is_none(), "{name}");
        }
    }

    #[test]
    fn the_environment_then_the_config_then_the_image_s_own_builds() {
        let image = lay_down(&[("a", b"a")], "main-abc1234");
        let built_in = Some(image.path());
        let none = tempfile::tempdir().unwrap();
        let some = |dir: &str| Some(dir.to_string());
        // A hub from the image, nothing configured: the builds it carries.
        assert_eq!(
            choose(None, None, built_in).as_deref(),
            image.path().to_str()
        );
        assert_eq!(
            choose(None, some("  "), built_in),
            choose(None, None, built_in)
        );
        // The config over the image's, and the environment over both.
        assert_eq!(choose(some("/srv/dist"), None, built_in), some("/srv/dist"));
        assert_eq!(
            choose(some("/srv/dist"), some(" /run/dist "), built_in),
            some("/run/dist")
        );
        // Anywhere without the image's directory (or with an empty one), nothing.
        assert_eq!(choose(None, None, Some(none.path())), None);
        assert_eq!(choose(None, None, Some(&none.path().join("missing"))), None);
        assert_eq!(choose(None, None, None), None);
    }

    #[test]
    fn a_file_that_does_not_match_its_sum_stops_the_hub_at_start() {
        let dir = lay_down(&[("devagotchi-x.tar.xz", b"xz")], "main-abc1234");
        std::fs::write(dir.path().join("devagotchi-x.tar.xz"), b"tampered").unwrap();
        assert_eq!(
            Downloads::open(dir.path()).err().unwrap().code,
            "invalid_downloads"
        );
        let odd = lay_down(&[("a", b"a")], "main abc; rm -rf /");
        assert!(
            Downloads::open(odd.path()).is_err(),
            "a version goes into a script as is"
        );
        let path = lay_down(&[("a", b"a")], "v1");
        std::fs::write(
            path.path().join("SHA256SUMS"),
            format!("{}  ../a\n", hex::encode(Sha256::digest(b"a"))),
        )
        .unwrap();
        assert!(
            Downloads::open(path.path()).is_err(),
            "no paths in SHA256SUMS"
        );
    }
}
