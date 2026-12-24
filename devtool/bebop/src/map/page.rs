//! A page `bebop map` writes and what every kind of page shares: its text now and regenerated,
//! the generated block (the only part rewritten in a page a person also writes), and links
//! made again from the folder the text is copied into.

use crate::engines::markdown::{self, BEGIN, END};
use crate::tree::Tree;

/// One generated page: its path from the root, its text now (empty when it does not exist) and
/// its text regenerated, both with `\n` line endings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Page {
    pub path: String,
    pub kept: String,
    pub fresh: String,
}

/// The text of `path` now, with `\n` line endings; empty when there is no such file.
pub(crate) fn kept(tree: &Tree, path: &str) -> Result<String, String> {
    if tree.is_file(path) {
        Ok(markdown::lf(&tree.read(path)?))
    } else {
        Ok(String::new())
    }
}

/// `text` with the body of its generated block made `body`: everything up to the end of the
/// block's first line and from `<!-- bebop:generated end -->` on stays as written.
pub(crate) fn fill(path: &str, text: &str, body: &[String]) -> Result<String, String> {
    let begin = text.find(BEGIN).ok_or_else(|| {
        format!("{path} has no generated block: add a line `{BEGIN}: … -->` and a line `{END}`")
    })?;
    let head = text[begin..]
        .find('\n')
        .map(|at| begin + at + 1)
        .ok_or_else(|| format!("{path}: the generated block's first line has no end"))?;
    let end = text[head..]
        .find(END)
        .map(|at| head + at)
        .ok_or_else(|| format!("{path}: the generated block has no line `{END}`: add it"))?;
    Ok(format!(
        "{}{}{}",
        &text[..head],
        body.join("\n"),
        &text[end..]
    ))
}

/// A path from the folder `from` to the repository path `to`.
pub(crate) fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    let to: Vec<&str> = to.split('/').filter(|p| !p.is_empty()).collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; from.len() - common];
    parts.extend(&to[common..]);
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}

/// A path to the repository path `to` from any folder `depth` folders below the root: up to the
/// root, then down, so one text resolves the same from every folder at that depth.
pub(crate) fn through_root(depth: usize, to: &str) -> String {
    let up = "../".repeat(depth);
    if to.is_empty() {
        up.trim_end_matches('/').to_owned()
    } else {
        format!("{up}{to}")
    }
}

/// `text`, written in the file `from`, with each relative link outside code (as
/// `crate::engines::markdown` reads links) made by `link` from the repository path it leads
/// to, its `#fragment` kept. Every other byte stays.
pub(crate) fn rebase(from: &str, text: &str, link: &dyn Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fences = markdown::Fences::default();
    for line in text.split_inclusive('\n') {
        if fences.code(line) {
            out.push_str(line);
        } else {
            out.push_str(&rebase_line(from, line, link));
        }
    }
    out
}

/// One line of `rebase`, outside fenced code.
fn rebase_line(from: &str, line: &str, link: &dyn Fn(&str) -> String) -> String {
    let masked = markdown::outside_code(line);
    let mut out = String::with_capacity(line.len());
    let mut copied = 0;
    for (at, _) in masked.match_indices("](") {
        let start = at + 2;
        if start < copied {
            // Inside a target already made.
            continue;
        }
        let end = markdown::target_end(&line[start..]) + start;
        let target = &line[start..end];
        let Some(to) = markdown::local(target).and_then(|path| markdown::resolve(from, path))
        else {
            continue;
        };
        let anchor = target.find('#').map_or("", |at| &target[at..]);
        out.push_str(&line[copied..start]);
        out.push_str(&link(&to));
        out.push_str(anchor);
        copied = end;
    }
    out.push_str(&line[copied..]);
    out
}
