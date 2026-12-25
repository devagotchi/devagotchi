//! `.ai/lexicon.yaml` states what is true: every entry is whole, every term is named once, and
//! every path it points to exists (patterns G11).
//!
//! The file keeps to a strict subset of YAML (one key per line, one-line flow lists), so this
//! test reads it line by line and refuses any line outside that subset.

mod support;

use std::collections::BTreeSet;

const KEYS: [&str; 5] = ["term", "plain", "means", "where", "also"];

#[derive(Default)]
struct Entry {
    line: usize,
    keys: BTreeSet<String>,
    term: String,
    paths: Vec<String>,
}

fn list(value: &str) -> Vec<String> {
    let inner = value
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .unwrap_or_else(|| panic!("not a one-line flow list: {value}"));
    inner
        .split(',')
        .map(|item| item.trim().trim_matches('"').to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

fn entries(text: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || line == "version: 1"
            || line == "terms:"
        {
            continue;
        }
        let (body, starts) = match trimmed.strip_prefix("- ") {
            Some(rest) => (rest, true),
            None => (trimmed, false),
        };
        let (key, value) = body
            .split_once(": ")
            .unwrap_or_else(|| panic!("line {}: not `key: value`: {line}", index + 1));
        assert!(
            KEYS.contains(&key),
            "line {}: unknown key `{key}`",
            index + 1
        );
        if starts {
            assert_eq!(
                key,
                "term",
                "line {}: an entry starts with `term`",
                index + 1
            );
            entries.push(Entry {
                line: index + 1,
                ..Entry::default()
            });
        }
        let entry = entries
            .last_mut()
            .unwrap_or_else(|| panic!("line {}: a key before the first entry", index + 1));
        assert!(
            entry.keys.insert(key.to_string()),
            "line {}: `{key}` twice in one entry",
            index + 1
        );
        match key {
            "term" => entry.term = value.trim_matches('"').to_string(),
            "where" => entry.paths = list(value),
            "also" => assert!(!list(value).is_empty(), "line {}: empty `also`", index + 1),
            _ => assert!(
                !value.trim_matches('"').is_empty(),
                "line {}: empty `{key}`",
                index + 1
            ),
        }
    }
    entries
}

#[test]
fn every_lexicon_entry_is_whole_named_once_and_points_at_files_that_exist() {
    let root = support::workspace_root();
    let text = std::fs::read_to_string(root.join(".ai/lexicon.yaml")).unwrap();
    let entries = entries(&text);
    assert!(entries.len() >= 20, "the lexicon lost its entries");
    let mut terms = BTreeSet::new();
    for entry in &entries {
        for key in KEYS {
            assert!(
                entry.keys.contains(key),
                "entry `{}` (line {}) has no `{key}`",
                entry.term,
                entry.line
            );
        }
        assert!(
            terms.insert(entry.term.to_lowercase()),
            "`{}` is named twice",
            entry.term
        );
        assert!(!entry.paths.is_empty(), "`{}` points nowhere", entry.term);
        for path in &entry.paths {
            assert!(
                root.join(path).exists(),
                "`{}` points at {path}, which does not exist",
                entry.term
            );
        }
    }
}
