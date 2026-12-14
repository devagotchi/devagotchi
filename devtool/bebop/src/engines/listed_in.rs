//! `listed_in`: every file in scope is listed where the repository lists its kind. A listing
//! is a file and a text, with `{folder}` standing for the name of the folder that holds the
//! file in scope: `shape.typed-api-listed` holds each domain's `http.rs` to its line in
//! `api::domains()` (`crate::{folder}::http::ENDPOINTS`) and its arm in api-codegen's registry
//! (`"{folder}" =>`). One finding per file, naming the first listing that lacks it. A listing's
//! file that does not exist stops the check: the rule names a file the tree no longer has.

use super::Finding;
use crate::rules::Listing;
use crate::tree::{self, Scope, Tree};

pub fn run(tree: &Tree, scope: &Scope, listings: &[Listing]) -> Result<Vec<Finding>, String> {
    let mut lists = Vec::new();
    for listing in listings {
        if !tree.is_file(&listing.file) {
            return Err(format!(
                "listed_in: {} does not exist; the rule names a file the tree no longer has",
                listing.file
            ));
        }
        let text = String::from_utf8_lossy(&tree.read(&listing.file)?).into_owned();
        lists.push((listing, text));
    }
    let mut found = Vec::new();
    for path in tree.files().filter(|path| scope.contains(path)) {
        let folder = tree::name(tree::parent(path));
        for (listing, list) in &lists {
            let wanted = listing.text.replace("{folder}", folder);
            if !list.contains(&wanted) {
                found.push(
                    Finding::new(path)
                        .with("folder", folder)
                        .with("listing", listing.file.as_str())
                        .with("text", wanted),
                );
                break;
            }
        }
    }
    Ok(found)
}
