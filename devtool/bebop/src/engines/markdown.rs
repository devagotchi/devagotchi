//! What the docs engines and the cards read in a Markdown document: its front matter, its
//! first heading and its links, as `.ai/` writes them (ADR 0009). The front matter is the lines
//! between a first line `---` and the next line `---`, each `key: value` split at its first
//! colon and trimmed. A link is `](target)`, outside fenced code blocks and inline code; a
//! generated block (`<!-- bebop:generated begin` … `<!-- bebop:generated end -->`) marks its
//! links as generated. `crate::map` lends this reading to its cards as `table_prefix` lends the
//! migrations.

use std::collections::BTreeMap;

use crate::tree;

/// The line a generated block starts on begins with this.
pub(crate) const BEGIN: &str = "<!-- bebop:generated begin";
/// The line a generated block ends on.
pub(crate) const END: &str = "<!-- bebop:generated end -->";

/// A file's text with Windows line endings made `\n`.
pub(crate) fn lf(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// The front matter's `key: value` pairs, when the text starts with `---` … `---`.
pub(crate) fn front_matter(text: &str) -> Option<BTreeMap<String, String>> {
    let rest = text.strip_prefix("---\n")?;
    let mut fields = BTreeMap::new();
    for line in rest.lines() {
        if line == "---" {
            return Some(fields);
        }
        if let Some((key, value)) = line.split_once(':') {
            fields.insert(key.trim().to_owned(), value.trim().to_owned());
        }
    }
    None
}

/// The text of the first `# ` heading.
pub(crate) fn title(text: &str) -> Option<&str> {
    text.lines().find_map(|line| {
        line.strip_prefix("# ")
            .filter(|rest| !rest.is_empty())
            .map(str::trim)
    })
}

/// A date as `YYYY-MM-DD`.
pub fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let number = |part: &str, len: usize| {
        (part.len() == len && part.chars().all(|c| c.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    match parts.as_slice() {
        [year, month, day] => {
            number(year, 4).is_some()
                && number(month, 2).is_some_and(|m| (1..=12).contains(&m))
                && number(day, 2).is_some_and(|d| (1..=31).contains(&d))
        }
        _ => false,
    }
}

/// One link in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Link {
    /// The line it is on, from 1.
    pub line: usize,
    /// What is between `](` and `)`, as written.
    pub target: String,
    /// It is inside a generated block.
    pub generated: bool,
}

/// Follows a document's fenced code blocks, line by line.
#[derive(Debug, Default)]
pub(crate) struct Fences(Option<(char, usize)>);

impl Fences {
    /// Whether `line`, the next line of the document, is fenced code: an opening or closing
    /// fence (three or more backticks or tildes) or a line between them.
    pub(crate) fn code(&mut self, line: &str) -> bool {
        let trimmed = line.trim_start();
        let run = |c: char| trimmed.chars().take_while(|x| *x == c).count();
        if let Some((c, len)) = self.0 {
            if run(c) >= len && trimmed.trim_start_matches(c).trim().is_empty() {
                self.0 = None;
            }
            return true;
        }
        if let Some(c) = ['`', '~'].into_iter().find(|c| run(*c) >= 3) {
            self.0 = Some((c, run(c)));
            return true;
        }
        false
    }
}

/// The text of every heading of `level` (`## …` for 2) outside fenced code, in order.
pub(crate) fn headings(text: &str, level: usize) -> Vec<&str> {
    let marker = format!("{} ", "#".repeat(level));
    let mut fences = Fences::default();
    text.lines()
        .filter(|line| !fences.code(line))
        .filter_map(|line| line.strip_prefix(marker.as_str()))
        .map(str::trim)
        .collect()
}

/// Every `](target)` outside fenced code blocks and inline code.
pub(crate) fn links(text: &str) -> Vec<Link> {
    let mut found = Vec::new();
    let mut fences = Fences::default();
    let mut generated = false;
    for (number, line) in text.lines().enumerate() {
        if fences.code(line) {
            continue;
        }
        if line.contains(BEGIN) {
            generated = true;
        }
        for target in targets(&outside_code(line)) {
            found.push(Link {
                line: number + 1,
                target,
                generated,
            });
        }
        if line.contains(END) {
            generated = false;
        }
    }
    found
}

/// `line` with each inline code span blanked, every byte where it was.
pub(crate) fn outside_code(line: &str) -> String {
    let bytes = line.as_bytes();
    let ticks = |from: usize| bytes[from..].iter().take_while(|b| **b == b'`').count();
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'`' {
            let c = line[at..].chars().next().unwrap_or(' ');
            out.push(c);
            at += c.len_utf8();
            continue;
        }
        let run = ticks(at);
        let mut look = at + run;
        let mut close = None;
        while look < bytes.len() {
            if bytes[look] == b'`' {
                let n = ticks(look);
                if n == run {
                    close = Some(look);
                    break;
                }
                look += n;
            } else {
                look += 1;
            }
        }
        match close {
            Some(close) => {
                out.extend(std::iter::repeat_n(' ', close + run - at));
                at = close + run;
            }
            None => {
                out.push_str(&line[at..at + run]);
                at += run;
            }
        }
    }
    out
}

/// The targets of the `](…)` in one line.
fn targets(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("](") {
        rest = &rest[at + 2..];
        found.push(rest[..target_end(rest)].to_owned());
    }
    found
}

/// Where the target that starts `rest` (what follows a `](`) ends: after a whole `<…>`, or at
/// the space before a title or the closing parenthesis (balanced ones kept).
pub(crate) fn target_end(rest: &str) -> usize {
    if rest.starts_with('<') {
        return rest.find('>').map_or(rest.len(), |end| end + 1);
    }
    let mut depth = 0;
    for (i, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return i,
            ')' => depth -= 1,
            c if c.is_whitespace() => return i,
            _ => {}
        }
    }
    rest.len()
}

/// The path a link names in the tree, without its `#fragment`; `None` for what is not a path
/// in the tree: an absolute URL (`scheme:`), an anchor (`#…`), a path from the site's root
/// (`/…`), a `<…>` or a `{…}` template.
pub(crate) fn local(target: &str) -> Option<&str> {
    if target.is_empty()
        || target.starts_with(['#', '/', '<'])
        || target.contains('{')
        || has_scheme(target)
    {
        return None;
    }
    let path = target.split('#').next().unwrap_or("");
    (!path.is_empty()).then_some(path)
}

fn has_scheme(target: &str) -> bool {
    target.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    })
}

/// `path` as written in the document `from`, as a path from the tree's root (`""` is the
/// root); `None` when it climbs above the root.
pub(crate) fn resolve(from: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = tree::parent(from)
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// The links of `from` that are paths in the tree, each with where it leads (`None` above the
/// root).
pub(crate) fn local_links(from: &str, text: &str) -> Vec<(Link, Option<String>)> {
    links(text)
        .into_iter()
        .filter_map(|link| {
            let to = local(&link.target).map(|path| resolve(from, path))?;
            Some((link, to))
        })
        .collect()
}

/// The links as a finding names them: `` `target` (line n) ``, joined.
pub(crate) fn listed(links: &[&Link]) -> String {
    links
        .iter()
        .map(|link| format!("`{}` (line {})", link.target, link.line))
        .collect::<Vec<_>>()
        .join(", ")
}
