//! Scaffolding: a new domain of the hub written from the domain template (the folder the
//! documents' `taxonomy.toml` names as its `template`), the authoring framework's F3
//! (`.ai/engine/plans/authoring-framework.md`). What a new domain is and where its files go is
//! decided here, the same way every time, so extending the hub starts in its canonical shape.
//!
//! # Owns
//!
//! Nothing stored. It writes `engine/hub/src/<name>/` from the template and registers the
//! domain where the repository lists domains: its `mod` line in the hub's `lib.rs`, its table
//! prefix in layout rule 8 (the page the rule names as its `page`) and in the rule that holds it
//! (`naming.table-prefix`'s `[check.prefixes]`, which its Postgres test reads too). Every edit
//! is worked out before any is written: a missing anchor, a name taken, or a prefix that is
//! another domain's or overlaps one, refuses with nothing changed.
//!
//! # Serves
//!
//! [`new_domain`] to the command line (`bebop new domain <name> --prefix <table_prefix>`),
//! and [`endpoint::new_endpoint`] (`bebop new endpoint <domain> <domain>_<verb> --plan <file>
//! --row <id> [--post] [--path <path>]`), after which the command line formats the code and
//! writes the map (`crate::map`), so the new piece is on it.
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `crate::checks` (its error), the template folder in the repository.

use std::path::Path;

use crate::checks::Broken;
use crate::taxonomy::Taxonomy;

pub mod endpoint;

/// The files a scaffold writes, each with its whole new text, worked out before any is written.
type Writes = Vec<(String, String)>;

/// The documents' taxonomy, which names the domain template and the kinds that hold live plans
/// (ADR 0034); this code names neither.
pub const TAXONOMY: &str = ".ai/taxonomy.toml";
/// The hub's domains and its crate root.
const DOMAINS: &str = "engine/hub/src";
/// The rule that holds layout rule 8, with the one list of prefixes.
const PREFIX_RULE: &str = ".ai/rules/naming/table-prefix/rule.toml";
/// Rule 8's list of prefixes ends where this text starts.
const LAYOUT_ANCHOR: &str = ". Postgres only: no SQLite twin";
/// The template's files a new domain starts with, as the template's `mod.rs` declares them.
pub const FILES: [&str; 6] = [
    "mod.rs",
    "model.rs",
    "store.rs",
    "service.rs",
    "http.rs",
    "tests/mod.rs",
];
/// The template's placeholders.
pub const PLACEHOLDERS: [&str; 3] = ["__Domain__", "__domain__", "__prefix__"];

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !name.ends_with('_')
        && !name.contains("__")
}

/// `name` as a person reads it at the head of its front door: `client_catalog` is
/// `Client catalog`.
fn display(name: &str) -> String {
    let spaced = name.replace('_', " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => spaced,
    }
}

/// A template file's text for the domain `name` with tables `prefix`.
pub fn fill(template: &str, name: &str, prefix: &str) -> String {
    template
        .replace("\r\n", "\n")
        .replace("__Domain__", &display(name))
        .replace("__domain__", name)
        .replace("__prefix__", prefix)
}

/// `lib` with `mod <name>;` among its module lines, in name order: before the first module
/// that sorts after it, and before that module's attributes.
fn with_module(lib: &str, name: &str) -> Result<String, Broken> {
    let lines: Vec<&str> = lib.lines().collect();
    let module_of = |line: &str| -> Option<String> {
        let rest = line
            .strip_prefix("pub mod ")
            .or_else(|| line.strip_prefix("pub(crate) mod "))
            .or_else(|| line.strip_prefix("mod "))?;
        rest.strip_suffix(';').map(str::to_owned)
    };
    if lines
        .iter()
        .any(|line| module_of(line).as_deref() == Some(name))
    {
        return Err(Broken::one(format!(
            "{DOMAINS}/lib.rs already has `mod {name};`"
        )));
    }
    let first = lines
        .iter()
        .position(|line| module_of(line).is_some())
        .ok_or_else(|| Broken::one(format!("{DOMAINS}/lib.rs has no module lines")))?;
    let mut at = lines.len();
    let mut last_module = first;
    for (index, line) in lines.iter().enumerate().skip(first) {
        match module_of(line) {
            Some(existing) if existing.as_str() > name => {
                at = index;
                while at > first && lines[at - 1].starts_with("#[") {
                    at -= 1;
                }
                break;
            }
            Some(_) => last_module = index,
            None if line.starts_with("#[") || line.trim().is_empty() => {}
            None => break,
        }
    }
    if at == lines.len() {
        at = last_module + 1;
    }
    let mut out: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
    out.insert(at, format!("mod {name};"));
    Ok(out.join("\n") + "\n")
}

/// The rule `naming.table-prefix` with `<name> = ["<prefix>"]` last in `[check.prefixes]`,
/// the one list of prefixes (the rule, the Postgres test and this scaffold read it).
fn with_prefix_in_rule(rule: &str, name: &str, prefix: &str) -> Result<String, Broken> {
    let header = "[check.prefixes]\n";
    let start = rule
        .find(header)
        .ok_or_else(|| Broken::one(format!("{PREFIX_RULE} has no `{}`", header.trim())))?
        + header.len();
    let end = start
        + rule[start..]
            .find("\n[")
            .map_or(rule.len() - start, |n| n + 1);
    let section = &rule[start..end];
    for line in section.lines() {
        let Some((key, list)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key == name {
            return Err(Broken::one(format!(
                "{PREFIX_RULE} already lists the domain `{name}`"
            )));
        }
        for existing in list.split('"').skip(1).step_by(2) {
            if prefix.starts_with(existing) || existing.starts_with(prefix) {
                return Err(Broken::one(format!(
                    "the table prefix `{prefix}` overlaps `{existing}`, {key}'s ({PREFIX_RULE})"
                )));
            }
        }
    }
    let at = start + section.trim_end().len();
    Ok(format!(
        "{}\n{name} = [\"{prefix}\"]{}",
        &rule[..at],
        &rule[at..]
    ))
}

/// The page the prefix rule names as its `page`: where rule 8 is stated in prose.
fn layout_page(rule: &str) -> Result<String, Broken> {
    let rule: toml::Value =
        toml::from_str(rule).map_err(|e| Broken::one(format!("{PREFIX_RULE}: {e}")))?;
    rule.get("check")
        .and_then(|check| check.get("page"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| Broken::one(format!("{PREFIX_RULE} names no `page` in its `[check]`")))
}

/// The layout page (`page`) with `<name> `<prefix>`` last in rule 8's list.
fn with_prefix_in_layout(
    page: &str,
    layout: &str,
    name: &str,
    prefix: &str,
) -> Result<String, Broken> {
    let at = layout.find(LAYOUT_ANCHOR).ok_or_else(|| {
        Broken::one(format!(
            "{page}: rule 8 no longer ends its list with {LAYOUT_ANCHOR:?}"
        ))
    })?;
    let rule = layout[..at].rfind("\n8. ").unwrap_or(0);
    if layout[rule..at].contains(&format!("`{prefix}`")) {
        return Err(Broken::one(format!(
            "the table prefix `{prefix}` is another domain's ({page}, rule 8)"
        )));
    }
    Ok(format!(
        "{}; {name} `{prefix}`{}",
        &layout[..at],
        &layout[at..]
    ))
}

/// Write each file, and say which.
fn apply(root: &Path, writes: Writes) -> Result<Vec<String>, Broken> {
    let mut said = Vec::new();
    for (path, text) in writes {
        let full = root.join(&path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| Broken::one(format!("making {}: {e}", parent.display())))?;
        }
        std::fs::write(&full, text).map_err(|e| Broken::one(format!("writing {path}: {e}")))?;
        said.push(format!("wrote {path}"));
    }
    Ok(said)
}

/// The taxonomy under `root`.
fn taxonomy(root: &Path) -> Result<Taxonomy, String> {
    let text = std::fs::read_to_string(root.join(TAXONOMY))
        .map_err(|error| format!("reading {TAXONOMY}: {error}"))?;
    Taxonomy::parse(TAXONOMY, &text.replace("\r\n", "\n"))
}

/// The live plan named `file`: the work order (`poam.md`, in the taxonomy's root), or the one
/// plan of that name in a live kind of any category (a kind whose documents may be plans and be
/// active; a done or superseded plan is archived, and nothing new may lean on it). Its path from
/// `root`; two plans of one name are refused, never chosen between.
fn live_plan(root: &Path, file: &str) -> Result<String, String> {
    let taxonomy = taxonomy(root)?;
    if file == "poam.md" {
        return Ok(format!("{}/poam.md", taxonomy.root));
    }
    let live = |kind: &&crate::taxonomy::Kind| {
        kind.types.iter().any(|t| t == "plan") && kind.statuses.iter().any(|s| s == "active")
    };
    let mut found = Vec::new();
    for category in &taxonomy.categories {
        for kind in taxonomy.kinds.iter().filter(live) {
            let path = format!("{}/{}/{}/{file}", taxonomy.root, category.name, kind.folder);
            if root.join(&path).is_file() {
                found.push(path);
            }
        }
    }
    match found.len() {
        1 => Ok(found.remove(0)),
        0 => Err(format!(
            "no live plan {file:?} in any category of {TAXONOMY}"
        )),
        _ => Err(format!(
            "{file:?} names more than one plan: {}",
            found.join(", ")
        )),
    }
}

fn read(root: &Path, path: &str) -> Result<String, Broken> {
    std::fs::read_to_string(root.join(path))
        .map(|text| text.replace("\r\n", "\n"))
        .map_err(|e| Broken::one(format!("reading {path}: {e}")))
}

/// Write the domain `name`, whose tables carry `prefix`, from the template under `root`, and
/// register it (its `mod` line, its prefix in rule 8 and in rule 8's test). What was written,
/// and what is left to do by hand.
pub fn new_domain(root: &Path, name: &str, prefix: &str) -> Result<Vec<String>, Broken> {
    if !valid_name(name) {
        return Err(Broken::one(format!(
            "{name:?} is not a domain name: lowercase snake_case, starting with a letter"
        )));
    }
    if !valid_name(prefix.trim_end_matches('_')) {
        return Err(Broken::one(format!(
            "{prefix:?} is not a table prefix: lowercase snake_case, ending with `_`"
        )));
    }
    let prefix = format!("{}_", prefix.trim_end_matches('_'));
    if root.join(DOMAINS).join(name).exists() {
        return Err(Broken::one(format!("{DOMAINS}/{name}/ already exists")));
    }
    let at = taxonomy(root)
        .map_err(Broken::one)?
        .template
        .ok_or_else(|| Broken::one(format!("{TAXONOMY} names no `template`")))?;
    let mut writes: Writes = Vec::new();
    for file in FILES {
        let template = read(root, &format!("{at}/{file}"))?;
        writes.push((
            format!("{DOMAINS}/{name}/{file}"),
            fill(&template, name, &prefix),
        ));
    }
    let lib = format!("{DOMAINS}/lib.rs");
    writes.push((lib.clone(), with_module(&read(root, &lib)?, name)?));
    let rule = read(root, PREFIX_RULE)?;
    let page = layout_page(&rule)?;
    writes.push((
        PREFIX_RULE.to_owned(),
        with_prefix_in_rule(&rule, name, &prefix)?,
    ));
    let layout = with_prefix_in_layout(&page, &read(root, &page)?, name, &prefix)?;
    writes.push((page, layout));
    let mut said = apply(root, writes)?;
    said.push(format!(
        "next: name {DOMAINS}/{name} in its category's `code` in {TAXONOMY} (until then \
docs.taxonomy refuses it); say what {name} is in its front door ({DOMAINS}/{name}/mod.rs), \
section by section, true of the code; its tables come in a migration named after it, each \
starting `{prefix}`; `bebop new endpoint {name} {name}_<verb>` adds its endpoints"
    ));
    Ok(said)
}

#[cfg(test)]
mod tests;
