//! Claiming a new hub from a browser (ADR 0020; POA&M 86, 87): a hub in `auth.mode hub` whose
//! config names no owner prints a claim link when it starts, and whoever opens it sets the hub's
//! built-in account's password on the claim page, then makes their own master account. No
//! terminal on the host. A config that names its owner has decided who that is: no code is
//! printed, and `devagotchi hub owner` gives the owner their sign-in.
//!
//! Why a code, and not "the first visitor owns it": a new hub is usually on the internet before
//! anyone has claimed it, so an open first-run page is a race anyone can win (Portainer stops its
//! setup after five minutes for this reason). The code goes to whoever installed the hub: the
//! installer and `devagotchi hub claim-link` print it, and the installing AI pastes the link to
//! the person (the operator, 2026-12-22: an accepted risk, it is theirs, it lives one hour and
//! works once).
//!
//! - The code is 120 random bits in Crockford base32 (`XXXX-XXXX-XXXX-XXXX-XXXX-XXXX`),
//!   read leniently: any case, dashes and spaces optional, `O` as `0`, `I` and `L` as `1`.
//! - Only its SHA-256 is stored, with when it stops working (`auth.tokens.claim_secs`, one hour
//!   by default). The hub keeps the code itself beside its private files (`service.rs`), so each
//!   start of an unclaimed hub prints the same link again until it is used or expires; a new one
//!   (`claim-link --new`, or one past its hour) replaces it and every other, and then only the
//!   newest works.
//! - Claiming spends the code at once: it makes the built-in account with the password chosen on
//!   the page ([`Accounts::claim_builtin`]), and a claimed hub refuses every claim. The person's
//!   own account follows on the same page, signed in as the built-in account
//!   (`signup::Accounts::make_master`).
//! - A link that expired needs no shell (ADR 0020, amended 2026-12-23): the claim page asks for a
//!   fresh one by email ([`Accounts::mail_claim_code`]), and it goes only to the address the install
//!   named as its owner's (`identity.owner_email`), never to one typed on the page. It is added
//!   beside the live codes, never in place of them, so a stranger asking cannot end the link the
//!   installing AI pasted: each code keeps its own hour, at most three are live at once, and
//!   claiming with any one spends them all. A few an hour from one client address and from
//!   everyone, each on the home tenant's chain (`account.claim_mailed`); none once the hub is
//!   claimed. As Discourse sends its first admin's activation mail only to the install's
//!   `DISCOURSE_DEVELOPER_EMAILS`.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::{AnyConnection, Row};

use super::{Account, Accounts, account_in, hash};
use crate::{
    engine::store::{Failed, secs, transaction, unsecs},
    engine::system::now_secs,
};

/// Crockford's base32: no I, L, O or U, so a code read off a screen is typed back right.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// The name of an owner made by a claim that gave none.
pub const DEFAULT_NAME: &str = "Owner";
/// 120 bits, 24 characters.
const CODE_BYTES: usize = 15;
const CODE_CHARS: usize = CODE_BYTES * 8 / 5;

/// A claim code as printed, and when it stops working (Unix seconds).
pub struct ClaimCode {
    pub code: String,
    pub expires_at: u64,
}

impl std::fmt::Debug for ClaimCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ClaimCode(<redacted>, expires {})", self.expires_at)
    }
}

/// `random` as a code, in groups of four.
fn encode(random: [u8; CODE_BYTES]) -> String {
    crockford(&random)
}

/// `random` in Crockford's base32, in groups of four: how every code a person reads back is
/// written (claim codes).
pub(crate) fn crockford(random: &[u8]) -> String {
    let mut plain = String::with_capacity(random.len() * 8 / 5 + 1);
    let (mut buffer, mut bits) = (0u32, 0u32);
    for byte in random {
        buffer = (buffer << 8) | u32::from(*byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            plain.push(ALPHABET[((buffer >> bits) & 31) as usize] as char);
        }
    }
    plain
        .as_bytes()
        .chunks(4)
        .map(|group| std::str::from_utf8(group).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("-")
}

/// A code as someone typed or pasted it, in the one form its hash is kept under; `None`
/// when it cannot be a code.
pub fn normalize(input: &str) -> Option<String> {
    crockford_normalized(input, CODE_CHARS)
}

/// A Crockford code of `chars` characters as typed: any case, dashes and spaces optional, `O`
/// read as `0`, `I` and `L` as `1`.
pub(crate) fn crockford_normalized(input: &str, chars: usize) -> Option<String> {
    let mut out = String::with_capacity(chars);
    for c in input.chars() {
        let c = match c.to_ascii_uppercase() {
            '-' | ' ' | '\t' => continue,
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        };
        if !c.is_ascii() || !ALPHABET.contains(&(c as u8)) || out.len() == chars {
            return None;
        }
        out.push(c);
    }
    (out.len() == chars).then_some(out)
}

/// `kept` (a code's hash) as the one live code until `expires_at`, in place of every other: what
/// the server's `claim-link --new` and a start with no live code do.
async fn replace_code_in(
    connection: &mut AnyConnection,
    kept: &str,
    expires_at: u64,
) -> Result<(), Failed> {
    sqlx::query("DELETE FROM auth_claim_codes")
        .execute(&mut *connection)
        .await?;
    sqlx::query("INSERT INTO auth_claim_codes (hash, expires_at) VALUES ($1, $2)")
        .bind(kept)
        .bind(secs(expires_at))
        .execute(&mut *connection)
        .await?;
    Ok(())
}

fn wrong_code() -> BridgeError {
    BridgeError::new(
        "wrong_code",
        "that claim code is wrong, expired or replaced from the server",
    )
}

impl Accounts {
    /// Whether the hub is claimed, inside the caller's transaction: its built-in account exists,
    /// or its owner has a durable sign-in (a hub claimed before the built-in account returned, or
    /// one whose owner the server set up).
    async fn claimed_in(&self, connection: &mut AnyConnection) -> Result<bool, Failed> {
        let home = super::tenants::home_in(connection).await?;
        self.store.scope(connection, &home).await?;
        if sqlx::query("SELECT 1 FROM auth_accounts WHERE builtin")
            .fetch_optional(&mut *connection)
            .await?
            .is_some()
        {
            return Ok(true);
        }
        if self
            .enter(connection, crate::engine::store::Lookup::Owner)
            .await?
            .is_none()
        {
            return Ok(false);
        }
        Ok(sqlx::query(
            "SELECT 1 FROM auth_accounts a
             WHERE a.owner = 1 AND (
               EXISTS (SELECT 1 FROM auth_passkeys p WHERE p.account = a.id)
               OR EXISTS (SELECT 1 FROM auth_identities i WHERE i.account = a.id)
             ) LIMIT 1",
        )
        .fetch_optional(&mut *connection)
        .await?
        .is_some())
    }

    /// Whether this hub is claimed: it has its built-in account, or its owner a durable sign-in.
    pub async fn claimed(&self) -> BridgeResult<bool> {
        transaction!(&self.store, |connection| {
            Ok(self.claimed_in(connection).await?)
        })
    }

    /// A new claim code when the hub is unclaimed, replacing any earlier one; `None` when
    /// it is claimed. The caller prints it; the store keeps only its hash.
    #[cfg(test)]
    pub async fn issue_claim_code(&self) -> BridgeResult<Option<ClaimCode>> {
        self.issue_claim_code_at(crate::engine::system::random::<CODE_BYTES>(), now_secs())
            .await
    }

    pub(crate) async fn issue_claim_code_at(
        &self,
        random: [u8; CODE_BYTES],
        now: u64,
    ) -> BridgeResult<Option<ClaimCode>> {
        let code = encode(random);
        let kept = hash(&normalize(&code).unwrap_or_default());
        let expires_at = now + self.tokens.claim_secs;
        let issued = transaction!(&self.store, |connection| {
            if self.claimed_in(connection).await? {
                return Ok(false);
            }
            replace_code_in(connection, &kept, expires_at).await?;
            Ok(true)
        })?;
        Ok(issued.then_some(ClaimCode { code, expires_at }))
    }

    /// How long a claim code lives, in minutes (`auth.tokens.claim_secs`).
    pub fn claim_minutes(&self) -> u32 {
        u32::try_from(self.tokens.claim_secs / 60).unwrap_or(u32::MAX)
    }

    /// Claim the hub with the code it printed, choosing the built-in account's `password`: the
    /// built-in account made ([`super::builtin`]) and the code spent, in one transaction. `claimed`
    /// once the hub is; `wrong_code` for any code that is not the live one; `password_short` or
    /// `password_weak` for a password the claim page would not take, before anything is written.
    /// Whether the hub may be claimed at all (its config names no owner) is the caller's to check.
    pub async fn claim_builtin(&self, code: &str, password: &str) -> BridgeResult<Account> {
        self.claim_builtin_at(code, password, now_secs()).await
    }

    pub(crate) async fn claim_builtin_at(
        &self,
        code: &str,
        password: &str,
        now: u64,
    ) -> BridgeResult<Account> {
        // Nothing that cannot be a code opens a write, nor a password the page would refuse.
        let kept = normalize(code)
            .map(|code| hash(&code))
            .ok_or_else(wrong_code)?;
        self.strong(password, &[super::builtin::USERNAME])?;
        let password = super::passwords::hash_of(password).await?;
        let made = transaction!(&self.store, |connection| {
            if self.claimed_in(connection).await? {
                return Err(BridgeError::new("claimed", "this hub is claimed already").into());
            }
            let live = sqlx::query("SELECT expires_at FROM auth_claim_codes WHERE hash = $1")
                .bind(&kept)
                .fetch_optional(&mut *connection)
                .await?;
            let live = match live {
                Some(row) => unsecs(row.try_get::<i64, _>(0)?) > now,
                None => false,
            };
            if !live {
                return Err(wrong_code().into());
            }
            sqlx::query("DELETE FROM auth_claim_codes")
                .execute(&mut *connection)
                .await?;
            let id = self
                .make_builtin_in(connection, &password, now)
                .await?
                .ok_or_else(|| BridgeError::new("claimed", "this hub is claimed already"))?;
            let home = super::tenants::home_in(connection).await?;
            super::tenants::record_in(connection, &home, &id, "account.claimed", "", now).await?;
            Ok(account_in(connection, &id).await?.ok_or_else(|| {
                BridgeError::new("account_store", "the built-in account vanished")
            })?)
        })?;
        self.authz.reload().await?;
        Ok(made)
    }
}

pub(crate) mod service;
pub use service::{KEPT_FILE, LiveClaim};

#[cfg(test)]
mod tests;
