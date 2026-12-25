//! What a hub does with its claim code at start and for `claim-link`: the code it keeps beside its other private files (`<state>/claim.code`, owner-only),
//! so a restart or a redeploy prints the same link until it is used or expires (POA&M 86; the
//! operator, 2026-12-20: the owner clicks the link the installing AI handed them, and it has to
//! still work). The file holds the code and when it stops working; the store still keeps only
//! the code's hash and decides whether it is the live one. Reading the file takes the host, as
//! reading the log does: what owning the hub takes.
//!
//! - At start, the live kept code is printed again; a missing, expired or replaced one is
//!   replaced by a new code, which is kept.
//! - `devagotchi hub claim-link` prints the live link the same way; `--new` replaces it and every
//!   mailed one: the operator's way to revoke them all and start over.
//! - A claimed hub keeps no code: its file is removed.
//! - A code mailed from the claim page to the owner's address is added beside the live ones and
//!   kept the same way, so the server's `claim-link` and a restart print the newest link, the one
//!   the email carries; the older ones still work until their own hour is up.

use std::{net::IpAddr, path::Path};

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::Row;

use super::{CODE_BYTES, ClaimCode, encode, normalize};
use crate::{
    engine::store::{secs, transaction, unsecs},
    engine::system::now_secs,
    identity::accounts::{Accounts, email::normalize_email, hash, tenants},
};

/// The file, in the hub's state directory.
pub const KEPT_FILE: &str = "claim.code";

/// The most fresh claim links mailed in an hour on the asking of one client address.
pub const MAILS_PER_ADDRESS: i64 = 3;
/// The most mailed in an hour in all: what holds the owner's mailbox to a few, whoever asks.
pub const MAILS_PER_HUB: i64 = 6;
/// The most claim codes live at once, the server's own among them: past it the claim page is told a
/// link is already on its way, and the owner's mailbox holds at most this many working links.
pub const LIVE_MAX: i64 = 3;
/// The home tenant's chain event of a claim link mailed (its detail: a keyed tag of the address
/// that asked, never the address; its actor `claim_page`). The limits count these.
pub const MAILED: &str = "account.claim_mailed";

/// A claim code to mail, and the one address it goes to: the owner's, from the settings.
pub struct MailedClaim {
    pub claim: ClaimCode,
    pub to: String,
}

/// A claim code to print, and whether it was made now (a made one goes on the audit chain).
pub struct LiveClaim {
    pub claim: ClaimCode,
    pub new: bool,
}

impl Accounts {
    /// The claim code to print: the one kept at `kept` while it is still the live one, else a new
    /// one, kept there. `None` on a claimed hub, whose kept code is removed.
    pub async fn live_claim_code(&self, kept: &Path) -> BridgeResult<Option<LiveClaim>> {
        self.live_claim_code_at(
            kept,
            crate::engine::system::random::<CODE_BYTES>(),
            now_secs(),
        )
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
        self.new_claim_code_at(
            kept,
            crate::engine::system::random::<CODE_BYTES>(),
            now_secs(),
        )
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

    /// A fresh claim code to mail to the install's owner address (`identity.owner_email`, never an
    /// address the asker gives), asked for from the claim page by `address`: added beside the live
    /// codes, which keep working until their own hour is up (the link the installing AI pasted
    /// among them), kept as the newest, and on the home tenant's chain ([`MAILED`]), in one
    /// transaction. `no_owner_email` when the install named none; `claimed` once the hub is;
    /// `already_sent` with [`LIVE_MAX`] codes live; `rate_limited` past [`MAILS_PER_ADDRESS`] from
    /// `address` or [`MAILS_PER_HUB`] in all in the last hour.
    /// Whether the hub may be claimed at all (its config names no owner) is the caller's to check,
    /// as for [`Accounts::claim_builtin`].
    pub async fn mail_claim_code(&self, kept: &Path, address: IpAddr) -> BridgeResult<MailedClaim> {
        self.mail_claim_code_at(
            kept,
            address,
            crate::engine::system::random::<CODE_BYTES>(),
            now_secs(),
        )
        .await
    }

    pub(crate) async fn mail_claim_code_at(
        &self,
        kept: &Path,
        address: IpAddr,
        random: [u8; CODE_BYTES],
        now: u64,
    ) -> BridgeResult<MailedClaim> {
        let to = normalize_email(&self.live.get().owner_email).ok_or_else(|| {
            BridgeError::new(
                "no_owner_email",
                "this hub was installed without its owner's email address",
            )
        })?;
        let code = encode(random);
        let kept_hash = hash(&normalize(&code).unwrap_or_default());
        let expires_at = now + self.tokens.claim_secs;
        let source = self.asker(address);
        transaction!(&self.store, |connection| {
            if self.claimed_in(connection).await? {
                return Err(BridgeError::new("claimed", "this hub is claimed already").into());
            }
            // Spent hours first: only the codes still live count toward the cap.
            sqlx::query("DELETE FROM auth_claim_codes WHERE expires_at <= $1")
                .bind(secs(now))
                .execute(&mut *connection)
                .await?;
            let live: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM auth_claim_codes")
                .fetch_one(&mut *connection)
                .await?;
            if live >= LIVE_MAX {
                return Err(BridgeError::new(
                    "already_sent",
                    "a claim link is already on its way to the owner's address; each works for its own hour",
                )
                .into());
            }
            // The home tenant's chain holds the mailed links.
            let home = tenants::home_in(connection).await?;
            self.store.scope(connection, &home).await?;
            let since = secs(now.saturating_sub(3600));
            let from_here: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM tenancy_events
                 WHERE tenant_id = $1 AND event = $2 AND at > $3 AND detail = $4",
            )
            .bind(&home)
            .bind(MAILED)
            .bind(since)
            .bind(&source)
            .fetch_one(&mut *connection)
            .await?;
            let in_all: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM tenancy_events
                 WHERE tenant_id = $1 AND event = $2 AND at > $3",
            )
            .bind(&home)
            .bind(MAILED)
            .bind(since)
            .fetch_one(&mut *connection)
            .await?;
            if from_here >= MAILS_PER_ADDRESS || in_all >= MAILS_PER_HUB {
                return Err(BridgeError::new(
                    "rate_limited",
                    "a claim link was emailed too often in the last hour; each one sent works for its own hour",
                )
                .into());
            }
            sqlx::query("INSERT INTO auth_claim_codes (hash, expires_at) VALUES ($1, $2)")
                .bind(&kept_hash)
                .bind(secs(expires_at))
                .execute(&mut *connection)
                .await?;
            tenants::record_in(connection, &home, "claim_page", MAILED, &source, now).await?;
            Ok(())
        })?;
        let claim = ClaimCode { code, expires_at };
        keep(kept, &claim)?;
        Ok(MailedClaim { claim, to })
    }

    /// The tag the limits count an asking client address by: keyed by the store's key, so the
    /// chain never holds the address itself.
    fn asker(&self, address: IpAddr) -> String {
        let address = match address {
            IpAddr::V6(v6) => v6.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(address),
            v4 => v4,
        };
        hex::encode(&self.mac("claim mail", address.to_string().as_bytes())[..16])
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
    crate::engine::store::write_private(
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
