//! `forbidden_text`: no file in scope holds one of the texts, as written (no pattern). A rule
//! keeps a call inside the domain that owns its question by scoping everywhere else, as
//! `boundary.hosting-through-the-seam` keeps `multi_tenant()` inside `tenancy/` and `config/`.
//! One finding per line that holds a text, with the line's number.

use super::Finding;
use crate::tree::{Scope, Tree};

pub fn run(tree: &Tree, scope: &Scope, texts: &[String]) -> Result<Vec<Finding>, String> {
    let mut found = Vec::new();
    for path in tree.files().filter(|path| scope.contains(path)) {
        let bytes = tree.read(path)?;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            if let Some(hit) = texts.iter().find(|wanted| line.contains(wanted.as_str())) {
                let mut finding = Finding::new(path)
                    .with("text", hit.as_str())
                    .with("line", (number + 1).to_string());
                finding.line = Some(number + 1);
                found.push(finding);
            }
        }
    }
    Ok(found)
}
