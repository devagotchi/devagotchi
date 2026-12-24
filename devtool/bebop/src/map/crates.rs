//! The crate map (POA&M 264): the generated block of the page `[check.crates]` names, a table
//! per layer in the order of the page's own layers table (its rows `` | `<layer>/` | ``). Each
//! member of the workspace's manifest, by folder, is linked to its front door (`src/lib.rs`,
//! else `src/main.rs`), with the first sentence of that file's `//!` docs and the category
//! whose `code` in the taxonomy governs its folder, linked to the category's card; a crate whose
//! folders the categories share names each of them.

use std::collections::BTreeMap;

use super::first_sentence;
use super::page::{Page, fill, kept, rebase, relative};
use crate::engines::markdown::{BEGIN, END};
use crate::rules::CrateMap;
use crate::taxonomy::{Category, Taxonomy};
use crate::tree::{self, Tree};

/// The members of the workspace `manifest` names, as folders from the repository root.
fn members(tree: &Tree, manifest: &str) -> Result<Vec<String>, String> {
    let text = String::from_utf8_lossy(&tree.read(manifest)?).into_owned();
    let table: toml::Table = toml::from_str(&text).map_err(|e| format!("{manifest}: {e}"))?;
    let members = table
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
        .ok_or_else(|| format!("{manifest} has no `[workspace] members` to map"))?;
    members
        .iter()
        .map(|m| {
            m.as_str()
                .map(|m| m.trim_end_matches('/').to_owned())
                .ok_or_else(|| format!("{manifest}: a member that is not a path: {m}"))
        })
        .collect()
}

/// The text of `page` outside its generated block.
fn outside_block(page: &str) -> String {
    match (page.find(BEGIN), page.find(END)) {
        (Some(begin), Some(end)) if begin < end => format!("{}{}", &page[..begin], &page[end..]),
        _ => page.to_owned(),
    }
}

/// The category cell of the crate in `member`: the categories whose code is its folder or
/// above it, or else those that name folders inside it.
fn categories(taxonomy: &Taxonomy, member: &str, from: &str) -> Option<String> {
    let link = |c: &&Category| {
        let card = Taxonomy::card(&format!("{}/{}", taxonomy.root, c.name));
        format!("[{}]({})", c.title, relative(from, &card))
    };
    let owners = taxonomy.owners(member);
    if !owners.is_empty() {
        return Some(owners.iter().map(link).collect::<Vec<_>>().join(", "));
    }
    let inside = format!("{member}/");
    let split: Vec<&Category> = taxonomy
        .categories
        .iter()
        .filter(|c| c.code.iter().any(|code| code.starts_with(&inside)))
        .collect();
    (!split.is_empty()).then(|| {
        format!(
            "by folder: {}",
            split.iter().map(link).collect::<Vec<_>>().join(", ")
        )
    })
}

/// One crate's row, seen from the folder `from`.
fn row(tree: &Tree, taxonomy: &Taxonomy, member: &str, from: &str) -> Result<String, String> {
    let door = ["lib.rs", "main.rs"]
        .iter()
        .map(|file| format!("{member}/src/{file}"))
        .find(|path| tree.is_file(path))
        .ok_or_else(|| {
            format!("the crate `{member}` has no front door: neither src/lib.rs nor src/main.rs")
        })?;
    let text = String::from_utf8_lossy(&tree.read(&door)?).into_owned();
    let mut said = rebase(&door, &first_sentence(&text), &|to| relative(from, to));
    if said.is_empty() {
        return Err(format!(
            "`{door}` says nothing of what the crate is: start it with `//! <what it is>.`"
        ));
    }
    if let Some(open) = said.strip_suffix(':') {
        said = format!("{open}.");
    }
    let category = categories(taxonomy, member, from).ok_or_else(|| {
        format!(
            "the crate `{member}` belongs to no category: name its folder in a category's `code`"
        )
    })?;
    Ok(format!(
        "| [`{member}`]({}) | {} | {category} |",
        relative(from, &door),
        said.replace('|', "\\|")
    ))
}

/// The page with its crate map regenerated.
pub(crate) fn page(tree: &Tree, taxonomy: &Taxonomy, spec: &CrateMap) -> Result<Page, Vec<String>> {
    let kept = kept(tree, &spec.page).map_err(|e| vec![e])?;
    if kept.is_empty() {
        return Err(vec![format!(
            "{}, the crate map's page, is missing: write it with its layers table and a \
             generated block",
            spec.page
        )]);
    }
    let members = members(tree, &spec.manifest).map_err(|e| vec![e])?;
    let from = tree::parent(&spec.page);
    let written = outside_block(&kept);
    let order: Vec<&str> = written
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split_once("/` |"))
        .map(|(layer, _)| layer)
        .collect();
    // Each layer's rows, by its row in the layers table; a row starts with its crate's folder.
    let mut layers: BTreeMap<usize, (&str, Vec<String>)> = BTreeMap::new();
    let mut problems = Vec::new();
    for member in &members {
        let layer = member.split('/').next().unwrap_or(member);
        let Some(at) = order.iter().position(|l| *l == layer) else {
            problems.push(format!(
                "{}: its layers table has no row `` | `{layer}/` | `` for the crate `{member}`: \
                 add the layer's row",
                spec.page
            ));
            continue;
        };
        match row(tree, taxonomy, member, from) {
            Ok(row) => layers.entry(at).or_insert((layer, Vec::new())).1.push(row),
            Err(problem) => problems.push(problem),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut body = vec![String::new()];
    for (layer, mut rows) in layers.into_values() {
        rows.sort();
        body.extend([
            format!("### `{layer}/`"),
            String::new(),
            "| Crate | What it is | Category |".to_owned(),
            "|---|---|---|".to_owned(),
        ]);
        body.extend(rows);
        body.push(String::new());
    }
    body.push(String::new());
    let fresh = fill(&spec.page, &kept, &body).map_err(|e| vec![e])?;
    Ok(Page {
        path: spec.page.clone(),
        kept,
        fresh,
    })
}
