//! The font pack: `fonts.json` and the files it lists, faces chosen by role (`text`, `math`,
//! `mono`, `ui`), never by a file name in code (pattern D8). A face enters the pack only with
//! its license file and an allowed license, and the pack is used only once every listed
//! file matches its SHA-256 ([`verify`]).
//!
//! The pack's own files (the fonts, `fonts.json`, `LICENSES/`) are a separate change: they
//! wait for the operator's approval of the downloads (`.ai/dev/plans/documents.md`, DOC1).
//! This module reads whatever directory it is given. It reads no environment: the caller
//! passes the configured directories and `DEVAGOTCHI_FONTS_DIR`'s value ([`search_order`]),
//! as G8 asks of every read below an entry point.
//!
//! Owns: no state; a [`Pack`] is what one directory's `fonts.json` lists, verified.
//! Serves: [`verify`], [`search_order`], [`locate`], and [`Pack::faces`] for the writers
//! (DOC2, DOC4).
//! Settings: the broker's `documents.fonts_dirs` and `documents.system_fonts` (broker.json,
//! deploy-time), passed in by the broker.
//! Depends on: `serde`, `sha2`; `std::fs`, here and in `crate::render` only (pattern D2).

use std::io::Read;
use std::path::{Component, Path, PathBuf};

use devagotchi_contracts::{BridgeError, BridgeResult};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The pack's manifest, at the top of its directory.
pub const MANIFEST: &str = "fonts.json";
/// Where license files live in the pack.
pub const LICENSES_DIR: &str = "LICENSES";
/// Where the UI's woff2 copies live in the pack.
pub const WEB_DIR: &str = "web";
/// The licenses a face may carry (SPDX identifiers; Bitstream Vera has none, so its name).
/// Each allows bundling and embedding; none is sold alone here.
pub const ALLOWED_LICENSES: [&str; 4] = ["OFL-1.1", "Apache-2.0", "Bitstream-Vera", "MIT"];
/// Largest `fonts.json` read: a few hundred faces fit in a small fraction of it.
pub const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
/// Most faces one pack lists.
pub const MAX_FACES: usize = 256;

/// A pack that is unusable: no manifest, a damaged one, or a file that does not match it.
pub const REFUSAL_FONTS_MISSING: &str = "fonts_missing";
pub const REFUSAL_FONTS_DAMAGED: &str = "fonts_damaged";
/// A face without its license file, or with a license not in [`ALLOWED_LICENSES`].
pub const REFUSAL_FONTS_LICENSE: &str = "fonts_license";

/// What a face is for; also the folder its file sits in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Body text (Libertinus Serif, planned).
    Text,
    /// Mathematics (Libertinus Math, planned).
    Math,
    /// Code (DejaVu Sans Mono, planned).
    Mono,
    /// The interface (Inter, planned).
    Ui,
}

impl Role {
    /// The pack folder a face of this role sits in.
    pub fn folder(self) -> &'static str {
        match self {
            Role::Text => "text",
            Role::Math => "math",
            Role::Mono => "mono",
            Role::Ui => "ui",
        }
    }
}

/// A face's style within its family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Regular,
    Italic,
    Bold,
    BoldItalic,
}

/// `fonts.json`: every face in the pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub faces: Vec<Face>,
}

/// One face: its file, what it is, its license, and its checksum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Face {
    /// The font file, `/`-separated under the pack, in its role's folder (`text/...`).
    pub file: String,
    /// The family name, as the font names itself.
    pub family: String,
    pub style: Style,
    pub role: Role,
    /// One of [`ALLOWED_LICENSES`].
    pub license: String,
    /// The license text, under [`LICENSES_DIR`].
    pub license_file: String,
    /// The font file's SHA-256, lowercase hex.
    pub sha256: String,
    /// The woff2 copy the UI serves, where there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web: Option<WebFile>,
}

/// A face's woff2 copy, under [`WEB_DIR`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebFile {
    pub file: String,
    pub sha256: String,
}

/// A verified pack: its directory and the faces its manifest lists.
#[derive(Debug, Clone)]
pub struct Pack {
    dir: PathBuf,
    faces: Vec<Face>,
}

impl Pack {
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The faces of `role`, in the manifest's order.
    pub fn faces(&self, role: Role) -> impl Iterator<Item = &Face> {
        self.faces.iter().filter(move |face| face.role == role)
    }

    /// Where `face`'s file is.
    pub fn path(&self, face: &Face) -> PathBuf {
        self.dir.join(&face.file)
    }
}

/// The directories a pack is looked for in, first match wins (write-pdf plan, section 10):
/// the operator's `documents.fonts_dirs`, then `DEVAGOTCHI_FONTS_DIR` (`env_dir`, read by the
/// caller), then `share/devagotchi/fonts` beside the binary and one level up, then, on Linux,
/// `/usr/share/devagotchi/fonts`. System fonts are not a pack; the writers add them when
/// `documents.system_fonts` allows.
pub fn search_order(
    configured: &[PathBuf],
    env_dir: Option<PathBuf>,
    exe_dir: Option<&Path>,
) -> Vec<PathBuf> {
    let share = Path::new("share").join("devagotchi").join("fonts");
    let mut order: Vec<PathBuf> = configured.to_vec();
    order.extend(env_dir);
    if let Some(exe_dir) = exe_dir {
        order.push(exe_dir.join(&share));
        order.push(exe_dir.join("..").join(&share));
    }
    if cfg!(target_os = "linux") {
        order.push(Path::new("/usr").join(&share));
    }
    order
}

/// The first directory in `order` that holds a [`MANIFEST`].
pub fn locate(order: &[PathBuf]) -> Option<&Path> {
    order
        .iter()
        .map(PathBuf::as_path)
        .find(|dir| dir.join(MANIFEST).is_file())
}

fn refused(code: &str, message: String) -> BridgeError {
    BridgeError::new(code, message)
}

/// `relative` as a path under the pack, refused unless it is plain names under `folder`: no
/// root, drive, `.` or `..`, so a manifest cannot point outside its pack.
fn inside(relative: &str, folder: &str) -> BridgeResult<PathBuf> {
    let path = Path::new(relative);
    let mut parts = path.components();
    let first = parts.next();
    let plain = path
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if !plain || first != Some(Component::Normal(folder.as_ref())) || parts.next().is_none() {
        return Err(refused(
            REFUSAL_FONTS_DAMAGED,
            format!("{MANIFEST} names {relative}, which is not a file under {folder}/"),
        ));
    }
    Ok(path.to_path_buf())
}

/// The SHA-256 of the file at `path`, streamed (never read whole).
fn sha256_of(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(hex::encode(digest.finalize()));
        }
        digest.update(&buffer[..read]);
    }
}

fn check_file(dir: &Path, relative: &str, folder: &str, sha256: &str) -> BridgeResult<()> {
    let path = dir.join(inside(relative, folder)?);
    let actual = sha256_of(&path).map_err(|error| {
        refused(
            REFUSAL_FONTS_DAMAGED,
            format!("{}: {error}", path.display()),
        )
    })?;
    if !actual.eq_ignore_ascii_case(sha256) {
        return Err(refused(
            REFUSAL_FONTS_DAMAGED,
            format!(
                "{} has SHA-256 {actual}, not the {sha256} {MANIFEST} lists",
                path.display()
            ),
        ));
    }
    Ok(())
}

/// The pack in `dir`, once every face's file (and woff2 copy) matches its SHA-256, sits in its
/// role's folder, and carries an allowed license whose file exists. Refused
/// `fonts_missing` without a manifest, `fonts_license` for a license, and `fonts_damaged`
/// for anything else.
pub fn verify(dir: &Path) -> BridgeResult<Pack> {
    let manifest_path = dir.join(MANIFEST);
    let file = std::fs::File::open(&manifest_path).map_err(|error| {
        refused(
            REFUSAL_FONTS_MISSING,
            format!("{}: {error}", manifest_path.display()),
        )
    })?;
    let mut text = Vec::new();
    file.take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut text)
        .map_err(|error| {
            refused(
                REFUSAL_FONTS_DAMAGED,
                format!("{}: {error}", manifest_path.display()),
            )
        })?;
    if text.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(refused(
            REFUSAL_FONTS_DAMAGED,
            format!(
                "{} is larger than {MAX_MANIFEST_BYTES} bytes",
                manifest_path.display()
            ),
        ));
    }
    let manifest: Manifest = serde_json::from_slice(&text).map_err(|error| {
        refused(
            REFUSAL_FONTS_DAMAGED,
            format!("{}: {error}", manifest_path.display()),
        )
    })?;
    if manifest.faces.len() > MAX_FACES {
        return Err(refused(
            REFUSAL_FONTS_DAMAGED,
            format!("{MANIFEST} lists more than {MAX_FACES} faces"),
        ));
    }
    for face in &manifest.faces {
        if !ALLOWED_LICENSES.contains(&face.license.as_str()) {
            return Err(refused(
                REFUSAL_FONTS_LICENSE,
                format!(
                    "{} is licensed {}; a face needs one of {}",
                    face.file,
                    face.license,
                    ALLOWED_LICENSES.join(", ")
                ),
            ));
        }
        let license = dir.join(inside(&face.license_file, LICENSES_DIR)?);
        if !license.is_file() {
            return Err(refused(
                REFUSAL_FONTS_LICENSE,
                format!(
                    "{} has no license file: {} is missing",
                    face.file,
                    license.display()
                ),
            ));
        }
        check_file(dir, &face.file, face.role.folder(), &face.sha256)?;
        if let Some(web) = &face.web {
            check_file(dir, &web.file, WEB_DIR, &web.sha256)?;
        }
    }
    Ok(Pack {
        dir: dir.to_path_buf(),
        faces: manifest.faces,
    })
}

#[cfg(test)]
mod tests;
