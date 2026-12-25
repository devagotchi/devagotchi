//! What is taken out of a command's output, and out of a command line, before the view, the AI or
//! the run's record sees it: the values the run knows are secret, private keys, the token shapes of
//! the services a deployment uses, bearer and basic credentials, passwords in URLs and `key=value`
//! pairs named like secrets. The claim link stays: it is the operator's by design (ADR 0020).
//!
//! Scrubbing is a second wall, not the first: no secret is an input the AI can give the run, and
//! the operator types every secret on their own page or terminal (deploy/SETUP.md, rule 2).

#[cfg(test)]
mod tests;

use std::sync::LazyLock;

use regex::Regex;

/// What a removed secret is replaced with.
pub const REMOVED: &str = "[removed]";

/// Shapes that are secrets wherever they appear.
static SHAPES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        // A PEM private key, whole.
        r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
        // GitHub tokens (classic and fine-grained), GitLab, Slack, Stripe, SendGrid, AWS keys.
        r"\bgh[pousr]_[A-Za-z0-9]{20,}\b",
        r"\bgithub_pat_[A-Za-z0-9_]{20,}\b",
        r"\bglpat-[A-Za-z0-9_-]{20,}\b",
        r"\bxox[abposr]-[A-Za-z0-9-]{10,}\b",
        r"\b[rs]k_(?:live|test)_[A-Za-z0-9]{16,}\b",
        r"\bSG\.[A-Za-z0-9_-]{16,}\.[A-Za-z0-9_-]{16,}\b",
        r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
        // A JSON Web Token.
        r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b",
    ]
    .iter()
    .map(|shape| Regex::new(shape).expect("a scrub shape compiles"))
    .collect()
});

/// `Authorization: Bearer …`, `Basic …`, and `token …` after an authorization header.
static AUTHORIZATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(bearer|basic)\s+[A-Za-z0-9._~+/=-]{8,}").expect("compiles")
});

/// A password inside a URL: `scheme://user:password@host`.
static URL_PASSWORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([a-z][a-z0-9+.-]*://[^\s:/@]+):[^\s@/]+@").expect("compiles"));

/// `password=…`, `api_key: …`, `"token": "…"`: a pair whose name says it holds a secret.
static PAIR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b([a-z0-9_.-]*(?:password|passwd|secret|token|api[_-]?key|private[_-]?key|access[_-]?key)[a-z0-9_.-]*)("?\s*[=:]\s*"?)([^\s"',;]+)"#,
    )
    .expect("compiles")
});

/// Words a pair named like a secret holds when it says a fact, not a secret
/// (`ssh_password_auth=no`, `password_login=closed`): kept.
const PLAIN: &[&str] = &[
    "yes", "no", "true", "false", "on", "off", "unknown", "none", "null", "set", "unset",
    "enabled", "disabled", "required", "optional", "open", "closed",
];

/// `text` with every secret taken out: each of `known` (values the run holds as secret, at least 6
/// characters so a short word is not erased everywhere), then every shape above.
pub fn scrub(text: &str, known: &[String]) -> String {
    let mut out = text.to_string();
    for value in known.iter().filter(|value| value.chars().count() >= 6) {
        out = out.replace(value.as_str(), REMOVED);
    }
    for shape in SHAPES.iter() {
        out = shape.replace_all(&out, REMOVED).into_owned();
    }
    out = AUTHORIZATION
        .replace_all(&out, |caps: &regex::Captures<'_>| {
            format!("{} {REMOVED}", &caps[1])
        })
        .into_owned();
    out = URL_PASSWORD
        .replace_all(&out, |caps: &regex::Captures<'_>| {
            format!("{}:{REMOVED}@", &caps[1])
        })
        .into_owned();
    PAIR.replace_all(&out, |caps: &regex::Captures<'_>| {
        if caps[3] == *REMOVED || PLAIN.contains(&caps[3].to_ascii_lowercase().as_str()) {
            caps[0].to_string()
        } else {
            format!("{}{}{REMOVED}", &caps[1], &caps[2])
        }
    })
    .into_owned()
}
