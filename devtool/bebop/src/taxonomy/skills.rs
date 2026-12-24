//! The Agent Skills the taxonomy names (POA&M 265 and 266; the format is the Agent Skills
//! specification, <https://agentskills.io/specification>): the folders `bebop map` writes each
//! skill into, what a category's skill is named and lists, and the skills whose body is a
//! document. Names and descriptions are held to the specification's limits when the file is
//! read, so a skill that a client would refuse is never written.

use std::collections::BTreeSet;

use serde::Deserialize;

use super::{Category, Kind};

/// A skill's name holds at most this many characters (the specification's limit).
pub const NAME_MAX: usize = 64;
/// A skill's description holds at most this many characters (the specification's limit).
pub const DESCRIPTION_MAX: usize = 1024;

/// `[skills]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skills {
    /// The folders each skill is written into, the same bytes in each: one per AI client that
    /// reads skills from the repository. All sit at one depth, so one text's links resolve from
    /// each.
    pub folders: Vec<String>,
    /// A category's skill is named this, then the category's name.
    pub per_category: String,
    /// The kinds a category's skill lists after its decisions, in this order.
    pub lists: Vec<String>,
    /// The statuses of a current document (ADR 0035 point 6): a decision or a listed document
    /// with one of them, or with no status, is listed in its place; any other is listed apart.
    pub current: Vec<String>,
    /// What a category's skill says to read first, in order: a line of Markdown each, whose
    /// links are paths from the repository root.
    pub reading: Vec<String>,
    /// The skills whose body is a document of the repository.
    #[serde(default)]
    pub documents: Vec<DocumentSkill>,
}

/// A skill whose body is a document, its links made from the skill's folder.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentSkill {
    pub name: String,
    /// The document, from the repository root.
    pub source: String,
    /// When to use it, which is what a client chooses the skill by.
    pub description: String,
}

impl Skills {
    /// The name of the skill of the category `category`.
    pub fn of_category(&self, category: &str) -> String {
        format!("{}{category}", self.per_category)
    }

    /// The folder `name` is written into under `folder`.
    pub fn folder(folder: &str, name: &str) -> String {
        format!("{folder}/{name}")
    }

    pub(super) fn problems(&self, categories: &[Category], kinds: &[Kind]) -> Vec<String> {
        let mut problems = Vec::new();
        if self.folders.is_empty()
            || self
                .folders
                .iter()
                .any(|f| f.trim().is_empty() || f.ends_with('/'))
        {
            problems.push(
                "skills.folders: at least one folder from the repository root, no `/` behind"
                    .to_owned(),
            );
        }
        let depths: BTreeSet<usize> = self.folders.iter().map(|f| f.split('/').count()).collect();
        if depths.len() > 1 {
            problems.push(
                "skills.folders: every folder sits at the same depth, so one text's links \
                 resolve from each"
                    .to_owned(),
            );
        }
        for list in &self.lists {
            match kinds.iter().find(|k| &k.folder == list) {
                Some(kind) if kind.numbered || kind.nested => problems.push(format!(
                    "skills.lists: `{list}` is listed whole by a skill already, or holds folders"
                )),
                Some(_) => {}
                None => problems.push(format!("skills.lists: `{list}` is not a kind")),
            }
        }
        if self.current.is_empty() || self.current.iter().any(|s| s.trim().is_empty()) {
            problems.push("skills.current: at least one status, none empty".to_owned());
        }
        if self.reading.is_empty() {
            problems.push("skills.reading: at least one line".to_owned());
        }
        let mut names: Vec<String> = categories
            .iter()
            .map(|c| self.of_category(&c.name))
            .collect();
        for document in &self.documents {
            if document.source.trim().is_empty() {
                problems.push(format!("skills.documents.{}: no source", document.name));
            }
            if let Some(problem) = description_problem(&document.description) {
                problems.push(format!("skills.documents.{}: {problem}", document.name));
            }
            names.push(document.name.clone());
        }
        let mut seen = BTreeSet::new();
        for name in &names {
            if let Some(problem) = name_problem(name) {
                problems.push(format!("skills: {problem}"));
            }
            if !seen.insert(name) {
                problems.push(format!("skills: `{name}` is named twice"));
            }
        }
        problems
    }
}

/// What keeps `name` from being a skill's name: at most 64 characters, lowercase letters,
/// digits and hyphens, no hyphen first, last or twice in a row.
pub fn name_problem(name: &str) -> Option<String> {
    let fits = !name.is_empty()
        && name.chars().count() <= NAME_MAX
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--");
    (!fits).then(|| {
        format!(
            "`{name}` is not a skill's name: at most {NAME_MAX} lowercase letters, digits and \
             single hyphens, neither first nor last"
        )
    })
}

/// What keeps `description` from being a skill's description: 1 to 1024 characters.
pub fn description_problem(description: &str) -> Option<String> {
    let count = description.trim().chars().count();
    (count == 0 || count > DESCRIPTION_MAX).then(|| {
        format!("a description holds 1 to {DESCRIPTION_MAX} characters, and this one {count}")
    })
}
