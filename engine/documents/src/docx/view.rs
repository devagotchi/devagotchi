//! The XML view of a part (the Go bridge's pretty view, kept): an element a line, indented by
//! depth, with an element that holds only text (or nothing) kept whole on its line, so a run's
//! text is never split from its tags. The view only adds indentation and line breaks between
//! tokens and leaves out whitespace between tags (which Word ignores); every other byte is the
//! part's own, and the view remembers where each came from ([`View::source`]), so an edit made
//! in the view changes exactly those bytes of the part and copies the rest as they were.

use devagotchi_contracts::BridgeResult;

use super::xml::{Kind, tokens};

/// A run of the view copied from the part: `len` bytes at `view` in the view, at `source` in
/// the part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Run {
    view: usize,
    source: usize,
    len: usize,
}

/// A part's XML view and where its bytes came from.
#[derive(Debug)]
pub struct View {
    pub text: String,
    runs: Vec<Run>,
}

impl View {
    /// The view of `xml`, the part named `part`, checked well-formed first.
    pub fn of(xml: &str, part: &str) -> BridgeResult<Self> {
        let tokens = tokens(xml, part)?;
        let mut view = View {
            text: String::with_capacity(xml.len() + xml.len() / 4),
            runs: Vec::new(),
        };
        let mut depth = 0usize;
        let mut at = 0;
        while at < tokens.len() {
            let token = tokens[at];
            let next = |n: usize| tokens.get(at + n).map(|token| token.kind);
            match token.kind {
                Kind::Text if xml[token.start..token.end].trim().is_empty() => at += 1,
                Kind::Text | Kind::Empty => {
                    view.line(xml, depth, token.start, token.end);
                    at += 1;
                }
                Kind::Close => {
                    depth = depth.saturating_sub(1);
                    view.line(xml, depth, token.start, token.end);
                    at += 1;
                }
                // An element that holds only text, whitespace included, stays on one line.
                Kind::Open if next(1) == Some(Kind::Text) && next(2) == Some(Kind::Close) => {
                    view.line(xml, depth, token.start, tokens[at + 2].end);
                    at += 3;
                }
                Kind::Open if next(1) == Some(Kind::Close) => {
                    view.line(xml, depth, token.start, tokens[at + 1].end);
                    at += 2;
                }
                Kind::Open => {
                    view.line(xml, depth, token.start, token.end);
                    depth += 1;
                    at += 1;
                }
            }
        }
        Ok(view)
    }

    fn line(&mut self, xml: &str, depth: usize, start: usize, end: usize) {
        for _ in 0..depth {
            self.text.push_str("  ");
        }
        self.runs.push(Run {
            view: self.text.len(),
            source: start,
            len: end - start,
        });
        self.text.push_str(&xml[start..end]);
        self.text.push('\n');
    }

    /// The part's bytes the view's `start..end` shows: from the first byte of the part in it
    /// to the last, or `None` when it holds only what the view added (indentation and line
    /// breaks).
    pub fn source(&self, start: usize, end: usize) -> Option<(usize, usize)> {
        let first = self.runs.partition_point(|run| run.view + run.len <= start);
        let mut from = None;
        let mut to = None;
        for run in &self.runs[first..] {
            if run.view >= end {
                break;
            }
            let lo = start.max(run.view);
            let hi = end.min(run.view + run.len);
            if lo < hi {
                from.get_or_insert(run.source + (lo - run.view));
                to = Some(run.source + (hi - run.view));
            }
        }
        Some((from?, to?))
    }

    /// The view's lines, each with its line break.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.text.split_inclusive('\n')
    }
}

/// `new` as part bytes: the view's form undone. A line break (with a carriage return before
/// it) is dropped, and so are the spaces and tabs after it when a tag or the end follows them,
/// so lines copied from the view and changed go back as the part's bytes. Text that starts a
/// line keeps its spaces.
pub fn compact(new: &str) -> String {
    let mut out = String::with_capacity(new.len());
    for (n, line) in new.split('\n').enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let trimmed = line.trim_start_matches([' ', '\t']);
        if trimmed.starts_with('<') || (n > 0 && trimmed.is_empty()) {
            out.push_str(trimmed);
        } else {
            out.push_str(line);
        }
    }
    out
}

/// The view's line most like `old`'s first line that holds anything, for a miss: its number
/// (from 0) and its text, or `None` when nothing is close. A line equal but for whitespace
/// is named first; otherwise the line sharing the longest start and end with it, when that
/// is at least a quarter of it.
pub fn closest(view: &str, old: &str) -> Option<(usize, String)> {
    let wanted = old.lines().map(str::trim).find(|line| !line.is_empty())?;
    let squeeze = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let wanted_squeezed = squeeze(wanted);
    let mut best: Option<(usize, usize, &str)> = None;
    for (n, line) in view.lines().enumerate() {
        let line = line.trim();
        if squeeze(line) == wanted_squeezed {
            return Some((n, line.to_owned()));
        }
        let score = shared(line, wanted);
        if best.is_none_or(|(_, known, _)| score > known) {
            best = Some((n, score, line));
        }
    }
    let (n, score, line) = best?;
    (score * 4 >= wanted.len()).then(|| (n, line.to_owned()))
}

/// Bytes `a` and `b` share at their start and at their end.
fn shared(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let front = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let back = a[front..]
        .iter()
        .rev()
        .zip(b[front..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    front + back
}
