//! The decision records as the generated pages list them: every record of a numbered kind, by
//! number, with its title, status, the sentence it decides, the category that holds it and the
//! categories it governs (read from its front matter, `crate::engines::markdown`).

use super::page::relative;
use crate::engines::markdown;
use crate::taxonomy::Taxonomy;
use crate::tree::{self, Tree};

/// One decision record.
#[derive(Debug, Clone)]
pub(crate) struct Decision {
    /// Its path from the repository root.
    pub path: String,
    pub number: String,
    pub title: String,
    pub status: String,
    pub decides: String,
    /// The category whose folder holds it.
    pub home: String,
    /// The categories its `categories` names (every category for the taxonomy's `every`).
    pub governs: Vec<String>,
    /// Its `categories` names the taxonomy's `every`.
    pub everywhere: bool,
}

/// Every decision record, by number.
pub(crate) fn decisions(tree: &Tree, taxonomy: &Taxonomy) -> Result<Vec<Decision>, String> {
    let mut found = Vec::new();
    for category in &taxonomy.categories {
        for kind in taxonomy.kinds.iter().filter(|k| k.numbered) {
            let folder = format!("{}/{}/{}", taxonomy.root, category.name, kind.folder);
            for path in tree.child_files(&folder) {
                let name = tree::name(path);
                if !name.ends_with(".md") || name == "README.md" {
                    continue;
                }
                let text = markdown::lf(&tree.read(path)?);
                let fields = markdown::front_matter(&text).unwrap_or_default();
                let field = |key: &str| fields.get(key).cloned().unwrap_or_default();
                let named = field("categories");
                let mut governs: Vec<String> = named
                    .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
                    .filter(|word| !word.is_empty())
                    .map(str::to_owned)
                    .collect();
                let everywhere = governs.contains(&taxonomy.every);
                if everywhere {
                    governs = taxonomy.categories.iter().map(|c| c.name.clone()).collect();
                }
                found.push(Decision {
                    path: path.to_owned(),
                    number: name.split('-').next().unwrap_or(name).to_owned(),
                    title: markdown::title(&text).unwrap_or(name).to_owned(),
                    status: field("status"),
                    decides: field("decides"),
                    home: category.name.clone(),
                    governs,
                    everywhere,
                });
            }
        }
    }
    found.sort_by(|a, b| a.number.cmp(&b.number).then(a.path.cmp(&b.path)));
    Ok(found)
}

/// A decision's line, its link `target`: `- [title](target): status. What it decides.`
pub(crate) fn line(decision: &Decision, target: &str) -> String {
    let decides = if decision.decides.is_empty() {
        String::new()
    } else {
        format!(" {}", decision.decides)
    };
    format!(
        "- [{}]({target}): {}.{decides}",
        decision.title, decision.status
    )
}

/// A decision's line as seen from the folder `from`.
pub(crate) fn line_from(from: &str, decision: &Decision) -> String {
    line(decision, &relative(from, &decision.path))
}
