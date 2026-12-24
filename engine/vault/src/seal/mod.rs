//! A value sealed with AES-256-GCM (the hub's own choice, `engine/hub/src/identity/sealed.rs`),
//! under the vault's data key, with a fresh 96-bit nonce each time and the vault, folder and name
//! as its associated data: a sealed value moved under another name, into another folder or into
//! another vault does not open, and a changed byte does not open either.

#[cfg(test)]
mod tests;

use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use base64::{Engine, engine::general_purpose::STANDARD};
use zeroize::Zeroizing;

use crate::refusal::VaultError;

/// The data key's length: 256 bits.
pub const KEY_LEN: usize = 32;

/// The vault's data key, wiped when dropped.
pub struct DataKey(Zeroizing<[u8; KEY_LEN]>);

impl std::fmt::Debug for DataKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataKey")
    }
}

impl DataKey {
    /// A new key from the system's randomness.
    pub fn random() -> Result<DataKey, VaultError> {
        let mut bytes = Zeroizing::new([0u8; KEY_LEN]);
        getrandom::fill(bytes.as_mut()).map_err(|error| {
            VaultError::new(
                "vault_unavailable",
                format!("this computer gave no randomness for a key: {error}"),
            )
        })?;
        Ok(DataKey(bytes))
    }

    /// The key written as text (base64), for the keychain or the key file.
    pub fn encoded(&self) -> Zeroizing<String> {
        Zeroizing::new(STANDARD.encode(self.0.as_ref()))
    }

    /// The key from its text, or why it is no key.
    pub fn decode(text: &str) -> Result<DataKey, VaultError> {
        let bytes = Zeroizing::new(STANDARD.decode(text.trim()).map_err(|_| damaged_key())?);
        let array: [u8; KEY_LEN] = bytes.as_slice().try_into().map_err(|_| damaged_key())?;
        Ok(DataKey(Zeroizing::new(array)))
    }

    fn sealer(&self) -> LessSafeKey {
        LessSafeKey::new(UnboundKey::new(&AES_256_GCM, self.0.as_ref()).expect("a 32-byte key"))
    }
}

fn damaged_key() -> VaultError {
    VaultError::new(
        "vault_key_damaged",
        "the vault's key is not a 256-bit key: it was changed outside Devagotchi, and the values it sealed cannot be opened",
    )
}

/// What a sealed value is bound to: the vault, the folder and the name.
pub fn bound_to(vault: &str, folder: &str, name: &str) -> String {
    format!("devagotchi.vault/v1\n{vault}\n{folder}\n{name}")
}

/// `value` sealed under `key`, bound to `bound` ([`bound_to`]): the nonce, then the sealed bytes
/// and their tag, as base64.
pub fn seal(key: &DataKey, bound: &str, value: &str) -> Result<String, VaultError> {
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce).map_err(|error| {
        VaultError::new(
            "vault_unavailable",
            format!("this computer gave no randomness for a nonce: {error}"),
        )
    })?;
    let mut sealed = Zeroizing::new(value.as_bytes().to_vec());
    key.sealer()
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(bound.as_bytes()),
            &mut *sealed,
        )
        .map_err(|_| VaultError::new("vault_unavailable", "the value could not be sealed"))?;
    let mut out = nonce.to_vec();
    out.extend_from_slice(&sealed);
    Ok(STANDARD.encode(out))
}

/// The value `sealed` holds, opened under `key` and checked against `bound`; refused when either
/// differs from what sealed it, or a byte of it changed.
pub fn open(key: &DataKey, bound: &str, sealed: &str) -> Result<Zeroizing<String>, VaultError> {
    let refused = || {
        VaultError::new(
            "vault_sealed_refused",
            "the value does not open: it was sealed by another vault's key, moved from another name or folder, or changed",
        )
    };
    let bytes = STANDARD.decode(sealed.trim()).map_err(|_| refused())?;
    if bytes.len() < NONCE_LEN {
        return Err(refused());
    }
    let (nonce, rest) = bytes.split_at(NONCE_LEN);
    let nonce: [u8; NONCE_LEN] = nonce.try_into().map_err(|_| refused())?;
    let mut rest = Zeroizing::new(rest.to_vec());
    let opened = key
        .sealer()
        .open_in_place(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(bound.as_bytes()),
            &mut *rest,
        )
        .map_err(|_| refused())?;
    let text = std::str::from_utf8(opened).map_err(|_| refused())?;
    Ok(Zeroizing::new(text.to_string()))
}
