//! The font pack: `fonts.json` and the files it lists, faces chosen by role (`text`, `math`,
//! `mono`, `ui`), never by a file name in code (pattern D8). Each font ships with its license
//! file in the pack's `LICENSES/` (`services/machines/documents/fonts/README.md`).
//!
//! The pack is embedded in the binary (documents plan, decision 6 and DOC1c): every way of
//! installing or running Devagotchi has it, with nothing to copy beside the binary. The
//! operator's `documents.fonts_dirs` add faces after it, never replace it ([`load`]).
//!
//! This module reads whatever directories it is given. It reads no environment: the caller
//! passes the configured directories, as G8 asks of every read below an entry point.
//!
//! Owns: no state; a [`Pack`] is the embedded faces, then each added directory's, with bytes.
//! Serves: [`load`], [`embedded`], [`read_faces`], and [`Pack::faces`] for the writers
//! (DOC2, DOC4).
//! Settings: the broker's `documents.fonts_dirs` and `documents.system_fonts` (broker.json,
//! deploy-time), passed in by the broker.
//! Depends on: `serde`; `std::fs`, here and in `crate::render` only (pattern D2).

use std::borrow::Cow;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use devagotchi_contracts::{BridgeError, BridgeResult};
use serde::{Deserialize, Serialize};

/// The pack's manifest, at the top of its directory.
pub const MANIFEST: &str = "fonts.json";
/// Largest `fonts.json` read: a few hundred faces fit in a small fraction of it.
pub const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
/// Most faces one pack lists.
pub const MAX_FACES: usize = 256;
/// Largest font file read: 32 MiB. The pack's largest face (Inter's variable font) is under a
/// tenth of it.
pub const MAX_FACE_BYTES: u64 = 32 * 1024 * 1024;

/// A pack that is unusable (no manifest, a listed file missing, a role with no face), and a
/// manifest that cannot be read: the contracts' codes, so both tool surfaces map their `next`.
pub use devagotchi_contracts::{REFUSAL_FONTS_DAMAGED, REFUSAL_FONTS_MISSING};

/// The committed pack's manifest, built in.
const EMBEDDED_MANIFEST: &str = include_str!("../../fonts/fonts.json");

/// Every file the committed manifest lists, by its path in the pack, with its bytes built in.
/// A test holds this table and `fonts.json` to the same list. The UI's woff2 copies (`web/`)
/// are not here: nothing in the binary serves them.
const EMBEDDED_FILES: [(&str, &[u8]); 11] = [
    (
        "text/LibertinusSerif-Regular.otf",
        include_bytes!("../../fonts/text/LibertinusSerif-Regular.otf"),
    ),
    (
        "text/LibertinusSerif-Italic.otf",
        include_bytes!("../../fonts/text/LibertinusSerif-Italic.otf"),
    ),
    (
        "text/LibertinusSerif-Bold.otf",
        include_bytes!("../../fonts/text/LibertinusSerif-Bold.otf"),
    ),
    (
        "text/LibertinusSerif-BoldItalic.otf",
        include_bytes!("../../fonts/text/LibertinusSerif-BoldItalic.otf"),
    ),
    (
        "math/LibertinusMath-Regular.otf",
        include_bytes!("../../fonts/math/LibertinusMath-Regular.otf"),
    ),
    (
        "mono/DejaVuSansMono.ttf",
        include_bytes!("../../fonts/mono/DejaVuSansMono.ttf"),
    ),
    (
        "mono/DejaVuSansMono-Oblique.ttf",
        include_bytes!("../../fonts/mono/DejaVuSansMono-Oblique.ttf"),
    ),
    (
        "mono/DejaVuSansMono-Bold.ttf",
        include_bytes!("../../fonts/mono/DejaVuSansMono-Bold.ttf"),
    ),
    (
        "mono/DejaVuSansMono-BoldOblique.ttf",
        include_bytes!("../../fonts/mono/DejaVuSansMono-BoldOblique.ttf"),
    ),
    (
        "ui/InterVariable.ttf",
        include_bytes!("../../fonts/ui/InterVariable.ttf"),
    ),
    (
        "ui/InterVariable-Italic.ttf",
        include_bytes!("../../fonts/ui/InterVariable-Italic.ttf"),
    ),
];

/// The embedded faces' license texts, by file name in the pack's `LICENSES/`: the binary that
/// carries the fonts carries their licenses too.
pub const LICENSES: [(&str, &str); 3] = [
    (
        "Libertinus-OFL.txt",
        include_str!("../../fonts/LICENSES/Libertinus-OFL.txt"),
    ),
    (
        "DejaVu-LICENSE.txt",
        include_str!("../../fonts/LICENSES/DejaVu-LICENSE.txt"),
    ),
    (
        "Inter-LICENSE.txt",
        include_str!("../../fonts/LICENSES/Inter-LICENSE.txt"),
    ),
];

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
    /// Every role; the embedded pack has at least one face of each.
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

/// `fonts.json`: every face in a pack.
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

/// A loaded pack: the embedded faces first, then each added directory's, with their bytes.
#[derive(Debug, Clone)]
pub struct Pack {
    faces: Vec<(Face, Cow<'static, [u8]>)>,
}

impl Pack {
    /// The faces of `role`, the embedded ones first, each pack's in its manifest's order.
    pub fn faces(&self, role: Role) -> impl Iterator<Item = &Face> {
        self.faces
            .iter()
            .map(|(face, _)| face)
            .filter(move |face| face.role == role)
    }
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

/// `text` as a manifest: within [`MAX_FACES`], every file under its role's folder.
fn manifest(text: &[u8], named: &str) -> BridgeResult<Manifest> {
    let manifest: Manifest = serde_json::from_slice(text)
        .map_err(|error| refused(REFUSAL_FONTS_DAMAGED, format!("{named}: {error}")))?;
    if manifest.faces.len() > MAX_FACES {
        return Err(refused(
            REFUSAL_FONTS_DAMAGED,
            format!("{named} lists more than {MAX_FACES} faces"),
        ));
    }
    for face in &manifest.faces {
        inside(&face.file, face.role.folder())?;
    }
    Ok(manifest)
}

/// The pack built into the binary, once every face it lists is built in and every role has a
/// face. A refusal here is a build defect, which the tests over the committed pack catch.
pub fn embedded() -> BridgeResult<Pack> {
    let listed = manifest(EMBEDDED_MANIFEST.as_bytes(), "the built-in fonts.json")?;
    let mut faces = Vec::with_capacity(listed.faces.len());
    for face in listed.faces {
        let bytes = EMBEDDED_FILES
            .iter()
            .find(|(file, _)| *file == face.file)
            .map(|(_, bytes)| *bytes)
            .ok_or_else(|| {
                refused(
                    REFUSAL_FONTS_MISSING,
                    format!(
                        "the built-in {MANIFEST} lists {}, which is not built in",
                        face.file
                    ),
                )
            })?;
        faces.push((face, Cow::Borrowed(bytes)));
    }
    if let Some(role) = Role::ALL
        .into_iter()
        .find(|role| !faces.iter().any(|(face, _)| face.role == *role))
    {
        return Err(refused(
            REFUSAL_FONTS_MISSING,
            format!("the built-in {MANIFEST} lists no {} face", role.folder()),
        ));
    }
    Ok(Pack { faces })
}

/// The file at `path`, at most `limit` bytes; refused `fonts_missing` when it cannot be read
/// and `fonts_damaged` when it is larger.
fn read_bounded(path: &Path, limit: u64) -> BridgeResult<Vec<u8>> {
    let unreadable = |error: std::io::Error| {
        refused(
            REFUSAL_FONTS_MISSING,
            format!("{}: {error}", path.display()),
        )
    };
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(unreadable)?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(unreadable)?;
    if bytes.len() as u64 > limit {
        return Err(refused(
            REFUSAL_FONTS_DAMAGED,
            format!("{} is larger than {limit} bytes", path.display()),
        ));
    }
    Ok(bytes)
}

/// The faces an added directory's `fonts.json` lists, with their bytes. An added pack need
/// not cover every role: the embedded one does. Refused `fonts_missing` without a manifest or
/// a listed file, and `fonts_damaged` for a manifest that cannot be read.
fn added(dir: &Path) -> BridgeResult<Vec<(Face, Cow<'static, [u8]>)>> {
    let manifest_path = dir.join(MANIFEST);
    let text = read_bounded(&manifest_path, MAX_MANIFEST_BYTES)?;
    let listed = manifest(&text, &manifest_path.display().to_string())?;
    let mut faces = Vec::with_capacity(listed.faces.len());
    for face in listed.faces {
        let path = dir.join(inside(&face.file, face.role.folder())?);
        if !path.is_file() {
            return Err(refused(
                REFUSAL_FONTS_MISSING,
                format!("{MANIFEST} lists {}, which is missing", path.display()),
            ));
        }
        let bytes = read_bounded(&path, MAX_FACE_BYTES)?;
        faces.push((face, Cow::Owned(bytes)));
    }
    Ok(faces)
}

/// The embedded pack, then the faces of each directory in `added_dirs` (the operator's
/// `documents.fonts_dirs`), in order: they add faces Typst can fall back to, and never
/// replace the embedded ones a role is set in. A directory that is not a pack is refused,
/// so a mistyped setting says so instead of being skipped.
pub fn load(added_dirs: &[PathBuf]) -> BridgeResult<Pack> {
    let mut pack = embedded()?;
    for dir in added_dirs {
        let faces = added(dir)?;
        if pack.faces.len() + faces.len() > MAX_FACES {
            return Err(refused(
                REFUSAL_FONTS_DAMAGED,
                format!("the built-in and added packs list more than {MAX_FACES} faces"),
            ));
        }
        pack.faces.extend(faces);
    }
    Ok(pack)
}

/// Every face of `roles` in `pack`, the embedded ones first, with its file's bytes.
pub fn read_faces(pack: &Pack, roles: &[Role]) -> Vec<(Face, Vec<u8>)> {
    pack.faces
        .iter()
        .filter(|(face, _)| roles.contains(&face.role))
        .map(|(face, bytes)| (face.clone(), bytes.to_vec()))
        .collect()
}

#[cfg(test)]
mod tests;
