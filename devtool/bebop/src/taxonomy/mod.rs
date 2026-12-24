//! The taxonomy of the documents' folder (ADR 0034): its categories, the
//! standard sub-folders every category holds its documents in, the code each category
//! governs and the Agent Skills made from them (`skills`), read from the repository's own
//! `taxonomy.toml`.
//!
//! # Owns
//!
//! The shape of `taxonomy.toml` and its reading. Nothing in bebop's code names a category, a
//! kind of document, a skill or the product: they are the file's, so another repository (or a
//! white-label copy of this one) brings its own.
//!
//! # Serves
//!
//! [`Taxonomy::read`] and the questions the docs engines and the map ask of it: where a path
//! sits ([`Taxonomy::place`]), which folders keep a shape of their own, and which category's
//! code a folder is.
//!
//! # Settings
//!
//! None: the file is the setting. Each engine that reads it names it in its rule's `[check]`
//! (`taxonomy = "<path>"`).
//!
//! # Depends on
//!
//! `crate::tree` (to read the file), `crate::engines::is_kebab` and `toml`.

pub mod skills;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::tree::Tree;

/// `taxonomy.toml`, read.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Taxonomy {
    /// The folder the taxonomy governs, from the repository root.
    pub root: String,
    /// The files that may sit directly in the root.
    pub files: Vec<String>,
    /// Folders directly in the root that keep a shape of their own, checked elsewhere.
    #[serde(default)]
    pub own_shape: Vec<String>,
    /// Folders (from the repository root) kept as they are: a template or data a document uses.
    #[serde(default)]
    pub verbatim: Vec<String>,
    /// The domain template `bebop new domain` copies, kept as it is (as `verbatim` is).
    #[serde(default)]
    pub template: Option<String>,
    /// The word a decision's `areas` uses to say it governs every category.
    pub every: String,
    /// The standard sub-folders, in the order a card lists them.
    pub kinds: Vec<Kind>,
    /// The categories, in the order the index lists them.
    pub categories: Vec<Category>,
    /// Globs of the code folders each of which is one category's code (or split among the
    /// categories that name folders inside it).
    #[serde(default)]
    pub units: Vec<String>,
    /// The Agent Skills `bebop map` writes from the taxonomy; none when absent.
    #[serde(default)]
    pub skills: Option<skills::Skills>,
}

/// One standard sub-folder of a category.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    /// Its folder name, the same in every category.
    pub folder: String,
    /// Its card's heading, after the category's.
    pub title: String,
    /// What it holds, in a sentence.
    pub holds: String,
    /// The statuses a document in it may have; empty when its documents need no front matter.
    #[serde(default)]
    pub statuses: Vec<String>,
    /// The `type` values a document in it may say.
    #[serde(default)]
    pub types: Vec<String>,
    /// Its documents are numbered records, `NNNN-<kebab-case>.md`, each number used once in
    /// the whole root.
    #[serde(default)]
    pub numbered: bool,
    /// Its documents are named `YYYY-MM-DD-<kebab-case>.md`.
    #[serde(default)]
    pub dated: bool,
    /// Dated names may stay here (the history of what was dated).
    #[serde(default)]
    pub keeps_dates: bool,
    /// It may hold folders of its own (a group kept together).
    #[serde(default)]
    pub nested: bool,
}

/// One category.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Category {
    /// Its folder name.
    pub name: String,
    /// Its card's heading.
    pub title: String,
    /// What it holds, in a sentence.
    pub holds: String,
    /// The code it governs: folders or files from the repository root.
    #[serde(default)]
    pub code: Vec<String>,
}

/// Where a path inside the root sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place<'a> {
    /// The category's folder name.
    pub category: &'a str,
    /// The sub-folder's name, when the path is it or below it.
    pub kind: Option<&'a str>,
    /// What follows the sub-folder (empty for the sub-folder itself), or what follows the
    /// category when the path is directly in it.
    pub rest: &'a str,
}

impl Taxonomy {
    /// The taxonomy in `path` of `tree`, checked for what bebop needs of it.
    pub fn read(tree: &Tree, path: &str) -> Result<Taxonomy, String> {
        let bytes = tree.read(path)?;
        Taxonomy::parse(path, &String::from_utf8_lossy(&bytes))
    }

    /// The taxonomy in `text`, read from `path`.
    pub fn parse(path: &str, text: &str) -> Result<Taxonomy, String> {
        let taxonomy: Taxonomy = toml::from_str(text).map_err(|e| format!("{path}: {e}"))?;
        let problems = taxonomy.problems();
        if problems.is_empty() {
            Ok(taxonomy)
        } else {
            Err(format!("{path}: {}", problems.join("; ")))
        }
    }

    fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.root.trim().is_empty() || self.root.ends_with('/') {
            problems.push("root: a folder from the repository root, no `/` behind".to_owned());
        }
        if self.every.trim().is_empty() {
            problems.push("every: empty".to_owned());
        }
        let mut seen = BTreeSet::new();
        for name in self
            .categories
            .iter()
            .map(|c| c.name.as_str())
            .chain(self.kinds.iter().map(|k| k.folder.as_str()))
            .chain(self.own_shape.iter().map(String::as_str))
        {
            if !crate::engines::is_kebab(name) {
                problems.push(format!("`{name}` is not a kebab-case folder name"));
            }
            if !seen.insert(name) {
                problems.push(format!("`{name}` is named twice"));
            }
        }
        if self.categories.is_empty() || self.kinds.is_empty() {
            problems.push("categories and kinds: each needs at least one".to_owned());
        }
        for kind in &self.kinds {
            if !kind.numbered && kind.statuses.is_empty() != kind.types.is_empty() {
                problems.push(format!(
                    "kinds.{}: statuses and kinds come together (both, or neither)",
                    kind.folder
                ));
            }
            if kind.numbered && kind.statuses.is_empty() {
                problems.push(format!(
                    "kinds.{}: a numbered kind needs its statuses",
                    kind.folder
                ));
            }
        }
        if let Some(skills) = &self.skills {
            problems.extend(skills.problems(&self.categories, &self.kinds));
        }
        problems
    }

    pub fn category(&self, name: &str) -> Option<&Category> {
        self.categories.iter().find(|c| c.name == name)
    }

    pub fn kind(&self, folder: &str) -> Option<&Kind> {
        self.kinds.iter().find(|k| k.folder == folder)
    }

    /// `<root>/<category>/…` as its category, sub-folder and rest; `None` for a path outside the
    /// root, directly in it, or in a folder of it that is no category.
    pub fn place<'a>(&self, path: &'a str) -> Option<Place<'a>> {
        let inside = path.strip_prefix(self.root.as_str())?.strip_prefix('/')?;
        let (category, below) = inside.split_once('/').unwrap_or((inside, ""));
        self.category(category)?;
        let (kind, rest) = match below.split_once('/') {
            Some((kind, rest)) => (Some(kind), rest),
            None if self.kind(below).is_some() => (Some(below), ""),
            None => (None, below),
        };
        Some(Place {
            category,
            kind,
            rest,
        })
    }

    /// The path is a verbatim folder or below one.
    pub fn is_verbatim(&self, path: &str) -> bool {
        self.verbatim
            .iter()
            .chain(&self.template)
            .any(|v| within(path, v))
    }

    /// The path is a folder of the root that keeps its own shape, or below one.
    pub fn is_own_shape(&self, path: &str) -> bool {
        self.own_shape
            .iter()
            .any(|own| within(path, &format!("{}/{own}", self.root)))
    }

    /// The categories whose code is `folder` or a folder above it.
    pub fn owners(&self, folder: &str) -> Vec<&Category> {
        self.categories
            .iter()
            .filter(|c| {
                c.code
                    .iter()
                    .any(|code| within(folder, code.trim_end_matches('/')))
            })
            .collect()
    }

    /// Some category's code is inside `folder`: the folder is split among categories.
    pub fn split_below(&self, folder: &str) -> bool {
        let prefix = format!("{folder}/");
        self.categories
            .iter()
            .any(|c| c.code.iter().any(|code| code.starts_with(&prefix)))
    }

    /// The card of a folder: its `README.md`.
    pub fn card(folder: &str) -> String {
        format!("{folder}/README.md")
    }
}

/// `path` is `folder` or below it.
pub fn within(path: &str, folder: &str) -> bool {
    path == folder
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}
