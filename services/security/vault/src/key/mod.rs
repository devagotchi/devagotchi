//! Where the vault's data key is kept: the OS keychain this computer has (Windows Credential
//! Manager, the macOS login keychain, the Secret Service of a Linux desktop), through
//! `keyring-core` and that system's own store crate; or, only where this computer has none (a
//! Linux server with no session bus, a system this build has no store for), a key file only its
//! owner may read, and the vault says so (`vault.json`'s `key`, `devagotchi secret list`).
//!
//! A keychain that is there but refuses (locked, denied) is never passed over for the file: the
//! vault refuses, with the keychain's own words.

mod os;
#[cfg(test)]
mod tests;

use zeroize::Zeroizing;

pub use os::os;

/// The service every vault's key is kept under in the keychain; the account is the vault's id.
pub const SERVICE: &str = "devagotchi-vault";

/// Why the keychain did not do what was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeychainError {
    /// This computer has no keychain to keep a key in: the key file is used, and said.
    Absent(String),
    /// The keychain is there and refused: locked, denied, or broken. Never passed over.
    Refused(String),
}

impl std::fmt::Display for KeychainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KeychainError::Absent(why) => write!(f, "no keychain on this computer: {why}"),
            KeychainError::Refused(why) => write!(f, "the keychain refused: {why}"),
        }
    }
}

/// A keychain: one secret per account, under [`SERVICE`].
pub trait Keychain: Send + Sync {
    /// Its name, as the person knows it (`Windows Credential Manager`).
    fn label(&self) -> String;
    /// The secret kept for `account`, or `None` when there is none.
    fn get(&self, account: &str) -> Result<Option<Zeroizing<String>>, KeychainError>;
    /// Keep `secret` for `account`, in place of any before.
    fn set(&self, account: &str, secret: &str) -> Result<(), KeychainError>;
    /// Forget `account`'s secret; none kept is no error.
    fn delete(&self, account: &str) -> Result<(), KeychainError>;
}

/// No keychain: every call answers [`KeychainError::Absent`] with `why`, so the vault keeps its key
/// in the key file. What a system with none is given.
pub struct NoKeychain(pub String);

impl Keychain for NoKeychain {
    fn label(&self) -> String {
        "none".to_string()
    }
    fn get(&self, _account: &str) -> Result<Option<Zeroizing<String>>, KeychainError> {
        Err(KeychainError::Absent(self.0.clone()))
    }
    fn set(&self, _account: &str, _secret: &str) -> Result<(), KeychainError> {
        Err(KeychainError::Absent(self.0.clone()))
    }
    fn delete(&self, _account: &str) -> Result<(), KeychainError> {
        Err(KeychainError::Absent(self.0.clone()))
    }
}

/// A keychain in memory, for the tests of every crate that keeps secrets (feature
/// `test-support`): what an OS keychain does, gone with the process.
#[cfg(any(test, feature = "test-support"))]
#[derive(Default)]
pub struct Memory {
    kept: std::sync::Mutex<std::collections::HashMap<String, Zeroizing<String>>>,
    /// When set, every call refuses with it (a locked keychain).
    pub refuse: Option<String>,
}

#[cfg(any(test, feature = "test-support"))]
impl Memory {
    /// A locked keychain: every call refuses with `why`.
    pub fn refusing(why: &str) -> Self {
        Self {
            refuse: Some(why.to_string()),
            ..Self::default()
        }
    }

    /// Whether it keeps a secret for `account`.
    pub fn holds(&self, account: &str) -> bool {
        self.kept
            .lock()
            .expect("memory keychain")
            .contains_key(account)
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Keychain for Memory {
    fn label(&self) -> String {
        "a keychain in memory (tests)".to_string()
    }
    fn get(&self, account: &str) -> Result<Option<Zeroizing<String>>, KeychainError> {
        if let Some(why) = &self.refuse {
            return Err(KeychainError::Refused(why.clone()));
        }
        Ok(self
            .kept
            .lock()
            .expect("memory keychain")
            .get(account)
            .cloned())
    }
    fn set(&self, account: &str, secret: &str) -> Result<(), KeychainError> {
        if let Some(why) = &self.refuse {
            return Err(KeychainError::Refused(why.clone()));
        }
        self.kept
            .lock()
            .expect("memory keychain")
            .insert(account.to_string(), Zeroizing::new(secret.to_string()));
        Ok(())
    }
    fn delete(&self, account: &str) -> Result<(), KeychainError> {
        if let Some(why) = &self.refuse {
            return Err(KeychainError::Refused(why.clone()));
        }
        self.kept.lock().expect("memory keychain").remove(account);
        Ok(())
    }
}
