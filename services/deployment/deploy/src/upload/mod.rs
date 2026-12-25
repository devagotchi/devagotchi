//! What a step uploads to the server, carried in this build: a repository folder the plan names
//! (`upload`), as it was when the build was made, so what is copied is what this build was tested
//! with and never what an AI points at. Laid out on this computer for one attempt, then copied by
//! `scp` through the machine engine ([`crate::plan::command::commands`]).
//!
//! Only `deploy/compose` is carried: the files its installer reads beside itself. Its other files
//! (the image's Dockerfile, the README, a site of the operator's own) are not copied; a test holds
//! the two lists to the folder, so a file added there is decided here.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

/// One file a folder carries: its name and its bytes.
pub type File = (&'static str, &'static [u8]);

/// The folders a step may upload, each with its files.
pub const FOLDERS: &[(&str, &[File])] = &[(
    "deploy/compose",
    &[
        (
            "install.sh",
            include_bytes!("../../../../../deploy/compose/install.sh"),
        ),
        (
            "env.sh",
            include_bytes!("../../../../../deploy/compose/env.sh"),
        ),
        (
            "compose.yaml",
            include_bytes!("../../../../../deploy/compose/compose.yaml"),
        ),
        (
            "update.sh",
            include_bytes!("../../../../../deploy/compose/update.sh"),
        ),
        (
            "backup.sh",
            include_bytes!("../../../../../deploy/compose/backup.sh"),
        ),
        (
            "preflight.sh",
            include_bytes!("../../../../../deploy/compose/preflight.sh"),
        ),
        (
            "admin.sh",
            include_bytes!("../../../../../deploy/compose/admin.sh"),
        ),
        (
            "check.sh",
            include_bytes!("../../../../../deploy/compose/check.sh"),
        ),
        (
            "ssh_login.sh",
            include_bytes!("../../../../../deploy/compose/ssh_login.sh"),
        ),
        (
            ".env.example",
            include_bytes!("../../../../../deploy/compose/.env.example"),
        ),
    ],
)];

/// The files of `deploy/compose` that are not uploaded, and why.
pub const NOT_UPLOADED: &[(&str, &str)] = &[
    (
        "Dockerfile",
        "the hub image's build, made by CI, never on the server",
    ),
    ("README.md", "for people reading the repository"),
    (
        "site",
        "an operator's own site, copied only by install.sh --site from their own folder",
    ),
];

/// A carried file's bytes as they are laid out: text, its line endings LF for the server's shell
/// (a Windows checkout may hold CRLF).
fn laid(bytes: &[u8]) -> Vec<u8> {
    String::from_utf8_lossy(bytes)
        .replace("\r\n", "\n")
        .into_bytes()
}

/// Each file `folder` uploads, with the SHA-256 of its bytes as laid out: shown in the view before
/// the copy, and checked on the server after it, so what runs there is this build's file.
pub fn hashes(folder: &str) -> Vec<(&'static str, String)> {
    use sha2::{Digest, Sha256};
    FOLDERS
        .iter()
        .find(|(name, _)| *name == folder)
        .map(|(_, files)| {
            files
                .iter()
                .map(|(file, bytes)| {
                    let digest = Sha256::digest(laid(bytes));
                    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
                    (*file, hex)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Whether `folder` is one a step may upload.
pub fn carried(folder: &str) -> bool {
    FOLDERS.iter().any(|(name, _)| *name == folder)
}

/// Lay `folder`'s files out under `dir` (made if missing): the folder's last name, then its files,
/// line endings made LF for the server's shell (a Windows checkout may hold CRLF), scripts made
/// executable where the system has the bit. Answers the folder made.
pub fn lay_out(folder: &str, dir: &Path) -> std::io::Result<PathBuf> {
    let Some((_, files)) = FOLDERS.iter().find(|(name, _)| *name == folder) else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("this build carries no folder {folder}"),
        ));
    };
    let name = folder.rsplit('/').next().unwrap_or(folder);
    let out = dir.join(name);
    std::fs::create_dir_all(&out)?;
    for (file, bytes) in *files {
        let path = out.join(file);
        std::fs::write(&path, laid(bytes))?;
        #[cfg(unix)]
        if file.ends_with(".sh") {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(out)
}
