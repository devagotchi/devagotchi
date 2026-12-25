//! The local store, Vaultix's stand-in on this computer: `<state>/.userdata/secrets/`, a folder per
//! word of a reference (`local/setup/servers/vm140/`), one sealed file per secret named after it
//! (`VM140_SSH_PASSWORD.sealed`), and `vault.json`, which says where the data key is: in the OS
//! keychain (`keychain`), or, only where this computer has none, in `vault.key` beside it (`file`,
//! with why). Listing reads only references and times: it needs no key and opens nothing.
//!
//! The store is made by its first save, and forgotten with its last remove: an empty store keeps
//! no key in the keychain and no file. Nothing outside this crate reaches it but through
//! [`crate::source::SecretSource`].

mod files;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::{
    key::{Keychain, KeychainError},
    name::{Folder, MAX_DEPTH, Name},
    reference::Reference,
    refusal::VaultError,
    seal::{self, DataKey},
    source::{KeyAt, Listed, MAX_VALUE_BYTES, Place, now},
};

/// Where the store is in the state directory.
pub const DIR: [&str; 2] = [".userdata", "secrets"];
/// Where its key is (no secret in it).
pub const META: &str = "vault.json";
/// Its key, only where this computer has no keychain.
pub const KEY_FILE: &str = "vault.key";
/// Each secret's file: `<NAME>.sealed`.
pub const SUFFIX: &str = ".sealed";
/// The schema of `vault.json`.
pub const SCHEMA: &str = "devagotchi.vault/v1";
/// The schema of a secret's file.
pub const SECRET_SCHEMA: &str = "devagotchi.secret/v1";

#[derive(Debug, Serialize, Deserialize)]
struct Meta {
    schema: String,
    id: String,
    key: KeyAt,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keychain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    why_file: Option<String>,
    made_at: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct Stored {
    schema: String,
    reference: String,
    saved_at: u64,
    sealed: String,
}

/// The store at a folder.
#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}

fn not_found(reference: &Reference) -> VaultError {
    VaultError::new(
        "vault_not_found",
        format!(
            "no secret {reference} is kept on this computer. Save it yourself, typed at a hidden prompt: devagotchi secret set {reference}"
        ),
    )
}

fn listed(reference: &Reference, saved_at: u64, damaged: Option<String>) -> Listed {
    Listed {
        reference: reference.to_string(),
        name: reference.name().to_string(),
        folder: reference.path(),
        saved_at,
        damaged,
    }
}

impl Store {
    pub fn at(dir: PathBuf) -> Store {
        Store { dir }
    }

    fn meta(&self) -> Result<Option<Meta>, VaultError> {
        let path = self.dir.join(META);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(VaultError::io(
                    "the vault's vault.json could not be read",
                    error,
                ));
            }
        };
        let meta: Meta = serde_json::from_str(&text).map_err(|error| {
            VaultError::new(
                "vault_damaged",
                format!("{} does not read: {error}", path.display()),
            )
        })?;
        if meta.schema != SCHEMA {
            return Err(VaultError::new(
                "vault_damaged",
                format!(
                    "{} is schema {:?}; this build reads {SCHEMA:?}",
                    path.display(),
                    meta.schema
                ),
            ));
        }
        Ok(Some(meta))
    }

    /// Where the store and its key are.
    pub fn place(&self) -> Result<Place, VaultError> {
        let meta = self.meta()?;
        Ok(Place {
            dir: self.dir.display().to_string(),
            key: meta.as_ref().map(|m| m.key),
            keychain: meta.as_ref().and_then(|m| m.keychain.clone()),
            key_file: meta
                .as_ref()
                .filter(|m| m.key == KeyAt::File)
                .map(|_| self.dir.join(KEY_FILE).display().to_string()),
            why_file: meta.and_then(|m| m.why_file),
        })
    }

    /// Every secret kept, by reference; never a value.
    pub fn list(&self) -> Result<Vec<Listed>, VaultError> {
        let mut out = Vec::new();
        self.walk(&self.dir, &mut Vec::new(), &mut out)?;
        out.sort_by(|a, b| a.reference.cmp(&b.reference));
        Ok(out)
    }

    fn walk(
        &self,
        dir: &Path,
        words: &mut Vec<String>,
        out: &mut Vec<Listed>,
    ) -> Result<(), VaultError> {
        let unread = |e| VaultError::io("the vault's folder could not be read", e);
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(unread(error)),
        };
        for entry in entries {
            let entry = entry.map_err(unread)?;
            let file_name = entry.file_name().to_string_lossy().into_owned();
            if file_name.starts_with('.') {
                continue;
            }
            let kind = entry.file_type().map_err(unread)?;
            if kind.is_dir() && words.len() < MAX_DEPTH {
                words.push(file_name);
                self.walk(&entry.path(), words, out)?;
                words.pop();
            } else if let (true, Some(stem)) = (kind.is_file(), file_name.strip_suffix(SUFFIX))
                && words.len() >= 2
            {
                out.push(read_listed(&entry.path(), stem, &words.join("/")));
            }
        }
        Ok(())
    }

    fn file(&self, reference: &Reference) -> PathBuf {
        let mut path = self.dir.clone();
        path.extend(reference.folder().words());
        path.join(format!("{}{SUFFIX}", reference.name()))
    }

    /// The secret `reference` names, as listed, when it is kept.
    pub fn find(&self, reference: &Reference) -> Result<Option<Listed>, VaultError> {
        let text = reference.to_string();
        Ok(self.list()?.into_iter().find(|s| s.reference == text))
    }

    /// Seal `value` and keep it as `reference`, in place of one kept there before.
    pub fn save(
        &self,
        keychain: &dyn Keychain,
        reference: &Reference,
        value: &str,
    ) -> Result<Listed, VaultError> {
        if value.is_empty() || value.len() > MAX_VALUE_BYTES || value.contains('\0') {
            return Err(VaultError::new(
                "vault_value_invalid",
                format!(
                    "a value is 1 byte to {} KiB of text, with no NUL in it",
                    MAX_VALUE_BYTES / 1024
                ),
            ));
        }
        let (meta, key) = self.key(keychain, true)?;
        let sealed = seal::seal(
            &key,
            &seal::bound_to(
                &meta.id,
                reference.folder().as_str(),
                reference.name().as_str(),
            ),
            value,
        )?;
        let stored = Stored {
            schema: SECRET_SCHEMA.to_string(),
            reference: reference.to_string(),
            saved_at: now(),
            sealed,
        };
        let path = self.file(reference);
        let parent = path.parent().unwrap_or(&self.dir);
        files::private_dir(parent)
            .map_err(|e| VaultError::io("the secret's folder could not be made", e))?;
        let bytes = serde_json::to_vec_pretty(&stored).expect("a secret's file serializes");
        files::write_whole(&path, &bytes)
            .map_err(|e| VaultError::io("the secret could not be written", e))?;
        Ok(listed(reference, stored.saved_at, None))
    }

    /// The value of `reference`, opened: only for the process that uses it, never for an answer.
    pub fn open(
        &self,
        keychain: &dyn Keychain,
        reference: &Reference,
    ) -> Result<Zeroizing<String>, VaultError> {
        let kept = self.find(reference)?.ok_or_else(|| not_found(reference))?;
        if let Some(why) = kept.damaged {
            return Err(VaultError::new("vault_damaged", why));
        }
        let (meta, key) = self.key(keychain, false)?;
        let stored = read_stored(&self.file(reference))?;
        // Bound to where it is: a file moved from another folder or name does not open.
        seal::open(
            &key,
            &seal::bound_to(
                &meta.id,
                reference.folder().as_str(),
                reference.name().as_str(),
            ),
            &stored.sealed,
        )
    }

    /// Forget `reference`; the store's key goes with its last secret.
    pub fn remove(
        &self,
        keychain: &dyn Keychain,
        reference: &Reference,
    ) -> Result<Listed, VaultError> {
        let kept = self.find(reference)?.ok_or_else(|| not_found(reference))?;
        let path = self.file(reference);
        std::fs::remove_file(&path)
            .map_err(|e| VaultError::io("the secret could not be removed", e))?;
        // Its folders, when nothing else is in them.
        let mut dir = path.parent().map(Path::to_path_buf);
        while let Some(at) = dir.filter(|d| d != &self.dir && d.starts_with(&self.dir)) {
            if std::fs::remove_dir(&at).is_err() {
                break;
            }
            dir = at.parent().map(Path::to_path_buf);
        }
        if self.list()?.is_empty() {
            self.forget(keychain)?;
        }
        Ok(kept)
    }

    /// The empty store's key and `vault.json`, gone.
    fn forget(&self, keychain: &dyn Keychain) -> Result<(), VaultError> {
        let Some(meta) = self.meta()? else {
            return Ok(());
        };
        match meta.key {
            KeyAt::Keychain => keychain.delete(&meta.id).map_err(|error| {
                VaultError::new(
                    "vault_key_unavailable",
                    format!("the vault is empty, but its key could not be forgotten: {error}"),
                )
            })?,
            KeyAt::File => match std::fs::remove_file(self.dir.join(KEY_FILE)) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(VaultError::io(
                        "the vault's key file could not be removed",
                        error,
                    ));
                }
            },
        }
        std::fs::remove_file(self.dir.join(META))
            .map_err(|e| VaultError::io("vault.json could not be removed", e))
    }

    /// The store's id and data key; made first when `make` and there is no store yet.
    fn key(&self, keychain: &dyn Keychain, make: bool) -> Result<(Meta, DataKey), VaultError> {
        let Some(meta) = self.meta()? else {
            if make {
                return self.make(keychain);
            }
            return Err(VaultError::new(
                "vault_not_found",
                "no secret is kept on this computer yet",
            ));
        };
        let key = match meta.key {
            KeyAt::Keychain => {
                let named = meta
                    .keychain
                    .clone()
                    .unwrap_or_else(|| "the keychain".to_string());
                match keychain.get(&meta.id) {
                    Ok(Some(text)) => DataKey::decode(&text)?,
                    Ok(None) => {
                        return Err(VaultError::new(
                            "vault_key_missing",
                            format!(
                                "the vault's key is gone from {named}, so the values it sealed cannot be opened. Remove each (devagotchi secret remove REFERENCE) and save it again."
                            ),
                        ));
                    }
                    Err(error) => {
                        return Err(VaultError::new(
                            "vault_key_unavailable",
                            format!(
                                "the vault's key is in {named}, which does not answer now ({error}). Unlock it, or sign in to the desktop session that made the vault, and try again."
                            ),
                        ));
                    }
                }
            }
            KeyAt::File => {
                let path = self.dir.join(KEY_FILE);
                let unread = |e| VaultError::io("the vault's key file could not be read", e);
                if files::open_to_others(&path).map_err(unread)? {
                    return Err(VaultError::new(
                        "vault_key_exposed",
                        format!(
                            "{} may be read by others, so it is not used: make it yours alone (chmod 600 {}), and know that anyone who read it can open these values.",
                            path.display(),
                            path.display()
                        ),
                    ));
                }
                let text = Zeroizing::new(std::fs::read_to_string(&path).map_err(unread)?);
                DataKey::decode(&text)?
            }
        };
        Ok((meta, key))
    }

    /// A new store: its id and key, the key kept in the keychain, or where there is none in
    /// `vault.key`, and said so in `vault.json`.
    fn make(&self, keychain: &dyn Keychain) -> Result<(Meta, DataKey), VaultError> {
        files::private_dir(&self.dir)
            .map_err(|e| VaultError::io("the vault's folder could not be made", e))?;
        let mut id = [0u8; 16];
        getrandom::fill(&mut id).map_err(|error| {
            VaultError::new(
                "vault_unavailable",
                format!("this computer gave no randomness: {error}"),
            )
        })?;
        let id: String = id.iter().map(|b| format!("{b:02x}")).collect();
        let key = DataKey::random()?;
        let mut meta = Meta {
            schema: SCHEMA.to_string(),
            id,
            key: KeyAt::Keychain,
            keychain: Some(keychain.label()),
            why_file: None,
            made_at: now(),
        };
        match keychain.set(&meta.id, &key.encoded()) {
            Ok(()) => {
                let said = match keychain.get(&meta.id) {
                    Ok(Some(kept)) if kept.as_str() == key.encoded().as_str() => None,
                    Ok(Some(_)) => Some("it gave back another key".to_string()),
                    Ok(None) => Some("it kept nothing".to_string()),
                    Err(error) => Some(error.to_string()),
                };
                if let Some(said) = said {
                    let _ = keychain.delete(&meta.id);
                    return Err(VaultError::new(
                        "vault_key_unavailable",
                        format!("{} did not keep the vault's key: {said}", keychain.label()),
                    ));
                }
            }
            Err(KeychainError::Absent(why)) => {
                files::write_first(&self.dir.join(KEY_FILE), key.encoded().as_bytes())
                    .map_err(|e| VaultError::io("the vault's key file could not be written", e))?;
                meta.key = KeyAt::File;
                meta.keychain = None;
                meta.why_file = Some(why);
            }
            Err(KeychainError::Refused(why)) => {
                return Err(VaultError::new(
                    "vault_key_unavailable",
                    format!(
                        "{} refused to keep the vault's key ({why}). Unlock it and try again; the vault never falls back to a file while a keychain is here.",
                        keychain.label()
                    ),
                ));
            }
        }
        let bytes = serde_json::to_vec_pretty(&meta).expect("vault.json serializes");
        if let Err(error) = files::write_first(&self.dir.join(META), &bytes) {
            if meta.key == KeyAt::Keychain {
                let _ = keychain.delete(&meta.id);
            }
            return Err(VaultError::io(
                "vault.json could not be written (another process may be making the vault: try again)",
                error,
            ));
        }
        Ok((meta, key))
    }
}

fn read_stored(path: &Path) -> Result<Stored, VaultError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| VaultError::io("the secret could not be read", e))?;
    let stored: Stored = serde_json::from_str(&text).map_err(|error| {
        VaultError::new(
            "vault_damaged",
            format!("{} does not read as a secret: {error}", path.display()),
        )
    })?;
    if stored.schema != SECRET_SCHEMA {
        return Err(VaultError::new(
            "vault_damaged",
            format!(
                "{} is schema {:?}; this build reads {SECRET_SCHEMA:?}",
                path.display(),
                stored.schema
            ),
        ));
    }
    Ok(stored)
}

/// What a secret's file says of itself, checked against where it is.
fn read_listed(path: &Path, stem: &str, folder: &str) -> Listed {
    let reference = match (Folder::parse(folder), Name::parse(stem)) {
        (Ok(folder), Ok(name)) => {
            Reference::parse(&format!("{}{folder}#{name}", crate::reference::SCHEME))
        }
        (Err(error), _) | (_, Err(error)) => Err(error),
    };
    let Ok(reference) = reference else {
        return Listed {
            reference: format!("{}{folder}#{stem}", crate::reference::SCHEME),
            name: stem.to_string(),
            folder: folder.to_string(),
            saved_at: 0,
            damaged: Some(format!("{} is not where a secret is kept", path.display())),
        };
    };
    match read_stored(path) {
        Ok(stored) if stored.reference == reference.to_string() => {
            listed(&reference, stored.saved_at, None)
        }
        Ok(stored) => listed(
            &reference,
            0,
            Some(format!(
                "{} says it is {}: it was moved, and does not open where it is",
                path.display(),
                stored.reference
            )),
        ),
        Err(error) => listed(&reference, 0, Some(error.message)),
    }
}
