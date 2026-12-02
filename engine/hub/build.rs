//! The migrations are embedded at compile time (`sqlx::migrate!`); a new or changed file there
//! rebuilds this crate.
//!
//! The UI's build (`ui/build`, from `npm run build`) is embedded too when `DEVAGOTCHI_UI_EMBED`
//! names it (`web/ui_build`): every way of installing the hub then serves its screens, the
//! approval screen first, with nothing to copy beside the binary (as the font pack, DOC1c). The
//! release, the hub image and CI's e2e set it after building `ui/`; a plain `cargo build`
//! leaves it unset and embeds nothing, and a directory that is not a build of `ui/` stops the
//! build with what to do. This writes `$OUT_DIR/ui_embedded.rs`: one `include_bytes!` per file.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

/// The variable that names the UI build to embed.
const EMBED_ENV: &str = "DEVAGOTCHI_UI_EMBED";
/// The file every build of `ui/` has (`web/ui_build` `SHELL`).
const SHELL: &str = "shell.html";

fn main() {
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-env-changed={EMBED_ENV}");
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let files = match env::var(EMBED_ENV)
        .ok()
        .filter(|dir| !dir.trim().is_empty())
    {
        Some(dir) => embedded(Path::new(dir.trim())),
        None => Vec::new(),
    };
    let mut table = String::from(
        "// Written by build.rs from DEVAGOTCHI_UI_EMBED: the UI build's files, by served path.\n\
         pub(super) static FILES: &[(&str, &[u8])] = &[\n",
    );
    for (key, path) in &files {
        table.push_str(&format!(
            "    ({key:?}, include_bytes!({:?})),\n",
            path.display().to_string()
        ));
    }
    table.push_str("];\n");
    fs::write(out.join("ui_embedded.rs"), table).expect("write ui_embedded.rs");
}

/// Every file under `dir`, by the path the hub serves it at (`/connect.html`), sorted.
fn embedded(dir: &Path) -> Vec<(String, PathBuf)> {
    let dir = dir.canonicalize().unwrap_or_else(|error| {
        panic!(
            "{EMBED_ENV}={}: {error}; run `npm run build` in ui/ first, or unset it to embed no UI",
            dir.display()
        )
    });
    if !dir.join(SHELL).is_file() {
        panic!(
            "{EMBED_ENV}={}: no {SHELL}, so not a build of ui/; run `npm run build` in ui/ and name its build/ directory",
            dir.display()
        );
    }
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files = Vec::new();
    let mut pending = vec![(dir.clone(), String::new())];
    while let Some((folder, prefix)) = pending.pop() {
        let entries = fs::read_dir(&folder)
            .unwrap_or_else(|error| panic!("{EMBED_ENV}: {}: {error}", folder.display()));
        for entry in entries {
            let entry = entry.unwrap_or_else(|error| panic!("{EMBED_ENV}: {error}"));
            let name = entry.file_name().to_string_lossy().into_owned();
            let key = format!("{prefix}/{name}");
            let path = entry.path();
            if path.is_dir() {
                println!("cargo:rerun-if-changed={}", path.display());
                pending.push((path, key));
            } else {
                files.push((key, path));
            }
        }
    }
    files.sort();
    files
}
