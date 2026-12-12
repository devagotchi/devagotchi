//! `required_text`: every file in scope holds these texts, as written, in this order. It says
//! what a file must be, where `forbidden_text` says what it must not hold: `shape.front-door`
//! holds every domain's front door to its four sections. One finding per file, naming the first
//! text that is missing, or that comes before one listed ahead of it.

use super::Finding;
use crate::tree::{Scope, Tree};

pub fn run(tree: &Tree, scope: &Scope, texts: &[String]) -> Result<Vec<Finding>, String> {
    let mut found = Vec::new();
    for path in tree.files().filter(|path| scope.contains(path)) {
        let bytes = tree.read(path)?;
        let text = String::from_utf8_lossy(&bytes);
        let mut from = 0;
        for wanted in texts {
            match text[from..].find(wanted.as_str()) {
                Some(at) => from += at + wanted.len(),
                None => {
                    let problem = if text.contains(wanted.as_str()) {
                        "out of order"
                    } else {
                        "missing"
                    };
                    found.push(
                        Finding::new(path)
                            .with("text", wanted.as_str())
                            .with("problem", problem),
                    );
                    break;
                }
            }
        }
    }
    Ok(found)
}
