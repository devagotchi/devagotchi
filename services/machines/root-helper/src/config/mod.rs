//! `/etc/devagotchi/root-helper.json`: what the installer pinned. The hub (its public URL and
//! its step key), the machine name this helper runs steps for, and the one account that may
//! ask (the broker's). Root's file: the helper refuses one another account could have written.

use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use devagotchi_contracts::{BridgeError, BridgeResult, RootHelperFacts};
use ed25519_dalek::VerifyingKey;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Where the installer writes it.
pub const CONFIG_PATH: &str = "/etc/devagotchi/root-helper.json";

fn default_socket() -> String {
    "/run/devagotchi-root-helper/helper.sock".into()
}

fn default_state() -> String {
    "/var/lib/devagotchi-root-helper".into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelperConfig {
    /// The hub's public URL, exactly as the hub states it.
    pub hub_url: String,
    /// The hub's root-step key: an Ed25519 public key, base64.
    pub hub_key: String,
    /// This machine's name on that hub.
    pub machine: String,
    /// The broker's account: the one uid that may ask, and its group, which the socket gets.
    pub peer_uid: u32,
    pub peer_gid: u32,
    /// The helper's socket.
    #[serde(default = "default_socket")]
    pub socket: String,
    /// Where the helper keeps the steps it has run (root's, 0700).
    #[serde(default = "default_state")]
    pub state: String,
}

fn invalid(why: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_config", why)
}

impl HelperConfig {
    /// Read and check the file at `path`, which `owner` (root, outside tests) must own and no
    /// one else may write.
    pub fn load(path: &Path, owner: u32) -> BridgeResult<Self> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let found = std::fs::symlink_metadata(path)
                .map_err(|e| invalid(format!("{}: {e}", path.display())))?;
            if !found.is_file() || found.uid() != owner || found.mode() & 0o022 != 0 {
                return Err(invalid(format!(
                    "{} must be a regular file of uid {owner}'s that no one else may write",
                    path.display()
                )));
            }
        }
        #[cfg(not(unix))]
        let _ = owner;
        let text = std::fs::read_to_string(path)
            .map_err(|e| invalid(format!("{}: {e}", path.display())))?;
        let config: Self =
            serde_json::from_str(&text).map_err(|e| invalid(format!("{}: {e}", path.display())))?;
        config.key()?;
        let web = config.hub_url.starts_with("https://") || config.hub_url.starts_with("http://");
        if config.machine.is_empty() || !web {
            return Err(invalid("the machine and the hub's URL are named"));
        }
        if !config.socket.starts_with('/') || !config.state.starts_with('/') {
            return Err(invalid("the socket and the state are absolute paths"));
        }
        Ok(config)
    }

    /// The hub's step key.
    pub fn key(&self) -> BridgeResult<VerifyingKey> {
        let bytes: [u8; 32] = BASE64
            .decode(&self.hub_key)
            .ok()
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or_else(|| invalid("hub_key is not a 32-byte Ed25519 key in base64"))?;
        VerifyingKey::from_bytes(&bytes).map_err(|_| invalid("hub_key is not an Ed25519 key"))
    }

    /// The hub as a step names it: the SHA-256 of its public URL.
    pub fn hub(&self) -> String {
        hex::encode(Sha256::digest(self.hub_url.as_bytes()))
    }

    /// The config for the hub whose root-step key page answered `key_page` (its JSON, as the
    /// installer fetched it from `hub_url`): the page must name the same URL, and its key and
    /// fingerprint must agree.
    pub fn from_key_page(
        hub_url: &str,
        machine: &str,
        key_page: &str,
        peer_uid: u32,
        peer_gid: u32,
    ) -> BridgeResult<Self> {
        let page: serde_json::Value = serde_json::from_str(key_page)
            .map_err(|e| invalid(format!("the hub's key page is not JSON: {e}")))?;
        let field = |name: &str| {
            page[name]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| invalid(format!("the hub's key page has no {name}")))
        };
        let url = field("url")?;
        if url != hub_url {
            return Err(invalid(format!(
                "the hub at {hub_url} says its URL is {url}: join it by that URL"
            )));
        }
        let config = Self {
            hub_url: url,
            hub_key: field("key")?,
            machine: machine.to_string(),
            peer_uid,
            peer_gid,
            socket: default_socket(),
            state: default_state(),
        };
        if config.facts()?.key_sha256 != field("key_sha256")? || config.hub() != field("hub")? {
            return Err(invalid("the hub's key page does not agree with itself"));
        }
        Ok(config)
    }

    /// Write it to `path`, readable by its owner only, replacing what was there.
    pub fn write(&self, path: &Path) -> BridgeResult<()> {
        use std::io::Write as _;
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| invalid(format!("writing the config: {e}")))?;
        let failed = |e: std::io::Error| invalid(format!("{}: {e}", path.display()));
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(failed)?;
        }
        let part = path.with_extension("json.part");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut out = options.open(&part).map_err(failed)?;
        out.write_all(text.as_bytes())
            .and_then(|()| out.write_all(b"\n"))
            .and_then(|()| out.sync_all())
            .and_then(|()| std::fs::rename(&part, path))
            .map_err(failed)
    }

    /// What this helper pinned, as the hub reads it before it asks a person.
    pub fn facts(&self) -> BridgeResult<RootHelperFacts> {
        Ok(RootHelperFacts {
            hub: self.hub(),
            machine: self.machine.clone(),
            key_sha256: hex::encode(Sha256::digest(self.key()?.as_bytes())),
        })
    }
}

#[cfg(test)]
mod tests;
