//! The UI's build (`ui/`, ui.md U1): the static files SvelteKit lays down, which the hub
//! serves for every path none of its own routes answers ([`http::serve`]). Loaded once at start,
//! like the downloads (`machines/downloads.rs`): every file is read into memory, only plain
//! names are taken, and each page's inline start-up scripts are hashed for its CSP, so the
//! hub never serves a script its policy does not name.
//!
//! The hub image carries the build of its own commit in [`BUILT_IN`]; `ui` in the config, or
//! [`UI_ENV`] over it, names another directory.
//!
//! - **Owns:** reading the build and answering for its files.
//! - **Serves:** browsers, for every converted page (`/connect` first) and its assets, and the
//!   pages a route of the hub's own answers with once it checked the request
//!   ([`page_leading_to`]: the approval screen at `/oauth/authorize`).
//! - **Settings:** `ui` (a directory), [`UI_ENV`].
//! - **Depends on:** `site::discovery` for a public page's head.

mod http;
#[cfg(test)]
pub(crate) mod tests;

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use base64::Engine;
use devagotchi_contracts::{BridgeError, BridgeResult};
use sha2::{Digest, Sha256};

pub(crate) use http::page_leading_to;
pub use http::serve;

/// Where the hub image keeps the UI's build (`deploy/compose/Dockerfile`).
pub const BUILT_IN: &str = "/usr/share/devagotchi/ui";
/// The environment variable that names the UI's build over the config's.
pub const UI_ENV: &str = "DEVAGOTCHI_HUB_UI";
/// The file every SvelteKit build of `ui/` has; a directory without it is not one.
pub const SHELL: &str = "shell.html";
/// Where a page's head goes (`ui/src/app.html`): the hub puts the page's discovery head here.
pub const HEAD_MARKER: &str = "<!--devagotchi:head-->";
/// Bounds on what is read into memory (G6).
pub const MAX_FILES: usize = 4096;
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;

/// The directory the UI is served from: the environment's, else the config's, else
/// `built_in` when it holds a build, else none.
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
                .filter(|dir| dir.join(SHELL).is_file())
                .map(|dir| dir.display().to_string())
        })
}

/// [`BUILT_IN`] where the image runs (Linux); elsewhere there is none.
pub fn built_in() -> Option<&'static Path> {
    cfg!(unix).then(|| Path::new(BUILT_IN))
}

/// One file of the build.
pub struct File {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
    /// For a page: the CSP sources of its inline scripts (`'sha256-…'`).
    pub script_hashes: Vec<String>,
}

pub struct UiBuild {
    files: BTreeMap<String, File>,
}

fn invalid(dir: &Path, why: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("invalid_ui_build", format!("{}: {why}", dir.display()))
}

/// A path segment the hub will serve: no hidden files, no traversal, nothing odd.
pub fn servable(segment: &str) -> bool {
    !segment.is_empty()
        && segment.len() <= 128
        && !segment.starts_with('.')
        && segment
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'+'))
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
        "map" => "application/json",
        _ => "application/octet-stream",
    }
}

/// The CSP sources of every inline `<script>` in `html` that runs: the SHA-256 of its exact
/// text. A JSON-LD block (`type="application/ld+json"`) is data, never run, and needs none.
pub fn inline_script_hashes(html: &str) -> Vec<String> {
    let mut hashes = Vec::new();
    let mut rest = html;
    while let Some(open) = rest.find("<script") {
        let after = &rest[open..];
        let Some(tag_end) = after.find('>') else {
            break;
        };
        let tag = &after[..tag_end];
        let body_start = tag_end + 1;
        let Some(close) = after[body_start..].find("</script>") else {
            break;
        };
        let body = &after[body_start..body_start + close];
        let data = tag.contains("type=\"application/ld+json\"");
        if !tag.contains(" src=") && !data && !body.is_empty() {
            let digest = Sha256::digest(body.as_bytes());
            hashes.push(format!(
                "'sha256-{}'",
                base64::engine::general_purpose::STANDARD.encode(digest)
            ));
        }
        rest = &after[body_start + close + "</script>".len()..];
    }
    hashes
}

impl UiBuild {
    /// Reads the build under `dir`. A file with an odd name, a directory without [`SHELL`],
    /// or a build past the bounds is refused with what is wrong.
    pub fn open(dir: &Path) -> BridgeResult<Self> {
        if !dir.join(SHELL).is_file() {
            return Err(invalid(
                dir,
                format!("no {SHELL}: not a build of ui/ (run `npm run build` in ui/)"),
            ));
        }
        let mut files = BTreeMap::new();
        let mut total = 0u64;
        let mut pending: Vec<(PathBuf, String)> = vec![(dir.to_path_buf(), String::new())];
        while let Some((folder, prefix)) = pending.pop() {
            let entries = std::fs::read_dir(&folder).map_err(|e| invalid(&folder, e))?;
            for entry in entries {
                let entry = entry.map_err(|e| invalid(&folder, e))?;
                let name = entry.file_name().to_string_lossy().into_owned();
                if !servable(&name) {
                    return Err(invalid(&entry.path(), "a name the hub will not serve"));
                }
                let key = format!("{prefix}/{name}");
                let kind = entry.file_type().map_err(|e| invalid(&entry.path(), e))?;
                if kind.is_dir() {
                    pending.push((entry.path(), key));
                    continue;
                }
                let bytes = std::fs::read(entry.path()).map_err(|e| invalid(&entry.path(), e))?;
                total += bytes.len() as u64;
                if files.len() >= MAX_FILES || total > MAX_BYTES {
                    return Err(invalid(
                        dir,
                        format!("more than {MAX_FILES} files or {MAX_BYTES} bytes"),
                    ));
                }
                let content_type = content_type(&name);
                let script_hashes = if content_type.starts_with("text/html") {
                    inline_script_hashes(&String::from_utf8_lossy(&bytes))
                } else {
                    Vec::new()
                };
                files.insert(
                    key,
                    File {
                        bytes,
                        content_type,
                        script_hashes,
                    },
                );
            }
        }
        Ok(Self { files })
    }

    /// How many files the build holds.
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// The file for a request's `path`: the file itself, else its page (`path.html`, then
    /// `path/index.html`). `/` is the hub's own landing page, never the build's.
    pub fn find(&self, path: &str) -> Option<(&str, &File)> {
        if path == "/" || !path.starts_with('/') {
            return None;
        }
        let trimmed = path.trim_end_matches('/');
        if !trimmed.split('/').skip(1).all(servable) {
            return None;
        }
        [
            trimmed.to_string(),
            format!("{trimmed}.html"),
            format!("{trimmed}/index.html"),
        ]
        .into_iter()
        .find_map(|key| self.files.get_key_value(&key))
        .map(|(key, file)| (key.as_str(), file))
    }
}
