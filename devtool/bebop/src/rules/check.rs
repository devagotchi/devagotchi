//! A rule's `[check]`: the engine it names and that engine's parameters, read strictly (an
//! unknown engine or field is an error naming it), and the parameters' own sense (a glob that
//! does not compile, an empty list, a listing that names no `{folder}`).

use std::collections::BTreeMap;

use serde::{Deserialize, de::DeserializeOwned};

use super::model::{Case, Check, Decisions, DocRoot, Listing};
use crate::tree;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoParams {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaxLines {
    max: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Patterns {
    patterns: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Names {
    names: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Texts {
    texts: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Listings {
    listings: Vec<Listing>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prefixes {
    prefixes: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FolderCase {
    case: Case,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prefix {
    prefix: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Allowed {
    allowed: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Roles {
    roots: Vec<String>,
    allowed_files: Vec<String>,
    allowed_dirs: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrontMatter {
    roots: Vec<DocRoot>,
    kinds: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Folder {
    folder: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuildContext {
    manifest: String,
    ignore_file: String,
}

const ENGINES: &str = "max_lines, module_home, forbidden_file_name, forbidden_folder_name, \
                       folder_case, crate_name_matches_folder, layer_folders, domain_role_files, \
                       members_in_build_context, forbidden_text, required_text, listed_in, \
                       table_prefix, front_matter, decision_records, links_resolve, \
                       area_cards_current, no_links_into";

pub(super) fn parse_check(mut table: toml::Table) -> Result<Check, String> {
    let engine = match table.remove("engine") {
        Some(toml::Value::String(engine)) => engine,
        Some(other) => {
            return Err(format!(
                "check.engine: {other} is not an engine name; one of {ENGINES}"
            ));
        }
        None => return Err(format!("check.engine: missing; one of {ENGINES}")),
    };
    Ok(match engine.as_str() {
        "max_lines" => {
            let MaxLines { max } = params(table, &engine)?;
            Check::MaxLines { max }
        }
        "module_home" => {
            let NoParams {} = params(table, &engine)?;
            Check::ModuleHome
        }
        "forbidden_file_name" => {
            let Patterns { patterns } = params(table, &engine)?;
            Check::ForbiddenFileName { patterns }
        }
        "forbidden_folder_name" => {
            let Names { names } = params(table, &engine)?;
            Check::ForbiddenFolderName { names }
        }
        "folder_case" => {
            let FolderCase { case } = params(table, &engine)?;
            Check::FolderCase { case }
        }
        "crate_name_matches_folder" => {
            let Prefix { prefix } = params(table, &engine)?;
            Check::CrateNameMatchesFolder { prefix }
        }
        "layer_folders" => {
            let Allowed { allowed } = params(table, &engine)?;
            Check::LayerFolders { allowed }
        }
        "members_in_build_context" => {
            let BuildContext {
                manifest,
                ignore_file,
            } = params(table, &engine)?;
            Check::MembersInBuildContext {
                manifest,
                ignore_file,
            }
        }
        "forbidden_text" => {
            let Texts { texts } = params(table, &engine)?;
            Check::ForbiddenText { texts }
        }
        "required_text" => {
            let Texts { texts } = params(table, &engine)?;
            Check::RequiredText { texts }
        }
        "listed_in" => {
            let Listings { listings } = params(table, &engine)?;
            Check::ListedIn { listings }
        }
        "table_prefix" => {
            let Prefixes { prefixes } = params(table, &engine)?;
            Check::TablePrefix { prefixes }
        }
        "front_matter" => {
            let FrontMatter { roots, kinds } = params(table, &engine)?;
            Check::FrontMatter { roots, kinds }
        }
        "decision_records" => {
            let decisions: Decisions = params(table, &engine)?;
            Check::DecisionRecords(Box::new(decisions))
        }
        "links_resolve" => {
            let NoParams {} = params(table, &engine)?;
            Check::LinksResolve
        }
        "area_cards_current" => {
            let NoParams {} = params(table, &engine)?;
            Check::AreaCardsCurrent
        }
        "no_links_into" => {
            let Folder { folder } = params(table, &engine)?;
            Check::NoLinksInto { folder }
        }
        "domain_role_files" => {
            let Roles {
                roots,
                allowed_files,
                allowed_dirs,
            } = params(table, &engine)?;
            Check::DomainRoleFiles {
                roots,
                allowed_files,
                allowed_dirs,
            }
        }
        other => {
            return Err(format!(
                "check.engine: {other:?} is not an engine; one of {ENGINES}"
            ));
        }
    })
}

fn params<T: DeserializeOwned>(table: toml::Table, engine: &str) -> Result<T, String> {
    toml::Value::Table(table)
        .try_into()
        .map_err(|e| format!("check ({engine}): {}", e.to_string().trim_end()))
}

pub(super) fn check_params(check: &Check) -> Vec<String> {
    let mut problems = Vec::new();
    let mut nonempty = |field: &str, list: &[String]| {
        if list.is_empty() || list.iter().any(|item| item.trim().is_empty()) {
            problems.push(format!("check.{field}: empty, or holds an empty entry"));
        }
    };
    match check {
        Check::MaxLines { max } if *max == 0 => {
            problems.push("check.max: at least 1".to_owned());
        }
        Check::ForbiddenFileName { patterns } => {
            nonempty("patterns", patterns);
            if let Err(e) = tree::globs(patterns) {
                problems.push(format!("check.patterns: {e}"));
            }
        }
        Check::ForbiddenFolderName { names } => nonempty("names", names),
        Check::ForbiddenText { texts } | Check::RequiredText { texts } => nonempty("texts", texts),
        Check::ListedIn { listings } => {
            if listings.is_empty() {
                problems.push("check.listings: empty".to_owned());
            }
            for listing in listings {
                if listing.file.trim().is_empty() || !listing.text.contains("{folder}") {
                    problems.push(format!(
                        "check.listings: {listing:?} needs a file and a text that names {{folder}}"
                    ));
                }
            }
        }
        Check::TablePrefix { prefixes } => {
            if prefixes.is_empty() {
                problems.push("check.prefixes: empty".to_owned());
            }
            for (domain, list) in prefixes {
                if list.is_empty() || list.iter().any(|p| !p.ends_with('_') || p.len() < 2) {
                    problems.push(format!(
                        "check.prefixes.{domain}: each prefix is a word ending with `_`"
                    ));
                }
            }
        }
        Check::CrateNameMatchesFolder { prefix } if prefix.trim().is_empty() => {
            problems.push("check.prefix: empty".to_owned());
        }
        Check::LayerFolders { allowed } => nonempty("allowed", allowed),
        Check::FrontMatter { roots, kinds } => {
            nonempty("kinds", kinds);
            if roots.is_empty() {
                problems.push("check.roots: empty".to_owned());
            }
            for root in roots {
                if root.folder.trim().is_empty()
                    || root.statuses.is_empty()
                    || root.statuses.iter().any(|s| s.trim().is_empty())
                {
                    problems.push(format!(
                        "check.roots: {root:?} needs a folder and its statuses"
                    ));
                }
            }
        }
        Check::DecisionRecords(decisions) => {
            let Decisions {
                folder,
                statuses,
                areas,
                domains,
                domain_prefix,
                area_folders,
            } = decisions.as_ref();
            nonempty("statuses", statuses);
            nonempty("areas", areas);
            nonempty("area_folders", area_folders);
            for (field, value) in [
                ("folder", folder),
                ("domains", domains),
                ("domain_prefix", domain_prefix),
            ] {
                if value.trim().is_empty() {
                    problems.push(format!("check.{field}: empty"));
                }
            }
        }
        Check::NoLinksInto { folder } if folder.trim().is_empty() => {
            problems.push("check.folder: empty".to_owned());
        }
        Check::DomainRoleFiles {
            roots,
            allowed_files,
            allowed_dirs,
        } => {
            nonempty("roots", roots);
            nonempty("allowed_files", allowed_files);
            nonempty("allowed_dirs", allowed_dirs);
        }
        _ => {}
    }
    problems
}
