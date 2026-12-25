//! A refusal, the same on every surface (the CLI, the MCP tools, the setup run's page): a stable
//! code and what happened, in words that say what to do next. It never carries a value.

/// A vault refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultError {
    pub code: &'static str,
    pub message: String,
}

impl VaultError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The disk refused `what`: the vault's folder could not be read or written.
    pub fn io(what: &str, error: std::io::Error) -> Self {
        Self::new(
            "vault_io",
            format!(
                "{what}: {error}. Check the disk this computer keeps Devagotchi's state on, then try again."
            ),
        )
    }
}

impl std::fmt::Display for VaultError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for VaultError {}
