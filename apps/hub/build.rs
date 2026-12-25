//! The migrations are embedded at compile time (`sqlx::migrate!`); a new or changed file there
//! rebuilds this crate.
//!
//! The UI's build (`apps/web/build`, from `npm run build`) is embedded too, by `rust-embed`
//! (`web/ui_build`), when `DEVAGOTCHI_UI_EMBED` names it: every way of installing the hub then
//! serves its screens, the approval screen first, with nothing to copy beside the binary (as
//! the font pack, DOC1c). The release, the hub image and CI's e2e set it after building `apps/web/`.
//! This checks the directory and hands `rust-embed` its folder in [`FOLDER_ENV`]: the build it
//! names, else an empty folder of its own, so a plain `cargo build` without a built `apps/web/`
//! compiles and embeds nothing. A directory that is not a build of `apps/web/` stops the build with
//! what to do. A release build carries the files; a debug build reads that folder from disk
//! when the hub starts (`rust-embed`'s default), so a fresh `npm run build` shows on a restart.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

/// The variable that names the UI build to embed.
const EMBED_ENV: &str = "DEVAGOTCHI_UI_EMBED";
/// The folder `rust-embed` embeds (`#[folder = "$DEVAGOTCHI_UI_EMBEDDED_DIR"]`), always set.
const FOLDER_ENV: &str = "DEVAGOTCHI_UI_EMBEDDED_DIR";
/// The file every build of `apps/web/` has (`web/ui_build` `SHELL`).
const SHELL: &str = "shell.html";

fn main() {
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-env-changed={EMBED_ENV}");
    // The build's name, as `apps/devagotchi/build.rs` reads it: what the hub's About says
    // and which app (release or dev) its manifest installs (dev build and diagnostics, D3).
    println!("cargo:rerun-if-env-changed=DEVAGOTCHI_BUILD");
    let build = env::var("DEVAGOTCHI_BUILD")
        .ok()
        .filter(|build| !build.trim().is_empty())
        .unwrap_or_else(|| "dev".to_owned());
    println!("cargo:rustc-env=DEVAGOTCHI_BUILD={}", build.trim());
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let folder = match env::var(EMBED_ENV)
        .ok()
        .filter(|dir| !dir.trim().is_empty())
    {
        Some(dir) => checked(Path::new(dir.trim())),
        None => {
            let none = out.join("ui-none");
            fs::create_dir_all(&none).expect("create the empty UI folder");
            none
        }
    };
    println!("cargo:rustc-env={FOLDER_ENV}={}", folder.display());
}

/// `dir`, checked to be a build of `apps/web/` and watched for new files (a changed file rebuilds
/// through the `include_bytes!` `rust-embed` writes for it).
fn checked(dir: &Path) -> PathBuf {
    let dir = dir.canonicalize().unwrap_or_else(|error| {
        panic!(
            "{EMBED_ENV}={}: {error}; run `npm run build` in apps/web/ first, or unset it to embed no UI",
            dir.display()
        )
    });
    if !dir.join(SHELL).is_file() {
        panic!(
            "{EMBED_ENV}={}: no {SHELL}, so not a build of apps/web/; run `npm run build` in apps/web/ and name its build/ directory",
            dir.display()
        );
    }
    let mut pending = vec![dir.clone()];
    while let Some(folder) = pending.pop() {
        println!("cargo:rerun-if-changed={}", folder.display());
        let entries = fs::read_dir(&folder)
            .unwrap_or_else(|error| panic!("{EMBED_ENV}: {}: {error}", folder.display()));
        for entry in entries {
            let path = entry
                .unwrap_or_else(|error| panic!("{EMBED_ENV}: {error}"))
                .path();
            if path.is_dir() {
                pending.push(path);
            }
        }
    }
    // A Windows `\\?\` prefix from `canonicalize` reads fine to `rust-embed`, but keep the
    // plain form where there is one, for the messages that name it.
    let shown = dir.display().to_string();
    match shown.strip_prefix(r"\\?\") {
        Some(plain) if !plain.starts_with("UNC") => PathBuf::from(plain),
        _ => dir,
    }
}
