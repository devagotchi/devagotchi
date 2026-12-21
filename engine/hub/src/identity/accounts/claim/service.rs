//! What a hub does with its claim code at start and for `claim-link`: the code it keeps beside its other private files (`<state>/claim.code`, owner-only),
//! so a restart or a redeploy prints the same link until it is used or expires (POA&M 86; the
//! operator, 2026-12-20: the owner clicks the link the installing AI handed them, and it has to
//! still work). The file holds the code and when it stops working; the store still keeps only
//! the code's hash and decides whether it is the live one. Reading the file takes the host, as
//! reading the log does: what owning the hub takes.
//!
//! - At start, the live kept code is printed again; a missing, expired or replaced one is
//!   replaced by a new code, which is kept.
//! - `devagotchi hub claim-link` prints the live link the same way; `--new` replaces it.
//! - A claimed hub keeps no code: its file is removed.

use std::path::Path;

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::Row;

use super::{CODE_BYTES, ClaimCode, normalize};
use crate::{
    identity::accounts::{Accounts, hash},
    machines::now_secs,
    store::{transaction, unsecs},
};

/// The file, in the hub's state directory.
pub const KEPT_FILE: &str = "claim.code";

/// A claim code to print, and whether it was made now (a made one goes on the audit chain).
pub struct LiveClaim {
    pub claim: ClaimCode,
    pub new: bool,
}

impl Accounts {
    /// The claim code to print: the one kept at `kept` while it is still the live one, else a new
    /// one, kept there. `None` on a claimed hub, whose kept code is removed.
    pub async fn live_claim_code(&self, kept: &Path) -> BridgeResult<Option<LiveClaim>> {
        self.live_claim_code_at(kept, crate::machines::random::<CODE_BYTES>(), now_secs())
            .await
    }

    pub(crate) async fn live_claim_code_at(
        &self,
        kept: &Path,
        random: [u8; CODE_BYTES],
        now: u64,
    ) -> BridgeResult<Option<LiveClaim>> {
        if self.claimed().await? {
            forget(kept)?;
            return Ok(None);
        }
        if let Some(claim) = read(kept)
            && self.is_live(&claim, now).await?
        {
            return Ok(Some(LiveClaim { claim, new: false }));
        }
        self.new_claim_code_at(kept, random, now).await
    }

    /// A new claim code, replacing the live one and the kept one: `claim-link --new`.
    pub async fn new_claim_code(&self, kept: &Path) -> BridgeResult<Option<LiveClaim>> {
        self.new_claim_code_at(kept, crate::machines::random::<CODE_BYTES>(), now_secs())
            .await
    }

    pub(crate) async fn new_claim_code_at(
        &self,
        kept: &Path,
        random: [u8; CODE_BYTES],
        now: u64,
    ) -> BridgeResult<Option<LiveClaim>> {
        match self.issue_claim_code_at(random, now).await? {
            Some(claim) => {
                keep(kept, &claim)?;
                Ok(Some(LiveClaim { claim, new: true }))
            }
            None => {
                forget(kept)?;
                Ok(None)
            }
        }
    }

    /// Whether `claim` is the code the store holds, before it stops working.
    async fn is_live(&self, claim: &ClaimCode, now: u64) -> BridgeResult<bool> {
        if claim.expires_at <= now {
            return Ok(false);
        }
        let Some(code) = normalize(&claim.code) else {
            return Ok(false);
        };
        let kept = hash(&code);
        transaction!(&self.store, |connection| {
            let row = sqlx::query("SELECT expires_at FROM auth_claim_codes WHERE hash = $1")
                .bind(&kept)
                .fetch_optional(&mut *connection)
                .await?;
            Ok(match row {
                Some(row) => unsecs(row.try_get::<i64, _>(0)?) > now,
                None => false,
            })
        })
    }
}

/// The kept code, when the file is there and reads as one: its code, then when it stops working.
fn read(kept: &Path) -> Option<ClaimCode> {
    let text = std::fs::read_to_string(kept).ok()?;
    let mut lines = text.lines();
    let code = lines.next()?.trim().to_string();
    let expires_at = lines.next()?.trim().parse().ok()?;
    normalize(&code)?;
    Some(ClaimCode { code, expires_at })
}

/// Keep `claim` at `kept`, owner-only, in place of any earlier one.
fn keep(kept: &Path, claim: &ClaimCode) -> BridgeResult<()> {
    forget(kept)?;
    crate::store::write_private(
        kept,
        format!("{}\n{}\n", claim.code, claim.expires_at).as_bytes(),
    )
}

/// Remove the kept code, if there is one.
fn forget(kept: &Path) -> BridgeResult<()> {
    match std::fs::remove_file(kept) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(BridgeError::new(
            "state_file",
            format!("{}: {error}", kept.display()),
        )),
    }
}
