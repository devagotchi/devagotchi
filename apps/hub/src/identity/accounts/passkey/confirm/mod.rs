//! Confirming one thing with a passkey (root steps, C6; decision 2's default: a passkey for root
//! steps): a fresh assertion whose challenge the hub made for this account and this one thing,
//! spent once. A signed-in session alone confirms nothing, and an assertion made to confirm one
//! thing confirms no other, nor signs anyone in.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::Row;

use super::{Asserted, Assertion, Refusal, Relying, Stored, check_assertion};
use crate::{
    engine::store::{Lookup, secs, transaction},
    engine::system::now_secs,
    identity::accounts::{
        Accounts, Ceremony, Passkey, account_disabled, account_in, challenges::spend_challenge,
        invalid_ceremony,
    },
};

/// What a confirmation's challenge is bound to besides itself: the account and the thing.
fn bound(account: &str, what: &str) -> String {
    format!("{account}\n{what}")
}

/// Check a confirmation: the assertion made for `challenge` with `passkey`, the account's own
/// passkey the browser was offered. The account is known, so no user handle is asked for.
pub fn check_confirm(
    relying: Relying<'_>,
    challenge: &[u8],
    passkey: &Passkey,
    assertion: Assertion<'_>,
) -> Result<Asserted, Refusal> {
    let sign_count = check_assertion(
        relying,
        challenge,
        Stored {
            id: &passkey.id,
            public_key: &passkey.public_key,
            alg: passkey.alg,
            backup_eligible: passkey.backup_eligible,
        },
        assertion,
    )?;
    Ok(Asserted {
        id: passkey.id.clone(),
        public_key: passkey.public_key.clone(),
        alg: passkey.alg,
        backup_eligible: passkey.backup_eligible,
        sign_count,
        user_handle: passkey.account.as_bytes().to_vec(),
        challenge: challenge.to_vec(),
    })
}

impl Accounts {
    /// A challenge for `account` to confirm `what` (a root step: its id and digest).
    pub fn confirm_challenge(&self, account: &str, what: &str) -> Vec<u8> {
        self.challenge(Ceremony::Confirm, Some(&bound(account, what)))
    }

    /// Record a confirmation, as `check_confirm` returned it. In one transaction: the challenge
    /// is a live one this hub made for `account` and `what`, and is spent; the passkey is
    /// `account`'s, with the key that verified the signature; the account is not disabled; and
    /// the counter moves forward, as at sign-in. Returns the passkey's id.
    pub async fn confirm(
        &self,
        asserted: &Asserted,
        account: &str,
        what: &str,
    ) -> BridgeResult<Vec<u8>> {
        self.confirm_at(asserted, account, what, now_secs()).await
    }

    pub(crate) async fn confirm_at(
        &self,
        asserted: &Asserted,
        account: &str,
        what: &str,
        now: u64,
    ) -> BridgeResult<Vec<u8>> {
        if self.clock_set_back(now).await? {
            return Err(invalid_ceremony());
        }
        let bound = bound(account, what);
        transaction!(&self.store, |connection| {
            let (mac, issued) = self
                .check_challenge(
                    connection,
                    Ceremony::Confirm,
                    Some(&bound),
                    &asserted.challenge,
                    now,
                )
                .await?;
            spend_challenge(connection, &mac, issued, now).await?;
            self.enter(connection, Lookup::Passkey(&asserted.id))
                .await?;
            let not_theirs =
                || BridgeError::new("invalid_passkey", "this passkey is not this account's");
            let row = sqlx::query(
                "SELECT account, public_key, alg, sign_count, backup_eligible \
                 FROM auth_passkeys WHERE id = $1",
            )
            .bind(&asserted.id)
            .fetch_optional(&mut *connection)
            .await?
            .ok_or_else(not_theirs)?;
            let owner: String = row.try_get(0)?;
            let public_key: Vec<u8> = row.try_get(1)?;
            let alg: i64 = row.try_get(2)?;
            let stored_count: i64 = row.try_get(3)?;
            let backup_eligible = row.try_get::<i64, _>(4)? == 1;
            if owner != account
                || public_key != asserted.public_key
                || alg != asserted.alg.cose()
                || backup_eligible != asserted.backup_eligible
            {
                return Err(not_theirs().into());
            }
            let found = account_in(connection, account)
                .await?
                .ok_or_else(not_theirs)?;
            if found.disabled_at.is_some() {
                return Err(account_disabled(account).into());
            }
            let count = asserted.sign_count;
            let stored = u32::try_from(stored_count).unwrap_or(u32::MAX);
            if (count != 0 || stored != 0) && count <= stored {
                // A copy of the key is about: as at sign-in, the sessions it opened end, the
                // challenge stays spent, and this is committed before the refusal is returned.
                sqlx::query("DELETE FROM auth_sessions WHERE passkey = $1")
                    .bind(&asserted.id)
                    .execute(&mut *connection)
                    .await?;
                return Ok(Err(BridgeError::new(
                    "signature_counter",
                    "this passkey's counter went backwards: it may have been copied",
                )));
            }
            sqlx::query(
                "UPDATE auth_passkeys SET sign_count = $1, last_used_at = $2 WHERE id = $3",
            )
            .bind(i64::from(count))
            .bind(secs(now))
            .bind(&asserted.id)
            .execute(&mut *connection)
            .await?;
            Ok(Ok(asserted.id.clone()))
        })?
    }
}
