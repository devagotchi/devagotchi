//! Secrets by reference on the person's own computer: what their AI must use but never see before
//! they have Vaultix (the setup's SSH password, a key's passphrase). It is not a product vault:
//! Vaultix is that, for the person (`.ai/connections/plans/connections-gateway.md`, X5). A secret
//! is named as Vaultix names it, `vaultix://<project>/<environment>/<path>#<NAME>` ([`reference`]),
//! and every consumer reaches it through one seam, [`source::SecretSource`], whose one
//! implementation today is the local store; Vaultix's client plugs in there. The pattern is the
//! industry's secrets by reference (1Password's `op://` and `op run`, dotenvx, SOPS): the value
//! stays here, encrypted; the AI names it; a local process uses it.
//!
//! ```text
//! <state>/.userdata/secrets/                                 0700
//!   vault.json                                               where the key is (no secret in it)
//!   vault.key                                                only with no keychain here, 0600
//!   local/setup/servers/vm140/VM140_SSH_PASSWORD.sealed      0600: AES-256-GCM, bound to its reference
//! ```
//!
//! Owns: that folder and the one keychain entry its key is in (`devagotchi-vault/<id>`).
//! Serves: [`source`] (the seam: [`source::SecretSource`], [`source::this_computer`],
//! [`source::resolve`]), [`reference`] and [`name`] (what a reference, a name and a folder are),
//! [`key`] (the OS keychain, or the key file where there is none), [`seal`] (AES-256-GCM bound to
//! a reference), and [`askpass`] (a value handed to OpenSSH's own `SSH_ASKPASS`, once, over a
//! one-time channel, and taken out of everything ssh prints). The commands are `devagotchi secret`
//! (runtime), the tools `devagotchi mcp --deploy`'s (`services/clients/mcp`): none answers a value.
//! Settings: none; the state directory is the binary's.
//! Depends on: `aws-lc-rs` (AES-256-GCM), `keyring-core` and the store of the OS it runs on.
//! Makes no request: the askpass channel listens on 127.0.0.1 for the one helper it started.

pub mod askpass;
pub mod key;
pub mod name;
pub mod reference;
pub mod refusal;
pub mod seal;
pub mod source;
mod store;
