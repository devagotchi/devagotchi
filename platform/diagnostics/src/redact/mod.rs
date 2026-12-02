//! Secrets taken out of everything a diagnostics bundle holds, before it is written
//! (dev build and diagnostics spec, section 4). Each rule replaces what it finds with
//! [`REDACTED`] in place, never dropping the line, and counts what it replaced, so the
//! bundle's manifest says how many of each were taken out.
//!
//! The rules, in the order they run:
//! - `private_key`: a PEM private key block, whole.
//! - `url_password`: the password of a URL that carries one (`postgres://user:pw@host`).
//! - `secret_field`: the value of a field whose name says it is secret (`password`,
//!   `client_secret`, `token`, `api_key`, `claim_code`, ...), as JSON (`"name": "value"`) or as
//!   an assignment (`NAME=value`).
//! - `bearer`: the token after `Bearer `.
//! - `token_prefix`: a token by its well-known prefix (`ghp_`, `github_pat_`, `sk-`, `xoxb-`,
//!   `AKIA`, this hub's own `dgk_`, ...).

use std::collections::BTreeMap;

use serde_json::Value;

#[cfg(test)]
mod tests;

/// What every secret becomes.
pub const REDACTED: &str = "<redacted>";

/// The rules' names, as the manifest counts them.
pub const RULES: [&str; 5] = [
    "private_key",
    "url_password",
    "secret_field",
    "bearer",
    "token_prefix",
];

/// Words that make a field's name a secret's.
const SECRET_NAMES: [&str; 12] = [
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "claim_code",
    "enroll_code",
    "private_key",
    "authorization",
    "cookie",
    "credential",
];

/// Prefixes that make a word a token, each with the fewest characters that follow it.
const TOKEN_PREFIXES: [(&str, usize); 13] = [
    ("github_pat_", 20),
    ("ghp_", 20),
    ("gho_", 20),
    ("ghu_", 20),
    ("ghs_", 20),
    ("ghr_", 20),
    ("glpat-", 16),
    ("xoxb-", 16),
    ("xoxp-", 16),
    ("sk-ant-", 16),
    ("sk-", 20),
    ("AKIA", 16),
    ("dgk_", 16),
];

fn token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~' | '+' | '/' | '=')
}

/// Counts what it took out, rule by rule, across everything it was given.
#[derive(Debug, Default, Clone)]
pub struct Redactor {
    counts: BTreeMap<&'static str, u64>,
}

impl Redactor {
    /// How many each rule replaced, every rule named.
    pub fn counts(&self) -> BTreeMap<&'static str, u64> {
        let mut all: BTreeMap<&'static str, u64> = RULES.iter().map(|rule| (*rule, 0)).collect();
        all.extend(self.counts.iter().map(|(rule, n)| (*rule, *n)));
        all
    }

    pub fn total(&self) -> u64 {
        self.counts.values().sum()
    }

    fn count(&mut self, rule: &'static str) {
        *self.counts.entry(rule).or_default() += 1;
    }

    /// `text` with every secret the rules find replaced.
    pub fn text(&mut self, text: &str) -> String {
        let text = self.private_keys(text);
        let text = self.url_passwords(&text);
        let text = self.secret_fields(&text);
        let text = self.bearers(&text);
        self.token_prefixes(&text)
    }

    /// `value` with every secret-named field's value replaced, and every string redacted.
    pub fn json(&mut self, value: &mut Value) {
        match value {
            Value::Object(fields) => {
                for (name, field) in fields.iter_mut() {
                    // A count is never a secret (`text_tokens`); a secret is a string.
                    if secret_name(name) && field.is_string() {
                        if field.as_str() != Some(REDACTED) {
                            self.count("secret_field");
                        }
                        *field = Value::String(REDACTED.into());
                    } else {
                        self.json(field);
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|item| self.json(item)),
            Value::String(text) => *text = self.text(text),
            _ => {}
        }
    }

    fn private_keys(&mut self, text: &str) -> String {
        const BEGIN: &str = "-----BEGIN ";
        const END: &str = "-----END ";
        const DASHES: &str = "-----";
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find(BEGIN) {
            let after = &rest[start + BEGIN.len()..];
            let header = after.find(DASHES).map(|close| &after[..close]);
            let block_end = after.find(END).and_then(|end| {
                let tail = &after[end + END.len()..];
                tail.find(DASHES)
                    .map(|close| end + END.len() + close + DASHES.len())
            });
            match (header, block_end) {
                (Some(header), Some(block_end)) if header.contains("PRIVATE KEY") => {
                    out.push_str(&rest[..start]);
                    out.push_str(REDACTED);
                    self.count("private_key");
                    rest = &after[block_end..];
                }
                _ => {
                    out.push_str(&rest[..start + BEGIN.len()]);
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }

    fn url_passwords(&mut self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find("://") {
            let authority_start = at + 3;
            out.push_str(&rest[..authority_start]);
            let after = &rest[authority_start..];
            let authority_end = after
                .find(|c: char| {
                    matches!(c, '/' | '?' | '#' | '"' | '\'' | '<' | '>') || c.is_whitespace()
                })
                .unwrap_or(after.len());
            let authority = &after[..authority_end];
            match authority
                .rfind('@')
                .and_then(|at| authority[..at].find(':').map(|colon| (colon, at)))
            {
                Some((colon, at)) if &authority[colon + 1..at] != REDACTED && colon + 1 < at => {
                    out.push_str(&authority[..=colon]);
                    out.push_str(REDACTED);
                    out.push_str(&authority[at..]);
                    self.count("url_password");
                }
                _ => out.push_str(authority),
            }
            rest = &after[authority_end..];
        }
        out.push_str(rest);
        out
    }

    fn secret_fields(&mut self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        loop {
            // The next `"name": "value"` or `NAME=value` whose name is a secret's.
            let Some((name_end, value_start, value_end)) = next_assignment(rest) else {
                out.push_str(rest);
                return out;
            };
            let value = &rest[value_start..value_end];
            out.push_str(&rest[..name_end]);
            out.push_str(&rest[name_end..value_start]);
            if value != REDACTED && !value.is_empty() {
                out.push_str(REDACTED);
                self.count("secret_field");
            } else {
                out.push_str(value);
            }
            rest = &rest[value_end..];
        }
    }

    fn bearers(&mut self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(found) = find_ascii_case(rest, "bearer ") {
            let token_start = found + 7;
            out.push_str(&rest[..token_start]);
            let after = &rest[token_start..];
            let token_end = after.find(|c: char| !token_char(c)).unwrap_or(after.len());
            if token_end >= 8 && &after[..token_end] != REDACTED {
                out.push_str(REDACTED);
                self.count("bearer");
            } else {
                out.push_str(&after[..token_end]);
            }
            rest = &after[token_end..];
        }
        out.push_str(rest);
        out
    }

    fn token_prefixes(&mut self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        let mut previous: Option<char> = None;
        'scan: while !rest.is_empty() {
            let boundary =
                previous.is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_' && c != '-');
            if boundary {
                for (prefix, least) in TOKEN_PREFIXES {
                    if let Some(after) = rest.strip_prefix(prefix) {
                        let tail = after.find(|c: char| !token_char(c)).unwrap_or(after.len());
                        if tail >= least {
                            out.push_str(REDACTED);
                            self.count("token_prefix");
                            rest = &after[tail..];
                            previous = Some('>');
                            continue 'scan;
                        }
                    }
                }
            }
            let c = rest.chars().next().expect("not empty");
            out.push(c);
            previous = Some(c);
            rest = &rest[c.len_utf8()..];
        }
        out
    }
}

/// Whether a field named `name` holds a secret.
pub fn secret_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    SECRET_NAMES.iter().any(|word| name.contains(word))
}

/// The first `needle` (ASCII, lowercase) in `text`, ignoring ASCII case.
fn find_ascii_case(text: &str, needle: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let wanted = needle.as_bytes();
    (0..bytes.len().saturating_sub(wanted.len() - 1)).find(|&at| {
        bytes[at..at + wanted.len()]
            .iter()
            .zip(wanted)
            .all(|(have, want)| have.to_ascii_lowercase() == *want)
    })
}

/// The next secret assignment in `text`: where its name ends, and where its value starts and
/// ends. A JSON string field (`"client_secret": "abc"`) or an assignment (`API_TOKEN=abc`).
fn next_assignment(text: &str) -> Option<(usize, usize, usize)> {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        // A JSON name: "…" then optional spaces, a colon, optional spaces, and a string.
        if bytes[at] == b'"'
            && let Some(len) = text[at + 1..].find('"')
        {
            let name = &text[at + 1..at + 1 + len];
            let mut cursor = at + 1 + len + 1;
            while cursor < bytes.len() && bytes[cursor] == b' ' {
                cursor += 1;
            }
            if cursor < bytes.len() && bytes[cursor] == b':' && secret_name(name) {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor] == b' ' {
                    cursor += 1;
                }
                if cursor < bytes.len()
                    && bytes[cursor] == b'"'
                    && let Some(value_len) = string_end(&text[cursor + 1..])
                {
                    return Some((at + 1 + len + 1, cursor + 1, cursor + 1 + value_len));
                }
            }
            at += 1 + len + 1;
            continue;
        }
        // An assignment: a name of [A-Za-z0-9_] then `=` and a value up to whitespace.
        if bytes[at] == b'='
            && at > 0
            && let Some(name_start) = text[..at]
                .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .map(|i| i + 1)
                .or(Some(0))
            && name_start < at
            && secret_name(&text[name_start..at])
        {
            let value_end = text[at + 1..]
                .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '&' | ',' | ';'))
                .map_or(text.len(), |end| at + 1 + end);
            return Some((at, at + 1, value_end));
        }
        at += 1;
    }
    None
}

/// The length of a JSON string's body, up to its closing quote, escapes skipped.
fn string_end(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'"' => return Some(at),
            _ => at += 1,
        }
    }
    None
}
