//! What `get_recent_tool_calls` keeps of a call, on both surfaces: its arguments and its
//! answer, each cut to its bound (`MAX_CALL_ARGUMENTS_BYTES`, `MAX_CALL_OUTPUT_BYTES`) after
//! secrets are redacted, so neither a password typed into a command nor a token a file held
//! is kept in memory or shown again (G8).
//!
//! Redaction is by rule, and every rule is in [`RULES`], tested one by one: a field whose name
//! says it is a secret (`password`, `token`, `api_key`, ...), a private key block, a bearer or
//! basic credential, a token by its well-known prefix (`ghp_`, `sk-`, `AKIA`, ...), a password
//! in a URL, and `name=value` or `--name value` where the name says it is a secret. It errs
//! towards redacting: a value that only looks like a secret is redacted too. It cannot know a
//! secret by its value alone, so a password with no name beside it is kept as written; the
//! bound keeps what is kept short.

use devagotchi_contracts::{MAX_CALL_ARGUMENTS_BYTES, MAX_CALL_OUTPUT_BYTES};
use rmcp::model::{CallToolResponse, ContentBlock, JsonObject};
use serde_json::Value;

/// What a redacted secret reads as.
pub const REDACTED: &str = "[redacted]";

/// A field or a name that holds a secret contains one of these (case ignored).
const SECRET_WORDS: [&str; 12] = [
    "password",
    "passwd",
    "passphrase",
    "secret",
    "token",
    "api_key",
    "apikey",
    "access_key",
    "private_key",
    "authorization",
    "credential",
    "cookie",
];

/// Prefixes of well-known tokens: GitHub, GitLab, Slack, OpenAI and Anthropic, Stripe, AWS,
/// Google, npm, Hugging Face. A run of at least [`MIN_TOKEN`] token characters after one, at
/// the start of a word, is a token.
const TOKEN_PREFIXES: [&str; 18] = [
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "sk-",
    "sk_live_",
    "rk_live_",
    "AKIA",
    "ASIA",
    "AIza",
    "npm_",
    "hf_",
];
const MIN_TOKEN: usize = 12;

/// Each text rule, by name, in the order applied.
pub const RULES: [(&str, fn(&str) -> String); 5] = [
    ("private_key_block", private_keys),
    ("bearer_or_basic", bearer),
    ("token_prefix", token_prefixes),
    ("url_password", url_password),
    ("named_value", named_values),
];

/// `text` with every secret a rule finds replaced by [`REDACTED`].
pub fn redact(text: &str) -> String {
    RULES
        .iter()
        .fold(text.to_owned(), |text, (_, rule)| rule(&text))
}

/// A call's arguments as kept: JSON, secret fields and secrets in the text redacted, cut.
pub fn arguments(arguments: Option<&JsonObject>) -> Option<String> {
    let mut value = Value::Object(arguments?.clone());
    redact_fields(&mut value);
    let text = serde_json::to_string(&value).ok()?;
    Some(cut(redact(&text), MAX_CALL_ARGUMENTS_BYTES))
}

/// A call's answer as kept: its JSON answer with secret fields redacted, else its text (an
/// image as its type), or a protocol error's message; secrets redacted, cut.
pub fn output(answer: &Result<CallToolResponse, rmcp::ErrorData>) -> Option<String> {
    let text = match answer {
        Ok(CallToolResponse::Complete(result)) => match result
            .structured_content
            .clone()
            .or_else(|| crate::outputs::payload(result).filter(|_| result.content.len() == 1))
        {
            Some(mut value) => {
                redact_fields(&mut value);
                serde_json::to_string(&value).ok()?
            }
            None => result
                .content
                .iter()
                .map(|block| match block {
                    ContentBlock::Text(text) => text.text.clone(),
                    ContentBlock::Image(image) => format!("[image {}]", image.mime_type),
                    // rmcp's ContentBlock is non-exhaustive: audio, resources, and any later kind.
                    _ => "[content]".to_owned(),
                })
                .collect::<Vec<_>>()
                .join("\n"),
        },
        Ok(_) => return None,
        Err(error) => error.message.to_string(),
    };
    Some(cut(redact(&text), MAX_CALL_OUTPUT_BYTES))
}

fn secret_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    SECRET_WORDS.iter().any(|word| name.contains(word))
}

/// Every object field, at any depth, whose name says it holds a secret.
fn redact_fields(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            for (name, field) in fields.iter_mut() {
                if secret_name(name) && !field.is_null() {
                    *field = Value::String(REDACTED.into());
                } else {
                    redact_fields(field);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(redact_fields),
        _ => {}
    }
}

/// At most `most` bytes, cut on a character with `…` when longer.
pub fn cut(mut text: String, most: usize) -> String {
    if text.len() > most {
        let mut end = most.saturating_sub('…'.len_utf8());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
        text.push('…');
    }
    text
}

fn token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-_.~+/=".contains(c)
}

/// Where the run of token characters starting at `from` ends.
fn token_end(text: &str, from: usize) -> usize {
    text[from..]
        .find(|c: char| !token_char(c))
        .map_or(text.len(), |at| from + at)
}

/// `-----BEGIN ... PRIVATE KEY-----` to its `-----END ...-----`, or to the end when cut.
fn private_keys(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some(start) = rest.find("-----BEGIN ") {
        let block = &rest[start..];
        let header = block[11..].find("-----").map(|at| 11 + at + 5);
        match header {
            Some(header) if block[..header].contains("PRIVATE KEY") => {
                out.push_str(&rest[..start]);
                out.push_str("[redacted private key]");
                let end = block[header..].find("-----END ").and_then(|at| {
                    let from = header + at + 9;
                    block[from..].find("-----").map(|close| from + close + 5)
                });
                rest = end.map_or("", |end| &block[end..]);
            }
            _ => {
                out.push_str(&rest[..start + 11]);
                rest = &rest[start + 11..];
            }
        }
    }
    out + rest
}

/// `Bearer <credential>` and `Basic <credential>`, any case.
fn bearer(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let mut out = String::new();
    let mut at = 0;
    while let Some(found) = ["bearer ", "basic "]
        .iter()
        .filter_map(|scheme| lower[at..].find(scheme).map(|i| (at + i, scheme.len())))
        .min()
    {
        let (start, length) = found;
        let value = start + length;
        let end = token_end(text, value);
        out.push_str(&text[at..value]);
        if end - value >= 8 {
            out.push_str(REDACTED);
        } else {
            out.push_str(&text[value..end]);
        }
        at = end;
    }
    out + &text[at..]
}

/// A token by its prefix, at the start of a word.
fn token_prefixes(text: &str) -> String {
    let mut out = String::new();
    let (mut at, mut from) = (0, 0);
    while let Some(start) = TOKEN_PREFIXES
        .iter()
        .filter_map(|prefix| text[from..].find(prefix).map(|i| from + i))
        .min()
    {
        let word_start = text[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'));
        let end = token_end(text, start);
        if word_start && end - start >= MIN_TOKEN {
            out.push_str(&text[at..start]);
            out.push_str(REDACTED);
            (at, from) = (end, end);
        } else {
            // Every prefix starts with an ASCII character, so the next byte starts one too.
            from = start + 1;
        }
    }
    out + &text[at..]
}

/// `scheme://user:password@host`: the password.
fn url_password(text: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    while let Some(i) = text[at..].find("://") {
        let user_start = at + i + 3;
        let authority_end = text[user_start..]
            .find(|c: char| c == '/' || c.is_whitespace() || "\"'<>".contains(c))
            .map_or(text.len(), |end| user_start + end);
        let authority = &text[user_start..authority_end];
        match (authority.rfind('@'), authority.find(':')) {
            (Some(atsign), Some(colon)) if colon < atsign && colon + 1 < atsign => {
                out.push_str(&text[at..user_start + colon + 1]);
                out.push_str(REDACTED);
                at = user_start + atsign;
            }
            _ => {
                out.push_str(&text[at..user_start]);
                at = user_start;
            }
        }
    }
    out + &text[at..]
}

/// `NAME=value`, `"name": "value"`, `name: value` and `--name value`, where the name says it
/// holds a secret: the value.
fn named_values(text: &str) -> String {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let mut out = String::new();
    let (mut at, mut from) = (0, 0);
    while let Some(i) = text[from..].find(word) {
        let start = from + i;
        let end = text[start..]
            .find(|c: char| !word(c))
            .map_or(text.len(), |e| start + e);
        from = end;
        if !secret_name(&text[start..end]) {
            continue;
        }
        let flag = text[start..end].starts_with("--");
        let rest = &text[end..];
        // Quotes, also escaped ones (`\"` inside a JSON string), around the name and value.
        let quotes = ['"', '\'', '\\'];
        let gap = rest
            .trim_start_matches(quotes)
            .trim_start_matches([' ', '\t']);
        let value_from = if let Some(after) = gap.strip_prefix(['=', ':']) {
            after
                .trim_start_matches([' ', '\t'])
                .trim_start_matches(quotes)
        } else if flag && rest.starts_with(' ') && !rest[1..].starts_with(['-', ' ']) {
            &rest[1..]
        } else {
            continue;
        };
        let value_start = text.len() - value_from.len();
        let value_end = value_from
            .find(|c: char| c.is_whitespace() || "\"'\\,;&}<>)".contains(c))
            .map_or(text.len(), |e| value_start + e);
        let value = &text[value_start..value_end];
        if value.is_empty()
            || value == REDACTED
            || ["bearer", "basic"].contains(&value.to_ascii_lowercase().as_str())
        {
            continue;
        }
        out.push_str(&text[at..value_start]);
        out.push_str(REDACTED);
        at = value_end;
        from = value_end;
    }
    out + &text[at..]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each rule with text it must redact (and what must be gone) and text it must keep.
    const CASES: [(&str, &[(&str, &str)], &[&str]); 5] = [
        (
            "private_key_block",
            &[
                (
                    "a\n-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaA\n-----END OPENSSH PRIVATE KEY-----\nz",
                    "b3BlbnNzaA",
                ),
                ("-----BEGIN RSA PRIVATE KEY-----\nMIIEcut", "MIIEcut"),
            ],
            &["-----BEGIN CERTIFICATE-----\nMIIBcert\n-----END CERTIFICATE-----"],
        ),
        (
            "bearer_or_basic",
            &[
                (
                    "curl -H 'Authorization: Bearer abcdef123456789'",
                    "abcdef123456789",
                ),
                (
                    "authorization: basic dXNlcjpwYXNzd29yZA==",
                    "dXNlcjpwYXNzd29yZA",
                ),
            ],
            &["a bearer of bad news", "basic usage"],
        ),
        (
            "token_prefix",
            &[
                (
                    "push with ghp_A1b2C3d4E5f6G7h8I9j0",
                    "ghp_A1b2C3d4E5f6G7h8I9j0",
                ),
                ("key=sk-ant-api03-abcdefghijkl", "sk-ant-api03-abcdefghijkl"),
                (
                    "disk-usage then sk-proj-0123456789abc",
                    "sk-proj-0123456789abc",
                ),
                ("AKIAIOSFODNN7EXAMPLE", "AKIAIOSFODNN7EXAMPLE"),
            ],
            &[
                "the disk-usage-report-for-2026 is ready",
                "ghp_short",
                "task-runner-for-everything",
            ],
        ),
        (
            "url_password",
            &[
                ("postgres://app:s3cr3t@db:5432/app", "s3cr3t"),
                ("see https://me:pa55@example.com/x and more", "pa55"),
            ],
            &["https://example.com:8443/path", "https://me@example.com/"],
        ),
        (
            "named_value",
            &[
                ("export DB_PASSWORD=hunter2 && run", "hunter2"),
                (r#"{"api_key": "abc123"}"#, "abc123"),
                ("tool --token xyz789 --verbose", "xyz789"),
                (r#"{"command":"export TOKEN=\"t0k3n\" && go"}"#, "t0k3n"),
                ("client_secret: shh", "shh"),
            ],
            &[
                "max_concurrent=4",
                "token_end is a function",
                "password_hint",
            ],
        ),
    ];

    #[test]
    fn every_rule_redacts_its_secrets_and_keeps_ordinary_text() {
        assert_eq!(CASES.len(), RULES.len(), "a case for every rule");
        for ((name, secrets, kept), (rule_name, rule)) in CASES.iter().zip(RULES.iter()) {
            assert_eq!(name, rule_name, "cases follow RULES' order");
            for (text, secret) in *secrets {
                let once = rule(text);
                assert!(!once.contains(secret), "{name}: {text:?} became {once:?}");
                assert!(redact(text).contains("[redacted"), "{name}: {text:?}");
            }
            for text in *kept {
                assert_eq!(rule(text), *text, "{name} keeps {text:?}");
                assert_eq!(redact(text), *text, "every rule keeps {text:?}");
            }
        }
    }

    #[test]
    fn arguments_and_output_are_redacted_by_field_and_cut_to_their_bound() {
        let arguments = serde_json::json!({
            "command": "git push https://me:pa55@host/repo",
            "env": {"GITHUB_TOKEN": "plain", "nested": [{"password": 5}]},
            "zz_content": "x".repeat(4 * MAX_CALL_ARGUMENTS_BYTES),
        });
        let kept = super::arguments(arguments.as_object()).unwrap();
        assert!(kept.len() <= MAX_CALL_ARGUMENTS_BYTES, "{}", kept.len());
        assert!(kept.ends_with('…'));
        for secret in ["pa55", "plain", ":5"] {
            assert!(!kept.contains(secret), "{secret} in {kept}");
        }
        let answer: Result<CallToolResponse, rmcp::ErrorData> =
            Ok(rmcp::model::CallToolResult::structured(serde_json::json!({
                "text": format!("token: abcdef {}", "y".repeat(3 * MAX_CALL_OUTPUT_BYTES)),
            }))
            .into());
        let output = super::output(&answer).unwrap();
        assert!(output.len() <= MAX_CALL_OUTPUT_BYTES);
        assert!(!output.contains("abcdef"), "{output:.80}");
        let refused: Result<CallToolResponse, rmcp::ErrorData> = Err(
            rmcp::ErrorData::invalid_params("password=hunter2 refused", None),
        );
        assert!(!super::output(&refused).unwrap().contains("hunter2"));
        assert_eq!(super::arguments(None), None);
    }

    #[test]
    fn a_cut_keeps_whole_characters_within_its_bound() {
        assert_eq!(cut("€€€€".into(), 7), "€…");
        assert_eq!(cut("short".into(), 7), "short");
    }
}
