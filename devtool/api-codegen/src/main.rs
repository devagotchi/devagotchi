//! `api-codegen`: write the UI's typed API client from the hub's Rust (`apps/web/src/api/generated/`).
//! `api-codegen --check` writes nothing and fails, naming the stale files, when any differs.

use std::process::ExitCode;

fn main() -> ExitCode {
    let root = devagotchi_api_codegen::root();
    let check = std::env::args().skip(1).any(|arg| arg == "--check");
    let result = if check {
        devagotchi_api_codegen::stale(&root).map(|stale| {
            if stale.is_empty() {
                println!("api-codegen: the generated client is up to date");
                true
            } else {
                for path in &stale {
                    eprintln!("api-codegen: {} differs from the Rust", path.display());
                }
                eprintln!(
                    "api-codegen: run `cargo run -p devagotchi-api-codegen` and commit the result"
                );
                false
            }
        })
    } else {
        devagotchi_api_codegen::generate().and_then(|files| {
            for file in &files {
                let path = root.join(&file.path);
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)
                        .map_err(|error| format!("{}: {error}", dir.display()))?;
                }
                std::fs::write(&path, &file.text)
                    .map_err(|error| format!("{}: {error}", path.display()))?;
                println!("api-codegen: wrote {}", file.path.display());
            }
            Ok(true)
        })
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("api-codegen: {error}");
            ExitCode::from(2)
        }
    }
}
