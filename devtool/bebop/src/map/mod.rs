//! The map: every domain of the hub, read from the tree, as one page a person or an AI reads
//! first (`docs/map.md`, the authoring framework's F2, `.ai/engine/plans/authoring-framework.md`).
//!
//! # Owns
//!
//! Nothing stored: the pages are generated, and CI checks they are current (`bebop map --check`,
//! and `the_map_is_current` in `tests/workspace.rs`), as it checks the UI's API client. Beside
//! the map, from the taxonomy the rule `cards_current` names: `cards` writes the generated block
//! of every folder's card under the taxonomy's root and of the root's own (ADR 0025, and ADR
//! 0034); `skills` the Agent Skills the taxonomy names (POA&M 265, 266); and `crates`, when the
//! rule names its page, the crate map (POA&M 264). They lend their pages to that rule's engine.
//!
//! # Serves
//!
//! [`pages`] (every generated page) and [`build`] (the map alone) to the command line
//! (`bebop map`). For each folder of `engine/hub/src/`: what its
//! front door says it is (the first line of its module docs), its files, the endpoints it
//! declares (`pub const …: Endpoint = Endpoint { name: "…"`), the MCP tools it serves
//! (`#[tool(name = "…"`), the tables its sources name (the tables the hub's database holds,
//! as the migrations of the hub, AgenticFF and the store leave them, found whole-word, in code
//! or in its docs) and its open baseline entries, rule by rule.
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `crate::checks` (the workspace and its rules), `crate::tree`,
//! `crate::engines::table_prefix`, which reads the migrations' tables for both,
//! `crate::engines::markdown`, which reads the documents for the cards and the skills, and
//! `crate::taxonomy`.

pub(crate) mod cards;
pub(crate) mod crates;
pub(crate) mod decisions;
pub(crate) mod page;
pub(crate) mod skills;

use std::collections::{BTreeMap, BTreeSet};

use crate::checks::{Broken, Workspace};
use crate::engines::table_prefix;
use crate::rules::{Check, CrateMap};
use crate::taxonomy::Taxonomy;
use crate::tree::Tree;

/// The page's path, from the repository root.
pub const PAGE: &str = "docs/map.md";
/// Where the hub's domains are.
const DOMAINS: &str = "engine/hub/src/";
/// The migrations whose tables the hub's database holds (`naming.table-prefix`'s scope).
const MIGRATIONS: [&str; 3] = [
    "engine/hub/migrations/",
    "agenticff/migrations/",
    "platform/store/migrations/",
];
/// The folders that compose domains and are not one (`shape.front-door`'s exclusions).
const WIRING: [&str; 6] = ["api", "cli", "serve", "store", "tests", "web"];

/// One folder of the hub, as the map shows it.
#[derive(Debug, Default)]
struct Domain {
    name: String,
    summary: String,
    files: BTreeSet<String>,
    endpoints: BTreeSet<String>,
    tools: BTreeSet<String>,
    tables: BTreeSet<String>,
    open: BTreeMap<String, usize>,
}

/// The values of `field = "…"` (or `field: "…"`) that follow each `marker` in `text`.
fn named_after(text: &str, marker: &str, field: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(marker) {
        rest = &rest[at + marker.len()..];
        let window = &rest[..rest.len().min(400)];
        if let Some(name_at) = window.find(field) {
            let after = &window[name_at + field.len()..];
            let after = after.trim_start_matches([' ', '=', ':']).trim_start();
            if let Some(quoted) = after.strip_prefix('"')
                && let Some(end) = quoted.find('"')
            {
                found.push(quoted[..end].to_owned());
            }
        }
    }
    found
}

/// The first sentence of a front door's module docs: its first paragraph, its wrapped lines
/// joined, up to the first full stop that ends a sentence.
fn first_sentence(text: &str) -> String {
    let paragraph: Vec<&str> = text
        .lines()
        .map_while(|line| line.strip_prefix("//!"))
        .map(str::trim)
        .take_while(|line| !line.is_empty())
        .collect();
    let joined = paragraph.join(" ");
    match joined.find(". ") {
        Some(at) => joined[..=at].to_owned(),
        None => joined,
    }
}

/// `sentence`, written in the file `from`, with each relative link made from the map's folder.
fn rebased(from: &str, sentence: &str) -> String {
    let folder = crate::tree::parent(PAGE);
    page::rebase(from, sentence, &|to| page::relative(folder, to))
}

/// Whether `word` appears in `text` with no identifier character on either side.
fn has_word(text: &str, word: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        !before.is_some_and(ident) && !after.is_some_and(ident)
    })
}

/// The tables the hub's database holds, applied in order: made, renamed, dropped (read as
/// `naming.table-prefix` reads them, `crate::engines::table_prefix`).
fn tables(workspace: &Workspace) -> Result<BTreeSet<String>, Broken> {
    let mut files: Vec<&str> = workspace
        .tree
        .files()
        .filter(|path| {
            MIGRATIONS.iter().any(|folder| path.starts_with(folder)) && path.ends_with(".sql")
        })
        .collect();
    files.sort_unstable();
    let made = table_prefix::made_tables(&workspace.tree, &files).map_err(Broken::one)?;
    Ok(made.into_keys().collect())
}

/// Each rule's open baseline entries, by the hub folder they are in.
fn open_entries(workspace: &Workspace) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut open: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for rule in &workspace.rules {
        let path = rule.baseline_path();
        let path = if path.is_absolute() {
            path
        } else {
            workspace.root.join(path)
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let entry = line.rsplit('\t').next().unwrap_or(line);
            if let Some(inside) = entry.strip_prefix(DOMAINS)
                && let Some(domain) = inside.split('/').next()
            {
                *open
                    .entry(domain.trim_end_matches(".rs").to_owned())
                    .or_default()
                    .entry(rule.id.clone())
                    .or_default() += 1;
            }
        }
    }
    open
}

/// One page `bebop map` writes: its path from the repository root and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    pub path: String,
    pub text: String,
}

/// Every page made from the taxonomy in `taxonomy_file`: its cards, its skills and, when
/// `crates` is given, the crate map; each with its text now and its text regenerated.
pub(crate) fn from_taxonomy(
    tree: &Tree,
    taxonomy_file: &str,
    crates: Option<&CrateMap>,
) -> Result<Vec<page::Page>, Vec<String>> {
    let taxonomy = Taxonomy::read(tree, taxonomy_file).map_err(|e| vec![e])?;
    let mut problems = Vec::new();
    let mut pages = Vec::new();
    let mut keep = |made: Result<Vec<page::Page>, Vec<String>>| match made {
        Ok(made) => pages.extend(made),
        Err(found) => problems.extend(found),
    };
    keep(cards::pages(tree, &taxonomy, taxonomy_file));
    keep(skills::pages(tree, &taxonomy, taxonomy_file));
    if let Some(crates) = crates {
        keep(crates::page(tree, &taxonomy, crates).map(|page| vec![page]));
    }
    if problems.is_empty() {
        Ok(pages)
    } else {
        Err(problems)
    }
}

/// Every page `bebop map` writes: the map, then every page made from the taxonomy that the
/// rule `cards_current` names (none when no rule names one).
pub fn pages(workspace: &Workspace) -> Result<Vec<Generated>, Broken> {
    let mut pages = vec![Generated {
        path: PAGE.to_owned(),
        text: build(workspace)?,
    }];
    let named = workspace.rules.iter().find_map(|rule| match &rule.check {
        Check::CardsCurrent { taxonomy, crates } => Some((taxonomy.clone(), crates.clone())),
        _ => None,
    });
    if let Some((file, crates)) = named {
        let made = from_taxonomy(&workspace.tree, &file, crates.as_ref()).map_err(Broken)?;
        pages.extend(made.into_iter().map(|page| Generated {
            path: page.path,
            text: page.fresh,
        }));
    }
    Ok(pages)
}

/// The map of the hub, as Markdown: the page `bebop map` writes.
pub fn build(workspace: &Workspace) -> Result<String, Broken> {
    let tables = tables(workspace)?;
    let mut open = open_entries(workspace);
    let mut domains: BTreeMap<String, Domain> = BTreeMap::new();
    for path in workspace.tree.files() {
        let Some(inside) = path.strip_prefix(DOMAINS) else {
            continue;
        };
        let Some((name, within)) = inside.split_once('/') else {
            continue;
        };
        let domain = domains.entry(name.to_owned()).or_insert_with(|| Domain {
            name: name.to_owned(),
            ..Domain::default()
        });
        let top = within.split('/').next().unwrap_or(within);
        domain.files.insert(if within.contains('/') {
            format!("{top}/")
        } else {
            top.to_owned()
        });
        if !path.ends_with(".rs") {
            continue;
        }
        let text =
            String::from_utf8_lossy(&workspace.tree.read(path).map_err(Broken::one)?).into_owned();
        if within == "mod.rs" {
            domain.summary = rebased(path, &first_sentence(&text));
        }
        domain
            .endpoints
            .extend(named_after(&text, ": Endpoint = Endpoint {", "name"));
        domain.tools.extend(named_after(&text, "#[tool(", "name"));
        for table in &tables {
            if !domain.tables.contains(table) && has_word(&text, table) {
                domain.tables.insert(table.clone());
            }
        }
    }
    domains.retain(|_, domain| domain.files.contains("mod.rs"));
    for (name, domain) in &mut domains {
        domain.open = open.remove(name).unwrap_or_default();
    }
    Ok(render(&domains))
}

fn list(items: &BTreeSet<String>) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items
            .iter()
            .map(|item| format!("`{item}`"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn render(domains: &BTreeMap<String, Domain>) -> String {
    let (wiring, real): (Vec<&Domain>, Vec<&Domain>) = domains
        .values()
        .partition(|domain| WIRING.contains(&domain.name.as_str()));
    let mut page = String::from(
        "# The map of the hub\n\n\
Generated by `bebop map` from the tree (`devtool/bebop/src/map/`). CI checks it is current\n\
(`the_map_is_current`, `devtool/bebop/tests/workspace.rs`): change the code or a front door,\n\
then run `cargo run -p devagotchi-bebop -- map`. Never edit it by hand.\n\n\
Each folder of `engine/hub/src/`, shaped as [the domain template](../.ai/engine/contracts/domain-template/README.md)\n\
says: what its front door says it is, its files, the endpoints it declares, the MCP tools it\n\
serves, the tables its sources name (as the hub's database holds them), and the bebop\n\
rules it does not keep yet (its open baseline entries). The wiring folders compose domains and\n\
come last.\n\n\
| Domain | What it is | Endpoints | MCP tools | Tables named | Open entries |\n\
|---|---|---|---|---|---|\n",
    );
    for domain in real.iter().chain(&wiring) {
        let open: usize = domain.open.values().sum();
        page.push_str(&format!(
            "| [`{name}`](../{DOMAINS}{name}/mod.rs) | {} | {} | {} | {} | {open} |\n",
            domain.summary.replace('|', "\\|"),
            domain.endpoints.len(),
            domain.tools.len(),
            domain.tables.len(),
            name = domain.name,
        ));
    }
    for domain in real.iter().chain(&wiring) {
        let kind = if WIRING.contains(&domain.name.as_str()) {
            " (wiring)"
        } else {
            ""
        };
        let open = if domain.open.is_empty() {
            "none".to_owned()
        } else {
            domain
                .open
                .iter()
                .map(|(rule, n)| format!("`{rule}` {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        page.push_str(&format!(
            "\n## {name}{kind}\n\n{}\n\n- Files: {}\n- Endpoints: {}\n- MCP tools: {}\n- Tables named: {}\n- Open entries: {open}\n",
            domain.summary,
            list(&domain.files),
            list(&domain.endpoints),
            list(&domain.tools),
            list(&domain.tables),
            name = domain.name,
        ));
    }
    page
}

#[cfg(test)]
mod tests;
