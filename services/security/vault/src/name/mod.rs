//! The rules a secret's name and its folder follow, checked wherever one arrives (the command
//! line, a tool, the page, the setup plan): a name is an environment variable's (`VM140_SSH_PASSWORD`:
//! upper-case letters, digits and underscores, a letter first), so the person, the AI and a script
//! all say it the same way; a folder is a reference's project, environment and path
//! (`local/setup/servers/vm140`, [`crate::reference`]): lower-case words of letters, digits, `.`,
//! `-` and `_`, at most six deep. Neither is ever a name Windows keeps for a device (`CON`, `nul`),
//! so both are a file's and a folder's name on every system.

#[cfg(test)]
mod tests;

use crate::refusal::VaultError;

/// Longest name: 64 characters.
pub const MAX_NAME: usize = 64;
/// Longest word of a folder: 64 characters.
pub const MAX_WORD: usize = 64;
/// Deepest folder: six words, a project and an environment, then a path of four
/// (`local/setup/servers/vm140/ssh/root`).
pub const MAX_DEPTH: usize = 6;

/// The device names Windows keeps, in any case and with any extension.
const DEVICES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM0", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
    "COM8", "COM9", "LPT0", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn a_device(word: &str) -> bool {
    let stem = word.split('.').next().unwrap_or(word);
    DEVICES
        .iter()
        .any(|device| device.eq_ignore_ascii_case(stem))
}

/// A secret's name, checked.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(String);

impl Name {
    /// `text` as a name, or what a name must be.
    pub fn parse(text: &str) -> Result<Name, VaultError> {
        let bad = |why: &str| {
            VaultError::new(
                "vault_name_invalid",
                format!(
                    "{text:?} is not a secret's name: {why}. A name is written like an environment variable: upper-case letters, digits and underscores, a letter first, at most {MAX_NAME} (VM140_SSH_PASSWORD)."
                ),
            )
        };
        let first = text.chars().next().ok_or_else(|| bad("it is empty"))?;
        if text.chars().count() > MAX_NAME {
            return Err(bad("it is too long"));
        }
        if !first.is_ascii_uppercase() {
            return Err(bad("it does not start with an upper-case letter"));
        }
        if !text
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(bad("it holds something other than A-Z, 0-9 and _"));
        }
        if a_device(text) {
            return Err(bad("Windows keeps it for a device"));
        }
        Ok(Name(text.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A folder, checked: one to six words joined by `/`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Folder(String);

impl Folder {
    /// `text` as a folder (a `/` at either end is dropped), or what a folder must be.
    pub fn parse(text: &str) -> Result<Folder, VaultError> {
        let trimmed = text.trim_matches('/');
        let bad = |why: &str| {
            VaultError::new(
                "vault_folder_invalid",
                format!(
                    "{text:?} is not a vault folder: {why}. A folder says what the secret is for, in lower-case words of letters, digits, '.', '-' and '_' joined by '/', at most {MAX_DEPTH} deep (servers/vm140)."
                ),
            )
        };
        if trimmed.is_empty() {
            return Err(bad("it is empty"));
        }
        let words: Vec<&str> = trimmed.split('/').collect();
        if words.len() > MAX_DEPTH {
            return Err(bad("it is too deep"));
        }
        for word in &words {
            let first = word
                .chars()
                .next()
                .ok_or_else(|| bad("it has an empty word"))?;
            if word.chars().count() > MAX_WORD {
                return Err(bad("a word is too long"));
            }
            if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
                return Err(bad("a word does not start with a letter or a digit"));
            }
            if !word.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_')
            }) {
                return Err(bad(
                    "a word holds something other than a-z, 0-9, '.', '-' and '_'",
                ));
            }
            if word.ends_with('.') {
                return Err(bad("a word ends with '.'"));
            }
            if a_device(word) {
                return Err(bad("Windows keeps a word of it for a device"));
            }
        }
        Ok(Folder(words.join("/")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Its words, outermost first.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.0.split('/')
    }
}

impl std::fmt::Display for Folder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// `value` (a server's address, a host's name) as the start of a name: upper-case, every run of
/// other characters one `_`, and `SERVER_` before one that starts with a digit
/// (`vm140.example.com` is `VM140_EXAMPLE_COM`, `203.0.113.5` is `SERVER_203_0_113_5`).
pub fn name_word(value: &str) -> String {
    let mut out = String::new();
    for c in value.trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_uppercase());
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    let out = out.trim_end_matches('_').to_string();
    match out.chars().next() {
        Some(first) if first.is_ascii_uppercase() => out,
        _ => format!("SERVER_{out}"),
    }
}

/// `value` as one word of a folder: lower-case, every run of other characters one `-`
/// (`VM140` is `vm140`, `203.0.113.5` stays as it is).
pub fn folder_word(value: &str) -> String {
    let mut out = String::new();
    for c in value.trim().chars() {
        if c.is_ascii_alphanumeric() || c == '.' {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_matches(|c| c == '-' || c == '.').to_string();
    if out.is_empty() {
        "server".to_string()
    } else {
        out
    }
}
