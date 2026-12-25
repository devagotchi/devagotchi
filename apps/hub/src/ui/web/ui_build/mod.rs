//! The UI's build (`apps/web/`, ui.md U1): the static files SvelteKit lays down, which the hub
//! serves for every path none of its own routes answers ([`http::serve`]). Loaded once at start,
//! like the downloads (`machines/downloads.rs`): every file is read into memory, only plain
//! names are taken, and each page's inline start-up scripts are hashed for its CSP, so the
//! hub never serves a script its policy does not name.
//!
//! Which build: `ui` in the config, or [`UI_ENV`] over it (a directory: the development
//! override), else the build embedded in the binary when it was built with one
//! (`DEVAGOTCHI_UI_EMBED`, `build.rs`: the release, the hub image and CI's e2e), else none, and
//! the approval screen answers 503 with how to fix it (`identity/web/oauth.rs`).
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

/// The UI build embedded by `rust-embed` from the folder `build.rs` names: the build
/// `DEVAGOTCHI_UI_EMBED` named, else an empty folder. A release build carries the files; a
/// debug build reads the folder from disk when [`UiBuild::embedded`] runs.
#[derive(rust_embed::RustEmbed)]
#[folder = "$DEVAGOTCHI_UI_EMBEDDED_DIR"]
struct Embedded;

use base64::Engine;
use devagotchi_contracts::{BridgeError, BridgeResult};
use sha2::{Digest, Sha256};

pub(crate) use http::page_leading_to;

/// The home dashboard's page (`apps/web/src/routes/(space)/home/`).
pub const HOME_PATH: &str = "/home";
/// Cloud Admin's first page (`apps/web/src/routes/(ops)/cloud/`): running the hosted service.
pub const CLOUD_PATH: &str = "/cloud";

/// Where a signed-in person lands: their home dashboard when this hub's UI build has it, else
/// their account page.
pub(crate) fn landing(state: &crate::AppState) -> &'static str {
    landing_in(state.hub.ui.as_deref())
}

/// Where `subject` lands, by role (launch 1.4): the hosted service's staff, its operators
/// among them, on Cloud Admin, where each sees and changes what their permissions allow
/// (`crate::identity::authz`); everyone else on [`landing`].
pub(crate) fn landing_for(state: &crate::AppState, subject: &str) -> &'static str {
    let ui = state.hub.ui.as_deref();
    let admin = ui.is_some_and(|ui| ui.find(CLOUD_PATH).is_some());
    if admin && crate::identity::authz::http::on_staff(state, subject) {
        CLOUD_PATH
    } else {
        landing_in(ui)
    }
}

/// Where an account that was just made or claimed goes: the page that finishes it (username,
/// name, email; launch L12) when this hub's UI build has it, else the account page.
pub(crate) fn welcome(state: &crate::AppState) -> &'static str {
    let ui = state.hub.ui.as_deref();
    if ui.is_some_and(|ui| ui.find(crate::identity::model::WELCOME_PATH).is_some()) {
        crate::identity::model::WELCOME_PATH
    } else {
        "/account"
    }
}

/// The app's sign-up page, when this hub's UI build has it: every account says who its person is
/// there, an invite code too (ADR 0020); a hub built without the app keeps the sign-in page's form.
pub(crate) fn sign_up(state: &crate::AppState) -> Option<&'static str> {
    let page = crate::identity::onboarding::model::SIGN_UP_PATH;
    let ui = state.hub.ui.as_deref();
    ui.is_some_and(|ui| ui.find(page).is_some()).then_some(page)
}

/// The app's reset page, when this hub's UI build has it: password reset by email.
pub(crate) fn reset(ui: Option<&UiBuild>) -> Option<&'static str> {
    let page = crate::identity::onboarding::model::RESET_PATH;
    ui.is_some_and(|ui| ui.find(page).is_some()).then_some(page)
}

/// [`landing`], for the build `ui` (none on a hub built without the UI).
pub(crate) fn landing_in(ui: Option<&UiBuild>) -> &'static str {
    let home = ui.is_some_and(|ui| ui.find(HOME_PATH).is_some());
    if home { HOME_PATH } else { "/account" }
}

pub use http::{serve, worker};

/// The environment variable that names the UI's build over the config's.
pub const UI_ENV: &str = "DEVAGOTCHI_HUB_UI";
/// The file every SvelteKit build of `apps/web/` has; a directory without it is not one.
pub const SHELL: &str = "shell.html";
/// Where a page's head goes (`apps/web/src/app.html`): the hub puts the page's discovery head here.
pub const HEAD_MARKER: &str = "<!--devagotchi:head-->";
/// Bounds on what is read into memory (G6).
pub const MAX_FILES: usize = 4096;
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;

/// The directory the UI is served from, over the embedded build: the environment's, else the
/// config's, else none (the embedded build, [`UiBuild::embedded`], when there is one).
pub fn choose(configured: Option<String>, from_env: Option<String>) -> Option<String> {
    from_env
        .map(|dir| dir.trim().to_string())
        .filter(|dir| !dir.is_empty())
        .or(configured)
}

/// The build the hub serves: the directory `dir` names when it checks out, else the one built
/// into this binary, else none. Each choice is logged with what it is.
pub fn load(dir: Option<&str>) -> Option<UiBuild> {
    if let Some(dir) = dir {
        match UiBuild::open(Path::new(dir)) {
            Ok(build) => {
                tracing::info!(target: "hub", announce = true,
                    "devagotchi hub: serving the UI ({} files in {dir})",
                    build.len()
                );
                return Some(build);
            }
            Err(error) => {
                tracing::warn!(target: "hub", announce = true, "devagotchi hub: the UI in {dir} is off: {error}")
            }
        }
    }
    match UiBuild::embedded() {
        Ok(Some(build)) => {
            tracing::info!(target: "hub", announce = true,
                "devagotchi hub: serving the UI built into this binary ({} files)",
                build.len()
            );
            Some(build)
        }
        Ok(None) => {
            tracing::warn!(target: "hub", announce = true,
                "devagotchi hub: this build has no UI: build apps/web/ (npm run build) and rebuild with DEVAGOTCHI_UI_EMBED=<apps/web/build>, or set DEVAGOTCHI_HUB_UI"
            );
            None
        }
        Err(error) => {
            tracing::warn!(target: "hub", announce = true, "devagotchi hub: the UI built into this binary is off: {error}");
            None
        }
    }
}

/// One file of the build.
pub struct File {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
    /// For a page: the CSP sources of its inline scripts (`'sha256-…'`).
    pub script_hashes: Vec<String>,
}

impl File {
    /// The file `name` with `bytes`: its type by its extension, and a page's script hashes.
    fn of(name: &str, bytes: Vec<u8>) -> Self {
        let content_type = content_type(name);
        let script_hashes = if content_type.starts_with("text/html") {
            inline_script_hashes(&String::from_utf8_lossy(&bytes))
        } else {
            Vec::new()
        };
        Self {
            bytes,
            content_type,
            script_hashes,
        }
    }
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
                format!("no {SHELL}: not a build of apps/web/ (run `npm run build` in apps/web/)"),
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
                files.insert(key, File::of(&name, bytes));
            }
        }
        Ok(Self { files })
    }

    /// The build embedded in this binary (`build.rs`, `DEVAGOTCHI_UI_EMBED`, [`Embedded`]):
    /// `None` when it was built without one. Held to the same names, shell and bounds as
    /// [`UiBuild::open`].
    pub fn embedded() -> BridgeResult<Option<Self>> {
        let files: Vec<(String, std::borrow::Cow<'static, [u8]>)> = Embedded::iter()
            .filter_map(|path| Embedded::get(&path).map(|file| (format!("/{path}"), file.data)))
            .collect();
        if files.is_empty() {
            return Ok(None);
        }
        let table: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(key, bytes)| (key.as_str(), bytes.as_ref()))
            .collect();
        Self::from_table(&table).map(Some)
    }

    /// A build from its files by served path (`/connect.html`).
    pub fn from_table(table: &[(&str, &[u8])]) -> BridgeResult<Self> {
        let refused =
            |why: String| BridgeError::new("invalid_ui_build", format!("embedded UI: {why}"));
        let mut files = BTreeMap::new();
        let mut total = 0u64;
        for (key, bytes) in table {
            let name = key.rsplit('/').next().unwrap_or_default();
            if !key.starts_with('/') || !key.split('/').skip(1).all(servable) {
                return Err(refused(format!("{key}: a name the hub will not serve")));
            }
            total += bytes.len() as u64;
            if files.len() >= MAX_FILES || total > MAX_BYTES {
                return Err(refused(format!(
                    "more than {MAX_FILES} files or {MAX_BYTES} bytes"
                )));
            }
            files.insert(key.to_string(), File::of(name, bytes.to_vec()));
        }
        if !files.contains_key(&format!("/{SHELL}")) {
            return Err(refused(format!("no {SHELL}: not a build of apps/web/")));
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
