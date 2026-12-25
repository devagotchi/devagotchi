//! The connected apps' persistence (connect-scopes rule 7): each live token family of an
//! account's in `oauth_tokens` (the OAuth server's, `identity::accounts::oauth`), its switches
//! set again, or its session ended. A family is one connection: what one Connect (or one
//! `devagotchi login`) started, and every token its refreshes made since. Only the account's
//! own families are ever read or changed.

use devagotchi_contracts::BridgeResult;
use sqlx::Row;

use crate::engine::store::{Failed, Lookup, secs, transaction, unsecs};
use crate::engine::system::now_secs;
use crate::identity::accounts::Accounts;

/// One live connection of an account's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// The token family: what the person's changes name it by.
    pub family: String,
    /// The name its client registered with; its id when it registered none we know.
    pub name: String,
    /// Its stored claim (`Scopes::claim`).
    pub scope: String,
    /// When its latest token was issued.
    pub active_at: u64,
    /// When the session its person chose ends; `None` for one with no end but disuse.
    pub ends_at: Option<u64>,
}

impl Accounts {
    /// The live connections of `account`, the latest used first: one per family with an
    /// unspent, unexpired refresh token.
    pub async fn app_connections(&self, account: &str) -> BridgeResult<Vec<Connection>> {
        let now = now_secs();
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let rows = sqlx::query(
                "SELECT t.family, coalesce(c.name, t.client), t.scope, t.created_at, t.family_ends_at
                 FROM oauth_tokens t LEFT JOIN oauth_clients c ON c.id = t.client
                 WHERE t.account = $1 AND t.kind = 'refresh' AND t.used_at IS NULL
                   AND t.expires_at > $2
                 ORDER BY t.created_at DESC, t.family",
            )
            .bind(account)
            .bind(secs(now))
            .fetch_all(&mut *connection)
            .await?;
            rows.into_iter()
                .map(|row| -> Result<Connection, Failed> {
                    Ok(Connection {
                        family: row.try_get(0)?,
                        name: row.try_get(1)?,
                        scope: row.try_get(2)?,
                        active_at: unsecs(row.try_get(3)?),
                        ends_at: row.try_get::<Option<i64>, _>(4)?.map(unsecs),
                    })
                })
                .collect()
        })
    }

    /// Set the claim of `account`'s connection `family` with `change` (its claim now in, the
    /// new one out), on every token of the family at once: the next call with its access
    /// token is held to it. `None` when the account has no such connection.
    pub async fn switch_app_connection(
        &self,
        account: &str,
        family: &str,
        change: impl Fn(&str) -> String,
    ) -> BridgeResult<Option<(String, String)>> {
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let held: Option<String> = sqlx::query_scalar(
                "SELECT scope FROM oauth_tokens WHERE family = $1 AND account = $2 LIMIT 1",
            )
            .bind(family)
            .bind(account)
            .fetch_optional(&mut *connection)
            .await?;
            let Some(held) = held else {
                return Ok(None);
            };
            let claim = change(&held);
            sqlx::query("UPDATE oauth_tokens SET scope = $1 WHERE family = $2 AND account = $3")
                .bind(&claim)
                .bind(family)
                .bind(account)
                .execute(&mut *connection)
                .await?;
            Ok(Some((held, claim)))
        })
    }

    /// End `account`'s connection `family` now: every token of it goes, so its app must be
    /// connected again. Whether there was one to end.
    pub async fn end_app_connection(&self, account: &str, family: &str) -> BridgeResult<bool> {
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let ended = sqlx::query("DELETE FROM oauth_tokens WHERE family = $1 AND account = $2")
                .bind(family)
                .bind(account)
                .execute(&mut *connection)
                .await?
                .rows_affected();
            Ok(ended > 0)
        })
    }
}
