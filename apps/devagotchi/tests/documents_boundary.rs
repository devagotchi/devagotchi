//! The documents pattern's D2, held by a source scan (`.ai/machines/patterns/documents.md`, The
//! mechanical checks): `services/machines/documents` decides nothing about the machine. No file, path or
//! environment access outside `fonts/` (which reads the pack) and `render/` (stdin and
//! stdout); no network, process, async runtime or clock anywhere in it. HTTP clients are also
//! banned for the crate by `deny.toml`, which lists who may link one.

mod support;

use std::fs;

use support::{relative, rust_files_under, workspace_root};

/// Folders of `services/machines/documents/src` that may touch files and the environment.
const MAY_READ_FILES: [&str; 2] = ["fonts/", "render/"];
/// What only those folders may name.
const FILES_AND_ENVIRONMENT: [&str; 4] = ["std::fs", "std::env", "fs::", "env::"];
/// What no file of the crate may name.
const NEVER: [&str; 12] = [
    "std::net",
    "net::",
    "std::process::Command",
    "Command::new",
    "std::time",
    "SystemTime",
    "Instant",
    "tokio",
    "async fn",
    "reqwest",
    "ureq",
    "TcpStream",
];

/// The code of `text`, line by line, with comments cut off (a `//` and what follows it).
fn code_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(number, line)| (number + 1, line.split("//").next().unwrap_or("")))
}

/// Whether `code` names `word` where it starts a path segment (not as the end of a longer
/// name, so `fonts::` is not `fs::`).
fn names(code: &str, word: &str) -> bool {
    code.match_indices(word).any(|(at, _)| {
        !code[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

/// The words `std::{ ... }` imports in `text`, so `use std::{fs, io}` is seen as `std::fs`.
fn grouped_std(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (at, _) in text.match_indices("std::{") {
        let rest = &text[at + "std::{".len()..];
        let group = &rest[..rest.find('}').unwrap_or(rest.len())];
        found.extend(
            group
                .split([',', ' ', '\n', '\r'])
                .filter(|word| !word.is_empty())
                .map(|word| format!("std::{word}")),
        );
    }
    found
}

/// Every breach in one file: `may_read_files` for `fonts/` and `render/`.
fn breaches(text: &str, may_read_files: bool) -> Vec<String> {
    let mut found = Vec::new();
    let code: String = code_lines(text)
        .map(|(_, code)| code)
        .collect::<Vec<_>>()
        .join("\n");
    for (number, line) in code_lines(text) {
        let mut forbidden: Vec<&str> = NEVER.to_vec();
        if !may_read_files {
            forbidden.extend(FILES_AND_ENVIRONMENT);
        }
        for word in forbidden {
            if names(line, word) {
                found.push(format!("line {number}: {word}"));
            }
        }
    }
    for import in grouped_std(&code) {
        let root = import.trim_start_matches("std::");
        let segment = root.split("::").next().unwrap_or("");
        let refused = match segment {
            "net" | "time" => true,
            "fs" | "env" => !may_read_files,
            _ => false,
        };
        if refused {
            found.push(format!("imports {import}"));
        }
    }
    found
}

#[test]
fn the_scan_finds_each_kind_of_breach() {
    assert!(!breaches("use std::fs::read;", false).is_empty());
    assert!(!breaches("use std::{io, fs};", false).is_empty());
    assert!(!breaches("let x = env::var(\"HOME\");", false).is_empty());
    assert!(!breaches("use std::{fs, time::Instant};", true).is_empty());
    assert!(!breaches("let now = SystemTime::now();", true).is_empty());
    assert!(!breaches("async fn fetch() {}", true).is_empty());
    assert!(breaches("use std::fs::File;", true).is_empty());
    assert!(breaches("use crate::fonts::Role; // std::fs in a comment", false).is_empty());
    assert!(breaches("let v = env!(\"CARGO_PKG_VERSION\");", false).is_empty());
}

#[test]
fn the_document_crate_reads_no_file_environment_network_or_clock_outside_its_two_folders() {
    let src = workspace_root().join("services/machines/documents/src");
    let mut found = Vec::new();
    let mut scanned = 0;
    for path in rust_files_under(&src) {
        let shown = relative(&src, &path);
        let text = fs::read_to_string(&path).unwrap();
        let may_read_files = MAY_READ_FILES
            .iter()
            .any(|folder| shown.starts_with(folder));
        for breach in breaches(&text, may_read_files) {
            found.push(format!("services/machines/documents/src/{shown} {breach}"));
        }
        scanned += 1;
    }
    assert!(
        scanned >= 10,
        "the scan found only {scanned} files under {}",
        src.display()
    );
    assert!(
        found.is_empty(),
        "services/machines/documents decides nothing about the machine (documents pattern D2):\n{}",
        found.join("\n")
    );
}
