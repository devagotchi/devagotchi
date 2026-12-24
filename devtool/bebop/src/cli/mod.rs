//! The `bebop` command line: `check`, `rule test`, `baseline tighten` and `baseline seed`.
//!
//! # Owns
//!
//! The verbs and their flags, finding the repository (the nearest folder above the working
//! directory with `.ai/rules/`, or `--root`), and the exit codes: 0 clean, 1 a violation or a
//! failing example, 2 a malformed rule or baseline, or a usage error. Every message says what
//! to do.
//!
//! # Serves
//!
//! [`run`] to `main.rs`, and to the crate's tests.
//!
//! # Settings
//!
//! `--root <dir>` on any verb; `check` takes `--all` (the default) or `--changed <paths…>`, and
//! `--format text` (the default) or `--format xml`.
//!
//! # Depends on
//!
//! `crate::checks` (the work) and `crate::tree` (path normalization).

#[cfg(test)]
mod tests;

use std::{
    io::Write,
    path::{Path, PathBuf},
};

use crate::{
    checks::{self, Broken, Selection, Workspace, examples, upkeep},
    map, scaffold, tree,
};

pub const USAGE: &str = "\
bebop, the rules devtool: rules as data under .ai/rules, checked against the tree.

Usage:
  bebop check [--all | --changed <path>...] [--format text|xml] [--root <dir>]
  bebop rule test [<rule-id>] [--root <dir>]
  bebop baseline tighten [<rule-id>] [--root <dir>]
  bebop baseline seed <rule-id> [--root <dir>]
  bebop map [--check] [--root <dir>]
  bebop new domain <name> --prefix <table_prefix> [--root <dir>]
  bebop new endpoint <domain> <domain>_<verb> --plan <file.md> --row <id> [--post] [--path <path>]

check runs every enforced rule over the tree (--all, the default) and reports each violation
with the rule, why, what good looks like and the fix; --changed keeps the violations about the
given paths. rule test runs each rule's examples/bad and examples/good trees. baseline tighten
lowers numbers and drops resolved entries, and never adds one. baseline seed writes a rule's
first baseline from today's tree and refuses when it already has one. map writes docs/map.md,
every domain of the hub read from the tree, the generated blocks of every folder's card and
.ai/README.md, the skills of .ai/taxonomy.toml and the crate map; --check writes nothing and
fails when one is stale.
new domain writes engine/hub/src/<name>/ from .ai/engine/contracts/domain-template, registers it (its
mod line, its table prefix in layout rule 8 and its test) and rewrites the map. new endpoint
writes an endpoint where .ai/engine/patterns/api.md puts each part (a GET, or a POST with --post),
registers its domain and types, formats the code and rewrites the map.

Exit codes: 0 clean, 1 a violation or a failing example, 2 a malformed rule or a usage error.
";

pub const CLEAN: i32 = 0;
pub const FAILED: i32 = 1;
pub const BROKEN: i32 = 2;

enum Format {
    Text,
    Xml,
}

/// Runs one command line. Reports go to `out`, problems to `err`; the result is the exit code.
pub fn run(args: &[String], cwd: &Path, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match command(args, cwd, out) {
        Ok(code) => code,
        Err(Broken(problems)) => {
            let _ = writeln!(err, "bebop: stopped before an answer:");
            for problem in problems {
                let _ = writeln!(err, "  - {problem}");
            }
            BROKEN
        }
    }
}

fn usage(message: &str) -> Broken {
    Broken::one(format!("{message}. Run `bebop help` for the commands"))
}

fn command(args: &[String], cwd: &Path, out: &mut dyn Write) -> Result<i32, Broken> {
    let mut rest = Vec::new();
    let mut root = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--root" {
            let dir = iter.next().ok_or_else(|| usage("--root needs a folder"))?;
            root = Some(cwd.join(dir));
        } else {
            rest.push(arg.as_str());
        }
    }
    let write = |out: &mut dyn Write, text: &str| {
        out.write_all(text.as_bytes())
            .map_err(|e| Broken::one(format!("writing the output: {e}")))
    };
    match rest.as_slice() {
        [] | ["help" | "--help" | "-h"] => {
            write(out, USAGE)?;
            Ok(CLEAN)
        }
        ["check", flags @ ..] => {
            let (selection, format) = check_flags(flags)?;
            let root = find_root(root, cwd)?;
            let selection = match selection {
                Selection::Changed(paths) => Selection::Changed(
                    paths
                        .iter()
                        .map(|path| from_root(&root, cwd, path))
                        .collect::<Result<_, _>>()?,
                ),
                all => all,
            };
            let workspace = Workspace::load(&root)?;
            let report = checks::check(&workspace, &selection)?;
            let text = match format {
                Format::Text => report.text(),
                Format::Xml => report.xml(),
            };
            write(out, &text)?;
            Ok(if report.is_clean() { CLEAN } else { FAILED })
        }
        ["rule", "test", id @ ..] if id.len() <= 1 && !id.iter().any(|a| a.starts_with('-')) => {
            let workspace = Workspace::load(&find_root(root, cwd)?)?;
            let outcomes = examples::test_examples(&workspace, id.first().copied())?;
            let mut text = String::new();
            for outcome in &outcomes {
                if outcome.passed() {
                    text.push_str(&format!(
                        "ok    {}: bad flagged {}, good clean\n",
                        outcome.rule, outcome.bad
                    ));
                } else {
                    text.push_str(&format!("FAIL  {}\n", outcome.rule));
                    for problem in &outcome.problems {
                        text.push_str(&format!("        {problem}\n"));
                    }
                }
            }
            let failed = outcomes.iter().filter(|o| !o.passed()).count();
            text.push_str(&format!(
                "bebop rule test: {} rules, {failed} failed\n",
                outcomes.len()
            ));
            write(out, &text)?;
            Ok(if failed == 0 { CLEAN } else { FAILED })
        }
        ["baseline", "tighten", id @ ..]
            if id.len() <= 1 && !id.iter().any(|a| a.starts_with('-')) =>
        {
            let workspace = Workspace::load(&find_root(root, cwd)?)?;
            let said = upkeep::tighten(&workspace, id.first().copied())?;
            write(out, &(said.join("\n") + "\n"))?;
            Ok(CLEAN)
        }
        ["baseline", "seed", id] if !id.starts_with('-') => {
            let workspace = Workspace::load(&find_root(root, cwd)?)?;
            let said = upkeep::seed(&workspace, id)?;
            write(out, &(said + "\n"))?;
            Ok(CLEAN)
        }
        ["baseline", "seed"] => Err(usage("baseline seed needs the rule's id")),
        ["new", "domain", name, "--prefix", prefix] => {
            let root = find_root(root, cwd)?;
            let mut said = scaffold::new_domain(&root, name, prefix)?;
            let wrote = write_pages(&root)?;
            said.insert(said.len() - 1, format!("wrote {}", wrote.join(", ")));
            write(out, &(said.join("\n") + "\n"))?;
            Ok(CLEAN)
        }
        ["new", "domain", ..] => Err(usage("new domain needs <name> --prefix <table_prefix>")),
        ["new", "endpoint", domain, name, flags @ ..] if !name.starts_with('-') => {
            let wanted = endpoint_flags(domain, name, flags)?;
            let root = find_root(root, cwd)?;
            let mut said = scaffold::endpoint::new_endpoint(&root, &wanted)?;
            let formatted = std::process::Command::new("cargo")
                .args([
                    "fmt",
                    "-p",
                    "devagotchi-hub",
                    "-p",
                    "devagotchi-api-codegen",
                ])
                .current_dir(&root)
                .status();
            if !formatted.is_ok_and(|status| status.success()) {
                said.pop();
                said.push("cargo fmt failed: run `cargo fmt --all` before building".to_owned());
                return Err(Broken(said));
            }
            let wrote = write_pages(&root)?;
            said.insert(
                said.len() - 1,
                format!("formatted the code; wrote {}", wrote.join(", ")),
            );
            write(out, &(said.join("\n") + "\n"))?;
            Ok(CLEAN)
        }
        ["new", "endpoint", ..] => Err(usage(
            "new endpoint needs <domain> <domain>_<verb> --plan <file.md> --row <id>",
        )),
        ["map", flags @ ..] if flags.iter().all(|f| *f == "--check") => {
            let root = find_root(root, cwd)?;
            if flags.is_empty() {
                let wrote = write_pages(&root)?;
                let said = if wrote.is_empty() {
                    format!(
                        "bebop map: {}, the cards and the skills are current\n",
                        map::PAGE
                    )
                } else {
                    format!("bebop map: wrote {}\n", wrote.join(", "))
                };
                write(out, &said)?;
                return Ok(CLEAN);
            }
            let stale = stale_pages(&root)?;
            if stale.is_empty() {
                write(
                    out,
                    &format!(
                        "bebop map: {}, the cards and the skills are current\n",
                        map::PAGE
                    ),
                )?;
                Ok(CLEAN)
            } else {
                let stale: Vec<&str> = stale.iter().map(|page| page.path.as_str()).collect();
                write(
                    out,
                    &format!("bebop map: {} stale: run `bebop map`\n", stale.join(", ")),
                )?;
                Ok(FAILED)
            }
        }
        other => Err(usage(&format!(
            "{:?} is not a bebop command",
            other.join(" ")
        ))),
    }
}

/// The pages `bebop map` writes whose file does not hold them now (line endings aside).
fn stale_pages(root: &Path) -> Result<Vec<map::Generated>, Broken> {
    let pages = map::pages(&Workspace::load(root)?)?;
    Ok(pages
        .into_iter()
        .filter(|page| {
            let kept = std::fs::read_to_string(root.join(&page.path)).unwrap_or_default();
            kept.replace("\r\n", "\n") != page.text
        })
        .collect())
}

/// Writes every stale page `bebop map` makes; the paths it wrote.
fn write_pages(root: &Path) -> Result<Vec<String>, Broken> {
    let mut wrote = Vec::new();
    for page in stale_pages(root)? {
        let full = root.join(&page.path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| Broken::one(format!("making {}: {e}", parent.display())))?;
        }
        std::fs::write(&full, &page.text)
            .map_err(|e| Broken::one(format!("writing {}: {e}", page.path)))?;
        wrote.push(page.path);
    }
    Ok(wrote)
}

fn endpoint_flags<'a>(
    domain: &'a str,
    name: &'a str,
    flags: &[&'a str],
) -> Result<scaffold::endpoint::Wanted<'a>, Broken> {
    let (mut plan, mut row, mut path, mut post) = (None, None, None, false);
    let mut at = 0;
    while at < flags.len() {
        let value = || {
            flags
                .get(at + 1)
                .copied()
                .ok_or_else(|| usage(&format!("{} needs a value", flags[at])))
        };
        match flags[at] {
            "--plan" => plan = Some(value()?),
            "--row" => row = Some(value()?),
            "--path" => path = Some(value()?),
            "--post" => {
                post = true;
                at += 1;
                continue;
            }
            other => return Err(usage(&format!("{other:?} is not a new endpoint flag"))),
        }
        at += 2;
    }
    let (Some(plan), Some(row)) = (plan, row) else {
        return Err(usage(
            "new endpoint needs --plan <file.md> --row <id>: the plan row that says when an AI may call it",
        ));
    };
    Ok(scaffold::endpoint::Wanted {
        domain,
        name,
        post,
        path,
        plan,
        row,
    })
}

fn check_flags(flags: &[&str]) -> Result<(Selection, Format), Broken> {
    let mut all = false;
    let mut changed: Option<Vec<String>> = None;
    let mut format = Format::Text;
    let mut at = 0;
    while at < flags.len() {
        match flags[at] {
            "--all" => all = true,
            "--changed" => {
                let paths: Vec<String> = flags[at + 1..]
                    .iter()
                    .take_while(|arg| !arg.starts_with("--"))
                    .map(|arg| (*arg).to_owned())
                    .collect();
                at += paths.len();
                if paths.is_empty() {
                    return Err(usage("--changed needs at least one path"));
                }
                changed.get_or_insert_with(Vec::new).extend(paths);
            }
            "--format" => {
                at += 1;
                format = match flags.get(at) {
                    Some(&"text") => Format::Text,
                    Some(&"xml") => Format::Xml,
                    _ => return Err(usage("--format is text or xml")),
                };
            }
            other => return Err(usage(&format!("check does not take {other:?}"))),
        }
        at += 1;
    }
    match (all, changed) {
        (true, Some(_)) => Err(usage("check takes --all or --changed, not both")),
        (_, Some(paths)) => Ok((Selection::Changed(paths), format)),
        _ => Ok((Selection::All, format)),
    }
}

/// `--root`, or the nearest folder from the working directory up that holds `.ai/rules/`.
fn find_root(root: Option<PathBuf>, cwd: &Path) -> Result<PathBuf, Broken> {
    if let Some(root) = root {
        return if root.join(".ai/rules").is_dir() {
            Ok(root)
        } else {
            Err(usage(&format!(
                "{} has no .ai/rules folder; --root names the repository",
                root.display()
            )))
        };
    }
    cwd.ancestors()
        .find(|dir| dir.join(".ai/rules").is_dir())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            usage(&format!(
                "no folder from {} up holds .ai/rules; run bebop inside the repository or give --root",
                cwd.display()
            ))
        })
}

/// A changed path as a path from the repository root.
fn from_root(root: &Path, cwd: &Path, path: &str) -> Result<String, Broken> {
    let given = Path::new(path);
    let absolute = if given.is_absolute() {
        given.to_path_buf()
    } else {
        cwd.join(given)
    };
    match absolute.strip_prefix(root) {
        Ok(inner) => Ok(tree::normalize(&inner.to_string_lossy())),
        Err(_) if !given.is_absolute() && !path.contains("..") => Ok(tree::normalize(path)),
        Err(_) => Err(usage(&format!(
            "{path} is outside the repository at {}",
            root.display()
        ))),
    }
}
