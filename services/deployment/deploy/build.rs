//! The deploy view, built into the crate when the UI's build is named: `DEVAGOTCHI_UI_EMBED`
//! (the folder `npm run build` writes, `apps/web/build`, as the hub embeds its UI: apps/hub/build.rs)
//! holding `views/deploy.html`, the single-file view `npm run build` makes beside the app. Without
//! it the crate carries none, and the view answers that it is missing, never something else.

use std::path::PathBuf;

const EMBED_ENV: &str = "DEVAGOTCHI_UI_EMBED";
const VIEW: &str = "views/deploy.html";

fn main() {
    println!("cargo:rerun-if-env-changed={EMBED_ENV}");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let view = std::env::var_os(EMBED_ENV)
        .map(PathBuf::from)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(|dir| dir.join(VIEW));
    let text = match view {
        Some(path) => {
            println!("cargo:rerun-if-changed={}", path.display());
            std::fs::read_to_string(&path).unwrap_or_else(|error| {
                panic!(
                    "{EMBED_ENV} names a UI build without {VIEW} ({}: {error}); build apps/web/ (npm run build) first",
                    path.display()
                )
            })
        }
        None => String::new(),
    };
    std::fs::write(out.join("deploy-view.html"), text).expect("OUT_DIR is writable");
}
