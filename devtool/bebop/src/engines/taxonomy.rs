//! `taxonomy`: every document has its place, as the repository's `taxonomy.toml` names the
//! places (ADR 0034, proposed 2026-12-23, `crate::taxonomy`). In the taxonomy's root only its
//! own files and folders sit: its categories and the folders that keep their own shape. A
//! category holds its card and its standard sub-folders, nothing else; a sub-folder holds
//! documents named as its kind names them (kebab-case; dated for research; a dated name only
//! where its kind keeps dates), and folders only when its kind is nested. Every folder has its
//! card (`README.md`), except the folders that keep their own shape and the verbatim ones. And
//! every code folder the taxonomy's `units` match is one category's code, or split among the
//! categories that name folders inside it; every path a category names exists. One finding per
//! file or folder, naming every problem with its fix.

use std::collections::BTreeMap;

use super::{Finding, is_kebab, markdown};
use crate::taxonomy::Taxonomy;
use crate::tree::{self, Scope, Tree};

pub fn run(tree: &Tree, scope: &Scope, file: &str) -> Result<Vec<Finding>, String> {
    let taxonomy = Taxonomy::read(tree, file)?;
    let mut problems: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut add = |path: &str, problem: String| {
        problems.entry(path.to_owned()).or_default().push(problem);
    };
    let root = taxonomy.root.as_str();
    let categories: Vec<&str> = taxonomy
        .categories
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    let kinds: Vec<&str> = taxonomy.kinds.iter().map(|k| k.folder.as_str()).collect();
    for path in tree.child_files(root) {
        let name = tree::name(path);
        if !taxonomy.files.iter().any(|f| f == name) {
            add(
                path,
                format!(
                    "`{name}` sits directly in `{root}/`, where only {} do: move it into the \
                     sub-folder of its category, `{root}/<category>/<{}>/`",
                    taxonomy.files.join(", "),
                    kinds.join(" | ")
                ),
            );
        }
    }
    for dir in tree.child_dirs(root) {
        let name = tree::name(dir);
        if taxonomy.category(name).is_none() && !taxonomy.is_own_shape(dir) {
            add(
                dir,
                format!(
                    "`{name}` is not a category of `{file}` ({}): move its documents into the \
                     category whose code they govern, or add the category there",
                    categories.join(", ")
                ),
            );
        }
    }
    for category in &categories {
        let folder = format!("{root}/{category}");
        if !tree.is_dir(&folder) {
            add(
                &folder,
                format!(
                    "the category `{category}` has no folder: make `{folder}/` and run `bebop \
                     map`, which writes its card"
                ),
            );
        }
    }
    let inside = format!("{root}/");
    for dir in tree
        .dirs()
        .filter(|dir| dir.starts_with(&inside))
        .filter(|dir| !taxonomy.is_own_shape(dir))
    {
        let verbatim_inside = taxonomy.is_verbatim(dir)
            && !taxonomy
                .verbatim
                .iter()
                .chain(&taxonomy.template)
                .any(|v| v == dir);
        if verbatim_inside {
            continue;
        }
        if !taxonomy.is_verbatim(dir) && !tree.is_file(&Taxonomy::card(dir)) {
            add(
                dir,
                "it has no card: run `bebop map`, which writes `README.md` with the list of what \
                 the folder holds"
                    .to_owned(),
            );
        }
        let Some(place) = taxonomy.place(dir) else {
            continue;
        };
        match place.kind {
            None if place.rest.is_empty() => {
                for file in tree.child_files(dir) {
                    if tree::name(file) != "README.md" {
                        add(
                            file,
                            format!(
                                "it sits directly in the category `{}`: move it into the \
                                 sub-folder for what it is ({})",
                                place.category,
                                kinds.join(", ")
                            ),
                        );
                    }
                }
            }
            None => add(
                dir,
                format!(
                    "`{}` is not one of the standard sub-folders ({}): move its documents into \
                     the one for what each is",
                    place.rest,
                    kinds.join(", ")
                ),
            ),
            Some(kind) => {
                let Some(standard) = taxonomy.kind(kind) else {
                    continue;
                };
                if !place.rest.is_empty() && !standard.nested && !taxonomy.is_verbatim(dir) {
                    add(
                        dir,
                        format!(
                            "`{kind}/` holds documents, not folders: move what is in `{}` up \
                             into `{kind}/`",
                            place.rest
                        ),
                    );
                }
                if taxonomy.is_verbatim(dir) {
                    continue;
                }
                for file in tree.child_files(dir) {
                    let name = tree::name(file);
                    if name != "README.md"
                        && let Some(problem) = naming(name, standard)
                    {
                        add(file, problem);
                    }
                }
            }
        }
    }
    for pattern in &taxonomy.units {
        let glob = tree::glob(pattern)?.compile_matcher();
        for dir in tree.dirs().filter(|dir| glob.is_match(dir)) {
            let owners: Vec<&str> = taxonomy
                .owners(dir)
                .iter()
                .map(|c| c.name.as_str())
                .collect();
            if owners.len() > 1 {
                add(
                    dir,
                    format!(
                        "it is the code of {} categories ({}) in `{file}`: name it in one",
                        owners.len(),
                        owners.join(", ")
                    ),
                );
            } else if owners.is_empty() && !taxonomy.split_below(dir) {
                add(
                    dir,
                    format!(
                        "it belongs to no category: add it to the `code` of the category whose \
                         documents govern it, in `{file}`"
                    ),
                );
            }
        }
    }
    for category in &taxonomy.categories {
        for code in &category.code {
            let code = code.trim_end_matches('/');
            if !tree.is_dir(code) && !tree.is_file(code) {
                add(
                    file,
                    format!(
                        "the category `{}` names `{code}` as its code, and nothing is there: \
                         correct or remove it",
                        category.name
                    ),
                );
            }
        }
    }
    Ok(problems
        .into_iter()
        .filter(|(path, _)| path == file || scope.contains(path))
        .map(|(path, list)| Finding::new(&path).with("problem", list.join("; ")))
        .collect())
}

/// What is wrong with a document's name in a sub-folder of `kind`.
fn naming(name: &str, kind: &crate::taxonomy::Kind) -> Option<String> {
    let stem = name.split('.').next().unwrap_or(name);
    let dated = dated(stem);
    if kind.numbered {
        return None;
    }
    if kind.dated {
        return match dated {
            Some(rest) if is_kebab(rest) => None,
            _ => Some(format!(
                "`{name}` is not named `YYYY-MM-DD-<subject>.md`: in `{}/` the name starts with \
                 the date the research was made",
                kind.folder
            )),
        };
    }
    if let Some(rest) = dated
        && !kind.keeps_dates
    {
        return Some(format!(
            "`{name}` starts with a date, which only research is named by: rename it \
             `{rest}.md`, or move it to research if it is research"
        ));
    }
    let words = dated.unwrap_or(stem);
    (!is_kebab(words))
        .then(|| format!("`{name}` is not kebab-case (lowercase words joined by `-`): rename it"))
}

/// The rest of `stem` after a `YYYY-MM-DD-` prefix.
fn dated(stem: &str) -> Option<&str> {
    let (date, rest) = (stem.get(..10)?, stem.get(11..)?);
    (markdown::is_date(date) && stem.as_bytes().get(10) == Some(&b'-')).then_some(rest)
}
