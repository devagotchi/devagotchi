//! Where a secret named by a reference is kept and opened: the one seam every consumer goes through
//! (the `devagotchi secret` command, its askpass, the setup run and its page, the deploy tools).
//! [`SecretSource`] is the trait; the local store on this computer ([`LocalStore`], Vaultix's
//! stand-in until the person has Vaultix) is its one implementation today, and [`this_computer`]
//! the one place that chooses it. Vaultix's client plugs in there, as a second implementation, for
//! the references it holds; nothing else in the product reads the local store.

#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::{key::Keychain, reference::Reference, refusal::VaultError, store::Store};

/// Where secrets named by reference are kept: save one, list them, open one for the process that
/// uses it, forget one. No method answers a value but [`SecretSource::open`].
pub trait SecretSource: Send + Sync {
    /// Where they are and where the key is, for the person.
    fn place(&self) -> Result<Place, VaultError>;
    /// Every secret kept, by reference: names, folders and times, never a value.
    fn list(&self) -> Result<Vec<Listed>, VaultError>;
    /// Keep `value` as `reference`, in place of one kept there before.
    fn save(&self, reference: &Reference, value: &str) -> Result<Listed, VaultError>;
    /// The value `reference` names: for the process that uses it (ssh's askpass), never an answer.
    fn open(&self, reference: &Reference) -> Result<Zeroizing<String>, VaultError>;
    /// Forget `reference`.
    fn remove(&self, reference: &Reference) -> Result<Listed, VaultError>;
}

/// This computer's source of secrets: today the local store in `state`, its key in the OS keychain
/// (or, with none, its key file). The one place a source is chosen.
pub fn this_computer(state: &Path) -> Arc<dyn SecretSource> {
    Arc::new(LocalStore::new(state, Arc::from(crate::key::os())))
}

/// The value the reference `text` names, from `source`.
pub fn resolve(source: &dyn SecretSource, text: &str) -> Result<Zeroizing<String>, VaultError> {
    source.open(&Reference::parse(text)?)
}

/// The secrets of `source` whose name is `name`, wherever they are.
pub fn named(source: &dyn SecretSource, name: &str) -> Result<Vec<Listed>, VaultError> {
    Ok(source
        .list()?
        .into_iter()
        .filter(|s| s.name == name)
        .collect())
}

/// Longest value: 64 KiB (a private key fits; a file does not belong here).
pub const MAX_VALUE_BYTES: usize = 64 * 1024;

/// Milliseconds since 1970, the vault's one clock.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// `at` (milliseconds since 1970) as people read it, in UTC: `2026-12-24 21:14 UTC`.
pub fn when(at: u64) -> String {
    let secs = at / 1000;
    let (days, rest) = (secs / 86_400, secs % 86_400);
    // Days since 1970-01-01 to a civil date (Howard Hinnant's civil_from_days).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        rest / 3_600,
        (rest % 3_600) / 60
    )
}

/// Where the local store's data key is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyAt {
    /// In the OS keychain, under `devagotchi-vault/<id>`.
    Keychain,
    /// In `vault.key`, only its owner may read it: this computer has no keychain.
    File,
}

/// One secret as it is listed: its reference and when it was saved; never its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listed {
    /// `vaultix://<project>/<environment>/<path>#<NAME>`.
    pub reference: String,
    pub name: String,
    /// Its path inside its environment (`servers/vm140`).
    pub folder: String,
    pub saved_at: u64,
    /// Its file does not read as a secret's: why, in words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damaged: Option<String>,
}

/// Where the secrets and their key are, for the person: said by `devagotchi secret list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    pub dir: String,
    /// Where its key is; `None` until the first secret is saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<KeyAt>,
    /// The keychain, by the name the person knows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keychain: Option<String>,
    /// The key file, when this computer has no keychain, and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why_file: Option<String>,
}

impl Place {
    /// Where the key is, in words.
    pub fn key_words(&self) -> String {
        match self.key {
            Some(KeyAt::Keychain) => format!(
                "kept by {}",
                self.keychain
                    .as_deref()
                    .unwrap_or("this computer's keychain")
            ),
            Some(KeyAt::File) => format!(
                "in {}, which only you may read: this computer has no keychain ({})",
                self.key_file.as_deref().unwrap_or("vault.key"),
                self.why_file.as_deref().unwrap_or("none found")
            ),
            None => "none yet: nothing is kept".to_string(),
        }
    }
}

/// The local store on this computer, its key in `keychain`.
pub struct LocalStore {
    store: Store,
    keychain: Arc<dyn Keychain>,
}

impl LocalStore {
    /// The local store of the state directory `state`: `<state>/.userdata/secrets`.
    pub fn new(state: &Path, keychain: Arc<dyn Keychain>) -> LocalStore {
        let dir = state.join(crate::store::DIR[0]).join(crate::store::DIR[1]);
        LocalStore {
            store: Store::at(dir),
            keychain,
        }
    }
}

impl SecretSource for LocalStore {
    fn place(&self) -> Result<Place, VaultError> {
        self.store.place()
    }
    fn list(&self) -> Result<Vec<Listed>, VaultError> {
        self.store.list()
    }
    fn save(&self, reference: &Reference, value: &str) -> Result<Listed, VaultError> {
        self.store.save(self.keychain.as_ref(), reference, value)
    }
    fn open(&self, reference: &Reference) -> Result<Zeroizing<String>, VaultError> {
        self.store.open(self.keychain.as_ref(), reference)
    }
    fn remove(&self, reference: &Reference) -> Result<Listed, VaultError> {
        self.store.remove(self.keychain.as_ref(), reference)
    }
}
