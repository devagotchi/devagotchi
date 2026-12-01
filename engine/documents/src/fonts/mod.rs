//! The font pack: `fonts.json` and the files it lists, faces chosen by role (`text`, `math`,
//! `mono`, `ui`), never by a file name in code (pattern D8). Each font ships with its license
//! file in the pack's `LICENSES/` (`engine/documents/fonts/README.md`). [`load`] checks only
//! what a broken install would get wrong: every listed file is there, and every role has a
//! face.
//!
//! This module reads whatever directory it is given. It reads no environment: the caller
//! passes the configured directories and `DEVAGOTCHI_FONTS_DIR`'s value ([`search_order`]),
//! as G8 asks of every read below an entry point.
//!
//! Owns: no state; a [`Pack`] is what one directory's `fonts.json` lists, loaded.
//! Serves: [`load`], [`search_order`], [`locate`], and [`Pack::faces`] for the writers
//! (DOC2, DOC4).
//! Settings: the broker's `documents.fonts_dirs` and `documents.system_fonts` (broker.json,
//! deploy-time), passed in by the broker.
//! Depends on: `serde`; `std::fs`, here and in `crate::render` only (pattern D2).

use std::io::Read;
use std::path::{Component, Path, PathBuf};

use devagotchi_contracts::{BridgeError, BridgeResult};
use serde::{Deserialize, Serialize};

/// The pack's manifest, at the top of its directory.
pub const MANIFEST: &str = "fonts.json";
/// Where the UI's woff2 copies live in the pack, found by folder (the manifest lists only the
/// faces the writers use).
pub const WEB_DIR: &str = "web";
/// Where the hub image carries the pack (`deploy/compose/Dockerfile`), looked in last on Linux.
pub const BUILT_IN: &str = "/usr/share/devagotchi/fonts";
/// Largest `fonts.json` read: a few hundred faces fit in a small fraction of it.
pub const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
/// Most faces one pack lists.
pub const MAX_FACES: usize = 256;

/// A pack that is unusable (no manifest, a listed file missing, a role with no face), and a
/// manifest that cannot be read: the contracts' codes, so both tool surfaces map their `next`.
pub use devagotchi_contracts::{REFUSAL_FONTS_DAMAGED, REFUSAL_FONTS_MISSING};

/// What a face is for; also the folder its file sits in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Body text (Libertinus Serif).
    Text,
    /// Mathematics (Libertinus Math).
    Math,
    /// Code (DejaVu Sans Mono).
    Mono,
    /// The interface (Inter).
    Ui,
}

impl Role {
    /// Every role; a pack has at least one face of each.
    pub const ALL: [Role; 4] = [Role::Text, Role::Math, Role::Mono, Role::Ui];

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

/// A face's style within its family (an oblique face is `italic`).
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

/// One face: its file and what it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Face {
    /// The font file, `/`-separated under the pack, in its role's folder (`text/...`).
    pub file: String,
    /// The family name, as the font names itself.
    pub family: String,
    pub style: Style,
    pub role: Role,
}

/// A loaded pack: its directory and the faces its manifest lists.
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
/// caller), then `share/devagotchi/fonts` beside the binary (where both installers put it) and
/// one level up, then `fonts` beside the binary (a release archive unpacked by hand: dist's
/// `include` puts the pack at the archive's top), then, on Linux, [`BUILT_IN`]. System fonts
/// are not a pack; the writers add them when `documents.system_fonts` allows.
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
        order.push(exe_dir.join("fonts"));
    }
    if cfg!(target_os = "linux") {
        order.push(PathBuf::from(BUILT_IN));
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

/// The pack in `dir`, once every face's file is there, in its role's folder, and every role
/// has a face. Refused `fonts_missing` without a manifest, a listed file or a role's face, and
/// `fonts_damaged` for a manifest that cannot be read.
pub fn load(dir: &Path) -> BridgeResult<Pack> {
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
        let path = dir.join(inside(&face.file, face.role.folder())?);
        if !path.is_file() {
            return Err(refused(
                REFUSAL_FONTS_MISSING,
                format!("{MANIFEST} lists {}, which is missing", path.display()),
            ));
        }
    }
    if let Some(role) = Role::ALL
        .into_iter()
        .find(|role| !manifest.faces.iter().any(|face| face.role == *role))
    {
        return Err(refused(
            REFUSAL_FONTS_MISSING,
            format!(
                "{} lists no {} face",
                manifest_path.display(),
                role.folder()
            ),
        ));
    }
    Ok(Pack {
        dir: dir.to_path_buf(),
        faces: manifest.faces,
    })
}

/// Largest font file read: 32 MiB. The pack's largest face (Inter's variable font) is under a
/// tenth of it.
pub const MAX_FACE_BYTES: u64 = 32 * 1024 * 1024;

/// The pack in the first directory of `order` that holds one, loaded; refused
/// `fonts_missing` naming every place looked in when none does.
pub fn find(order: &[PathBuf]) -> BridgeResult<Pack> {
    match locate(order) {
        Some(dir) => load(dir),
        None => Err(refused(
            REFUSAL_FONTS_MISSING,
            format!(
                "no font pack ({MANIFEST}) in any of: {}",
                order
                    .iter()
                    .map(|dir| dir.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )),
    }
}

/// Every face of `roles` in `pack`, in the manifest's order, with its file's bytes.
pub fn read_faces(pack: &Pack, roles: &[Role]) -> BridgeResult<Vec<(Face, Vec<u8>)>> {
    let mut faces = Vec::new();
    for face in pack.faces.iter().filter(|face| roles.contains(&face.role)) {
        let path = pack.path(face);
        let unreadable = |error: std::io::Error| {
            refused(
                REFUSAL_FONTS_MISSING,
                format!("{}: {error}", path.display()),
            )
        };
        let mut bytes = Vec::new();
        std::fs::File::open(&path)
            .map_err(unreadable)?
            .take(MAX_FACE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(unreadable)?;
        if bytes.len() as u64 > MAX_FACE_BYTES {
            return Err(refused(
                REFUSAL_FONTS_DAMAGED,
                format!("{} is larger than {MAX_FACE_BYTES} bytes", path.display()),
            ));
        }
        faces.push((face.clone(), bytes));
    }
    Ok(faces)
}

#[cfg(test)]
mod tests;
