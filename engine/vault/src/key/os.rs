//! This computer's own keychain, through `keyring-core` and the store crate of the system it runs
//! on: Windows Credential Manager (a generic credential kept on this computer only, `Local`), the
//! macOS login keychain, or the Secret Service on a Linux desktop's session bus. Another system,
//! or a Linux with no session bus, has none ([`super::KeychainError::Absent`]).

use std::collections::HashMap;
use std::sync::Arc;

use keyring_core::{Entry, Error, api::CredentialStore};
use zeroize::Zeroizing;

use super::{Keychain, KeychainError, NoKeychain, SERVICE};

/// The OS keychain, through one `keyring-core` store.
struct Os {
    store: Arc<CredentialStore>,
    label: &'static str,
}

/// This computer's keychain, or [`NoKeychain`] saying why it has none.
pub fn os() -> Box<dyn Keychain> {
    match store() {
        Ok((store, label)) => Box::new(Os { store, label }),
        Err(why) => Box::new(NoKeychain(why)),
    }
}

#[cfg(windows)]
fn store() -> Result<(Arc<CredentialStore>, &'static str), String> {
    let store: Arc<CredentialStore> =
        windows_native_keyring_store::Store::new().map_err(|error| error.to_string())?;
    Ok((store, "Windows Credential Manager"))
}

#[cfg(target_os = "macos")]
fn store() -> Result<(Arc<CredentialStore>, &'static str), String> {
    let store: Arc<CredentialStore> =
        apple_native_keyring_store::keychain::Store::new().map_err(|error| error.to_string())?;
    Ok((store, "the macOS login keychain"))
}

#[cfg(target_os = "linux")]
fn store() -> Result<(Arc<CredentialStore>, &'static str), String> {
    // No session bus (a server, a container) or nothing answering on it: no Secret Service.
    let store: Arc<CredentialStore> = zbus_secret_service_keyring_store::Store::new()
        .map_err(|error| format!("no Secret Service answers on this session's bus: {error}"))?;
    Ok((store, "the Secret Service (GNOME Keyring, KWallet)"))
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn store() -> Result<(Arc<CredentialStore>, &'static str), String> {
    Err("this build has no keychain store for this system".to_string())
}

impl Os {
    fn entry(&self, account: &str) -> Result<Entry, KeychainError> {
        let target = format!("{SERVICE}/{account}");
        let mut modifiers: HashMap<&str, &str> = HashMap::new();
        if cfg!(windows) {
            // Named plainly in Credential Manager, and kept on this computer only.
            modifiers.insert("target", &target);
            modifiers.insert("persistence", "Local");
        }
        let modifiers = (!modifiers.is_empty()).then_some(&modifiers);
        self.store
            .build(SERVICE, account, modifiers)
            .map_err(|error| refused(&error))
    }
}

fn refused(error: &Error) -> KeychainError {
    KeychainError::Refused(error.to_string())
}

impl Keychain for Os {
    fn label(&self) -> String {
        self.label.to_string()
    }

    fn get(&self, account: &str) -> Result<Option<Zeroizing<String>>, KeychainError> {
        let entry = self.entry(account)?;
        for attempt in 1..=TRIES {
            match entry.get_password() {
                Ok(secret) => return Ok(Some(Zeroizing::new(secret))),
                // Credential Manager can answer "not found" for a credential another process
                // is writing beside it: an absence is believed only when it is said again.
                Err(Error::NoEntry) if attempt < TRIES => again(attempt),
                Err(Error::NoEntry) => return Ok(None),
                Err(error) => return Err(refused(&error)),
            }
        }
        Ok(None)
    }

    fn set(&self, account: &str, secret: &str) -> Result<(), KeychainError> {
        let entry = self.entry(account)?;
        for attempt in 1..=TRIES {
            entry
                .set_password(secret)
                .map_err(|error| refused(&error))?;
            // Kept only when a read gives it back (seen once in eighteen runs of six processes
            // at once: a write Credential Manager said it made, and did not keep).
            if self
                .get(account)?
                .is_some_and(|kept| kept.as_str() == secret)
            {
                return Ok(());
            }
            again(attempt);
        }
        Err(KeychainError::Refused(format!(
            "{} did not keep the key after {TRIES} writes",
            self.label
        )))
    }

    fn delete(&self, account: &str) -> Result<(), KeychainError> {
        let entry = self.entry(account)?;
        for attempt in 1..=TRIES {
            match entry.delete_credential() {
                Ok(()) | Err(Error::NoEntry) => {}
                Err(error) => return Err(refused(&error)),
            }
            // Gone only when reads say so again and again (a delete that answered "not found"
            // may not have run, and one read may answer "not found" for what is there).
            if self.get(account)?.is_none() {
                return Ok(());
            }
            again(attempt);
        }
        Err(KeychainError::Refused(format!(
            "{} still holds the key after {TRIES} deletes",
            self.label
        )))
    }
}

/// How many times a keychain is asked before its "not found" is believed. Credential Manager was
/// seen to answer "not found" for a credential another process wrote beside it, and, with eight
/// processes writing at once, to lose one it had kept (1 of 480, gone for `cmdkey` too, on
/// Windows 11, 2026-12-24): what is asked again here is the first, not the second.
const TRIES: u32 = 4;

/// A short wait before asking again, longer each time.
fn again(attempt: u32) {
    std::thread::sleep(std::time::Duration::from_millis(50 * u64::from(attempt)));
}
