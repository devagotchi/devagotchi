//! The diagnostics bundle (dev build and diagnostics spec, section 4): one zip,
//! `devagotchi-diag-<build>-<UTC time>.zip`, that a person or an AI agent reads cold. It holds
//! `README.md` (what each file is), `manifest.json` (the build, the window, what was
//! redacted and how many times, what was dropped) and the parts its maker gathered: each
//! process's log lines, the calls with their hops, usage, the browser's own buffer, the
//! settings. Everything is redacted ([`crate::redact`]) before it is written, and the whole is
//! held to [`MAX_BYTES`] by dropping the oldest log lines first.

use std::io::{Read, Write};

use serde_json::{Value, json};

use crate::redact::Redactor;

#[cfg(test)]
mod tests;

/// The manifest's schema: what a reader of `manifest.json` can rely on.
pub const SCHEMA_VERSION: u32 = 1;
/// The most a bundle's parts may hold, before the zip compresses them.
pub const MAX_BYTES: usize = 50 * 1024 * 1024;
/// The window a bundle covers unless asked otherwise.
pub const DEFAULT_HOURS: u64 = 24;

/// One file of the bundle, as gathered.
#[derive(Debug, Clone)]
pub enum Content {
    /// JSON lines, oldest first: what is dropped first when the bundle is too large.
    Lines(Vec<String>),
    /// One JSON document.
    Json(Value),
}

/// What a bundle is made of.
#[derive(Debug, Clone)]
pub struct Input {
    /// The build (`main-<sha7>`, `X.Y.Z`, `dev`) and its channel (`release`, `main`, `dev`).
    pub build: String,
    pub channel: String,
    /// Who made it: `hub` (the UI's button) or `machine` (`devagotchi diag export`).
    pub made_by: String,
    /// The window's start and end, RFC 3339 UTC.
    pub since: String,
    pub until: String,
    /// The browser's user agent, when a person exported from the UI.
    pub user_agent: Option<String>,
    /// Each file by its path in the zip (`hub.jsonl`, `machines/<name>/broker.jsonl`).
    pub parts: Vec<(String, Content)>,
    /// What the bundle could not hold and why, in plain words (a machine offline, no
    /// AgenticFF source yet).
    pub notes: Vec<String>,
}

/// A bundle, made.
#[derive(Debug, Clone)]
pub struct Bundle {
    /// `devagotchi-diag-<build>-<YYYYMMDDTHHMMSSZ>.zip`.
    pub name: String,
    pub bytes: Vec<u8>,
    pub manifest: Value,
}

/// A build's channel: `release` for a version, else its family (`main`, `ci`, `dev`).
pub fn channel(build: &str) -> &'static str {
    if build.starts_with("main-") {
        "main"
    } else if build.starts_with("ci-") {
        "ci"
    } else if build == "dev" {
        "dev"
    } else {
        "release"
    }
}

/// The bundle's file name for `build` at `until` (RFC 3339).
pub fn name(build: &str, until: &str) -> String {
    let stamp: String = until
        .chars()
        .take(19)
        .filter(|c| c.is_ascii_digit() || *c == 'T')
        .collect();
    let build: String = build
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("devagotchi-diag-{build}-{stamp}Z.zip")
}

/// Redact every part, hold them to [`MAX_BYTES`], and write the zip.
pub fn build(mut input: Input) -> Result<Bundle, String> {
    let mut redactor = Redactor::default();
    for (_, content) in &mut input.parts {
        match content {
            Content::Lines(lines) => {
                for line in lines.iter_mut() {
                    *line = redactor.text(line);
                }
            }
            Content::Json(value) => redactor.json(value),
        }
    }
    let dropped = hold_to(&mut input.parts, MAX_BYTES);
    if let Some(agent) = &input.user_agent {
        input.user_agent = Some(redactor.text(agent));
    }
    let files: Vec<Value> = input
        .parts
        .iter()
        .map(|(path, content)| match content {
            Content::Lines(lines) => json!({"path": path, "lines": lines.len()}),
            Content::Json(_) => json!({"path": path}),
        })
        .collect();
    let manifest = json!({
        "schema_version": SCHEMA_VERSION,
        "build": input.build,
        "channel": input.channel,
        "made_by": input.made_by,
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "user_agent": input.user_agent,
        "window": {"since": input.since, "until": input.until},
        "files": files,
        "redacted": redactor.counts(),
        "redacted_total": redactor.total(),
        "dropped_lines": dropped,
        "max_bytes": MAX_BYTES,
        "notes": input.notes,
    });
    let name = name(&input.build, &input.until);
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut add = |path: &str, bytes: &[u8]| -> Result<(), String> {
        zip.start_file(path, options)
            .map_err(|error| format!("{path}: {error}"))?;
        zip.write_all(bytes)
            .map_err(|error| format!("{path}: {error}"))
    };
    add("README.md", readme(&input).as_bytes())?;
    let manifest_text = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    add("manifest.json", manifest_text.as_bytes())?;
    for (path, content) in &input.parts {
        let bytes = match content {
            Content::Lines(lines) => {
                let mut text = lines.join("\n");
                if !text.is_empty() {
                    text.push('\n');
                }
                text.into_bytes()
            }
            Content::Json(value) => serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?,
        };
        add(path, &bytes)?;
    }
    let bytes = zip
        .finish()
        .map_err(|error| error.to_string())?
        .into_inner();
    Ok(Bundle {
        name,
        bytes,
        manifest,
    })
}

/// Drop the oldest log lines, across every part, until the parts hold at most `most` bytes.
/// Answers how many were dropped.
fn hold_to(parts: &mut [(String, Content)], most: usize) -> u64 {
    let size = |content: &Content| match content {
        Content::Lines(lines) => lines.iter().map(|line| line.len() + 1).sum::<usize>(),
        Content::Json(value) => value.to_string().len(),
    };
    let mut total: usize = parts.iter().map(|(_, content)| size(content)).sum();
    let mut starts = vec![0usize; parts.len()];
    let mut dropped = 0u64;
    while total > most {
        // The part whose next line is the oldest (by `ts`; a line without one goes first).
        let oldest = parts
            .iter()
            .enumerate()
            .filter_map(|(at, (_, content))| match content {
                Content::Lines(lines) => lines
                    .get(starts[at])
                    .map(|line| (crate::logs::ts(line).unwrap_or_default(), at)),
                Content::Json(_) => None,
            })
            .min();
        let Some((_, at)) = oldest else { break };
        if let Content::Lines(lines) = &parts[at].1 {
            total -= lines[starts[at]].len() + 1;
        }
        starts[at] += 1;
        dropped += 1;
    }
    for ((_, content), start) in parts.iter_mut().zip(starts) {
        if let Content::Lines(lines) = content {
            lines.drain(..start);
        }
    }
    dropped
}

/// What the bundle holds, for a reader who has nothing else.
fn readme(input: &Input) -> String {
    let mut text = format!(
        "# Devagotchi diagnostics\n\n\
         Made by the {} from build `{}` ({} channel), covering {} to {} (UTC).\n\
         Every file was redacted before it was written: `manifest.json` says how many secrets \
         each rule replaced with `<redacted>`, and how many old lines were dropped to stay \
         under {} MB.\n\n\
         ## Files\n\n\
         - `manifest.json`: schema version, build, channel, OS, the window, the files, the \
         redaction counts, dropped lines and notes.\n",
        input.made_by,
        input.build,
        input.channel,
        input.since,
        input.until,
        MAX_BYTES / (1024 * 1024)
    );
    for (path, _) in &input.parts {
        text.push_str(&format!("- `{path}`: {}\n", describe(path)));
    }
    text.push_str(
        "\n## Log lines\n\n\
         Each `.jsonl` file is one JSON object per line, oldest first, with `ts` (RFC 3339 UTC), \
         `level`, `target`, `process` (`hub`, `link`, `broker`, `mcp`), `request_id` when the \
         line belongs to a call, and the event's own fields: `tool`, `machine`, `ms`, \
         `outcome`, `message`. One tool call carries the same `request_id` in every process it \
         passed, so it can be followed across files.\n\n\
         ## Hops\n\n\
         A call's `hops` are how long each step took, in microseconds: `hub` (the hub's whole \
         call), `link` (over a machine's link, as the hub timed it), `machine` (the same call as \
         the machine's link timed it), `adapter` (`devagotchi mcp`'s whole call), `ipc` (a \
         request to the broker), `broker` (the broker's handling) and `render` (a document's \
         render child).\n",
    );
    if !input.notes.is_empty() {
        text.push_str("\n## Notes\n\n");
        for note in &input.notes {
            text.push_str(&format!("- {note}\n"));
        }
    }
    text
}

/// What a part is, by its path.
fn describe(path: &str) -> &'static str {
    match path.rsplit('/').next().unwrap_or(path) {
        "hub.jsonl" => "the hub's log lines in the window",
        "broker.jsonl" => "a broker's log lines in the window",
        "link.jsonl" => "a machine link's log lines in the window",
        "mcp.jsonl" => "`devagotchi mcp`'s log lines in the window",
        "calls.jsonl" => "tool calls: request id, tool, machine, outcome, ms, hops and token cost",
        "usage.json" => "calls and cost per tool",
        "client.jsonl" => {
            "the browser's own buffer: failed requests with their ids, errors, timings"
        }
        "config.json" => "the settings, secrets replaced with `<redacted>`",
        _ => "gathered by its maker",
    }
}

/// The files a bundle holds, with their sizes: what `diagnostics_get` lists.
pub fn list(bytes: &[u8]) -> Result<Vec<(String, u64)>, String> {
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|error| error.to_string())?;
    (0..archive.len())
        .map(|at| {
            let file = archive.by_index(at).map_err(|error| error.to_string())?;
            let name = file.name().map_err(|error| error.to_string())?.to_string();
            Ok((name, file.size()))
        })
        .collect()
}

/// One file of a bundle as text, at most `most` bytes of it (cut at a line), and whether it
/// was cut.
pub fn read(bytes: &[u8], path: &str, most: usize) -> Result<(String, bool), String> {
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|error| error.to_string())?;
    let mut file = archive
        .by_name(path)
        .map_err(|_| format!("the bundle has no file {path}"))?;
    let mut raw = Vec::new();
    file.by_ref()
        .take(most as u64 + 1)
        .read_to_end(&mut raw)
        .map_err(|error| error.to_string())?;
    let mut text = String::from_utf8_lossy(&raw).into_owned();
    if text.len() <= most {
        return Ok((text, false));
    }
    let mut cut = most;
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    let cut = text[..cut].rfind('\n').map_or(cut, |line| line + 1);
    text.truncate(cut);
    Ok((text, true))
}
