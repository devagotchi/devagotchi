//! `table_prefix`: every table the migrations in scope leave carries one of its domain's
//! prefixes (layout rule 8, `naming.table-prefix`). The migrations are read in path order, as
//! each crate applies its own: `CREATE TABLE` makes a table, `ALTER TABLE … RENAME TO` renames
//! it and `DROP TABLE` removes it, each with or without its schema and `IF [NOT] EXISTS`. One
//! dynamic form is read too, the one migration 0007 uses: a PL/pgSQL loop over
//! `['old', 'new']` pairs that runs `EXECUTE format('ALTER TABLE … RENAME TO %I', …)` renames
//! each pair where that line is. A table without a prefix is found in the migration that made
//! it, or gave it its name. The map (`crate::map`) reads the hub's tables the same way.

use std::collections::BTreeMap;

use super::Finding;
use crate::tree::{Scope, Tree};

/// The table a statement names after `keyword`, without its schema.
fn table_after(line: &str, keyword: &str) -> Option<String> {
    let upper = line.to_ascii_uppercase();
    let at = upper.find(keyword)?;
    let rest = line[at + keyword.len()..].trim_start();
    let rest = rest
        .strip_prefix("IF EXISTS ")
        .or_else(|| rest.strip_prefix("if exists "))
        .unwrap_or(rest);
    let rest = rest
        .strip_prefix("IF NOT EXISTS ")
        .or_else(|| rest.strip_prefix("if not exists "))
        .unwrap_or(rest);
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.' || *c == '"')
        .filter(|c| *c != '"')
        .collect();
    let name = name.rsplit('.').next().unwrap_or("").to_owned();
    (!name.is_empty()).then_some(name)
}

/// The `['old', 'new']` pairs a migration lists, as its renaming loop takes them.
fn renamed_pairs(text: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("['") {
        rest = &rest[at + 2..];
        let Some((old, after)) = rest.split_once('\'') else {
            break;
        };
        let Some(after) = after.trim_start().strip_prefix(',') else {
            continue;
        };
        let Some(after) = after.trim_start().strip_prefix('\'') else {
            continue;
        };
        let Some((new, after)) = after.split_once('\'') else {
            break;
        };
        if after.trim_start().starts_with(']') {
            pairs.push((old.to_owned(), new.to_owned()));
        }
        rest = after;
    }
    pairs
}

/// The tables `migrations` leave, applied in the order given, each with the migration that
/// made it or gave it its name.
pub(crate) fn made_tables(
    tree: &Tree,
    migrations: &[&str],
) -> Result<BTreeMap<String, String>, String> {
    let mut tables = BTreeMap::new();
    for path in migrations {
        let text = String::from_utf8_lossy(&tree.read(path)?).into_owned();
        for line in text.lines() {
            let upper = line.trim_start().to_ascii_uppercase();
            if upper.contains("'ALTER TABLE") && upper.contains("RENAME TO %I") {
                for (old, new) in renamed_pairs(&text) {
                    if old != new && tables.remove(&old).is_some() {
                        tables.insert(new, (*path).to_owned());
                    }
                }
            } else if upper.starts_with("CREATE TABLE") {
                if let Some(name) = table_after(line, "CREATE TABLE") {
                    tables.insert(name, (*path).to_owned());
                }
            } else if upper.starts_with("DROP TABLE") {
                if let Some(name) = table_after(line, "DROP TABLE") {
                    tables.remove(&name);
                }
            } else if upper.starts_with("ALTER TABLE")
                && upper.contains(" RENAME TO ")
                && let (Some(old), Some(new)) = (
                    table_after(line, "ALTER TABLE"),
                    table_after(line, " RENAME TO "),
                )
            {
                tables.remove(&old);
                tables.insert(new, (*path).to_owned());
            }
        }
    }
    Ok(tables)
}

pub fn run(
    tree: &Tree,
    scope: &Scope,
    prefixes: &BTreeMap<String, Vec<String>>,
) -> Result<Vec<Finding>, String> {
    let mut migrations: Vec<&str> = tree
        .files()
        .filter(|path| scope.contains(path) && path.ends_with(".sql"))
        .collect();
    migrations.sort_unstable();
    let known = prefixes
        .iter()
        .map(|(domain, list)| format!("{domain}: {}", list.join(" ")))
        .collect::<Vec<_>>()
        .join("; ");
    let mut found = Vec::new();
    for (table, file) in made_tables(tree, &migrations)? {
        let carries = prefixes
            .values()
            .flatten()
            .any(|prefix| table.starts_with(prefix.as_str()));
        if !carries {
            found.push(
                Finding::new(&file)
                    .with("table", table)
                    .with("prefixes", known.clone()),
            );
        }
    }
    Ok(found)
}
