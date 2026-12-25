//! A secret named as Vaultix names it (`.ai/connections/plans/connections-gateway.md`, X5):
//! `vaultix://<project>/<environment>/<path>#<NAME>`. The local store keeps a secret at the same
//! words (`<project>/<environment>/<path>/<NAME>.sealed`), so a reference written today resolves
//! unchanged once the person has Vaultix and its client takes over (`crate::source`).
//!
//! What the setup run keeps before a person has Vaultix is in the project [`LOCAL`] and the
//! environment [`SETUP`]: `vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD`.

#[cfg(test)]
mod tests;

use crate::name::{Folder, Name};
use crate::refusal::VaultError;

/// What every reference starts with.
pub const SCHEME: &str = "vaultix://";
/// The project the local store keeps the setup's secrets in, before the person has Vaultix.
pub const LOCAL: &str = "local";
/// The environment the setup's secrets are in.
pub const SETUP: &str = "setup";

/// A secret, by its project, environment, path and name: never its value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Reference {
    /// The project and the environment (one word each), then the path's words: `local/setup/servers/vm140`.
    folder: Folder,
    name: Name,
}

impl Reference {
    /// `text` as a reference, or what one must be.
    pub fn parse(text: &str) -> Result<Reference, VaultError> {
        let bad = |why: &str| {
            VaultError::new(
                "vault_reference_invalid",
                format!(
                    "{text:?} is not a secret's reference: {why}. A reference is vaultix://<project>/<environment>/<path>#<NAME> (vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD)."
                ),
            )
        };
        let rest = text
            .strip_prefix(SCHEME)
            .ok_or_else(|| bad("it does not start with vaultix://"))?;
        let (folder, name) = rest
            .split_once('#')
            .ok_or_else(|| bad("it names no secret after #"))?;
        let folder = Folder::parse(folder).map_err(|error| bad(&error.message))?;
        if folder.words().count() < 2 {
            return Err(bad("it names no project and environment"));
        }
        Ok(Reference {
            folder,
            name: Name::parse(name)?,
        })
    }

    /// `name` at `path` in the setup's own place of the local store (`vaultix://local/setup/<path>#NAME`).
    pub fn setup(path: Option<&Folder>, name: Name) -> Reference {
        let folder = match path {
            Some(path) => format!("{LOCAL}/{SETUP}/{path}"),
            None => format!("{LOCAL}/{SETUP}"),
        };
        Reference {
            folder: Folder::parse(&folder).expect("local/setup and a checked path are a folder"),
            name,
        }
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    /// Its project, environment and path, as the folders the local store keeps it in.
    pub fn folder(&self) -> &Folder {
        &self.folder
    }

    pub fn project(&self) -> &str {
        self.folder.words().next().expect("a project")
    }

    pub fn environment(&self) -> &str {
        self.folder.words().nth(1).expect("an environment")
    }

    /// Its path inside the environment (`servers/vm140`); empty at the environment's top.
    pub fn path(&self) -> String {
        self.folder.words().skip(2).collect::<Vec<_>>().join("/")
    }
}

impl std::fmt::Display for Reference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{SCHEME}{}#{}", self.folder, self.name)
    }
}
