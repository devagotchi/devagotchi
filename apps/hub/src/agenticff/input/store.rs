//! Requests for input in the store (migration 0050, `input_requests`), under the tenant's
//! row-level security: one row per time an AI called an action without what only its person
//! can give. Asking and answering are on the tenant's chain, in the transaction that does
//! them, naming the request and its action, never an answer. A tenant's expired requests are
//! deleted when its next one is made, as the hub's other short-lived rows are.

use std::collections::BTreeMap;

use devagotchi_contracts::{BridgeError, BridgeResult, NeedClass, SecretSet};
use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::engine::store::{secs, transaction, unsecs};
use crate::identity::accounts::{Accounts, tenants};

/// One question as it is kept: the contract's need, with what helps the person answer it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredNeed {
    pub field: String,
    pub class: NeedClass,
    pub question: String,
    #[serde(default)]
    pub choices: Vec<String>,
    /// What an answer looks like; empty when the hub cannot say.
    #[serde(default)]
    pub hint: String,
    /// Where the person makes or finds the answer.
    #[serde(default)]
    pub link: Option<String>,
}

/// What answering did, as it is kept: what it recorded and each secret as an AI may see it.
/// Never a secret's value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub recorded: String,
    pub secrets: Vec<SecretSet>,
}

/// A request as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRequest {
    pub id: String,
    /// The account whose token or session started the action: the only one that may read or
    /// answer it.
    pub account: String,
    /// The action it finishes, by its tool's name.
    pub action: String,
    pub summary: String,
    /// What the AI gave so far, by field. Never a secret.
    pub given: BTreeMap<String, String>,
    pub needs: Vec<StoredNeed>,
    pub asked_by: Option<String>,
    /// `Some` once answered.
    pub answer: Option<Answer>,
    pub created_at: u64,
    pub expires_at: u64,
}

/// A request to keep: everything but the times and its state.
#[derive(Debug, Clone)]
pub struct NewRequest<'a> {
    pub id: &'a str,
    pub account: &'a str,
    pub action: &'a str,
    pub summary: &'a str,
    pub given: &'a BTreeMap<String, String>,
    pub needs: &'a [StoredNeed],
    pub asked_by: Option<&'a str>,
}

/// The columns [`stored`] reads, as a literal so each query is one (no `AssertSqlSafe`).
macro_rules! columns {
    () => {
        "id, account, action, summary, given, needs, asked_by, state, answer, created_at, expires_at"
    };
}

fn damaged(what: &str) -> sqlx::Error {
    sqlx::Error::Decode(format!("input request {what} unreadable").into())
}

fn stored(row: &sqlx::any::AnyRow) -> Result<StoredRequest, sqlx::Error> {
    let given: String = row.try_get("given")?;
    let needs: String = row.try_get("needs")?;
    let state: String = row.try_get("state")?;
    let answer: Option<String> = row.try_get("answer")?;
    let answer = match (state.as_str(), answer) {
        ("answered", Some(text)) => {
            Some(serde_json::from_str(&text).map_err(|_| damaged("answer"))?)
        }
        ("open", None) => None,
        _ => return Err(damaged("state")),
    };
    Ok(StoredRequest {
        id: row.try_get("id")?,
        account: row.try_get("account")?,
        action: row.try_get("action")?,
        summary: row.try_get("summary")?,
        given: serde_json::from_str(&given).map_err(|_| damaged("given"))?,
        needs: serde_json::from_str(&needs).map_err(|_| damaged("needs"))?,
        asked_by: row.try_get("asked_by")?,
        answer,
        created_at: unsecs(row.try_get("created_at")?),
        expires_at: unsecs(row.try_get("expires_at")?),
    })
}

fn json(value: &impl Serialize) -> BridgeResult<String> {
    serde_json::to_string(value)
        .map_err(|error| BridgeError::new("account_store", error.to_string()))
}

impl Accounts {
    /// Keep a new request, open until `expires_at`, and delete the tenant's requests that
    /// expired by `now`. On the tenant's chain as `input.asked`.
    pub async fn ask_input(
        &self,
        tenant: &str,
        request: &NewRequest<'_>,
        now: u64,
        expires_at: u64,
    ) -> BridgeResult<()> {
        let (given, needs) = (json(request.given)?, json(&request.needs)?);
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            sqlx::query("DELETE FROM input_requests WHERE tenant_id = $1 AND expires_at <= $2")
                .bind(tenant)
                .bind(secs(now))
                .execute(&mut *connection)
                .await?;
            sqlx::query(
                "INSERT INTO input_requests
                   (tenant_id, id, account, action, summary, given, needs, asked_by, state,
                    created_at, expires_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'open', $9, $10)",
            )
            .bind(tenant)
            .bind(request.id)
            .bind(request.account)
            .bind(request.action)
            .bind(request.summary)
            .bind(&given)
            .bind(&needs)
            .bind(request.asked_by)
            .bind(secs(now))
            .bind(secs(expires_at))
            .execute(&mut *connection)
            .await?;
            tenants::record_in(
                connection,
                tenant,
                request.account,
                "input.asked",
                &format!("{}: {}", request.id, request.action),
                now,
            )
            .await?;
            Ok(())
        })
    }

    /// The tenant's request `id`, whatever its state; `None` when it has none.
    pub async fn input_request(
        &self,
        tenant: &str,
        id: &str,
    ) -> BridgeResult<Option<StoredRequest>> {
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            let row = sqlx::query(concat!(
                "SELECT ",
                columns!(),
                " FROM input_requests WHERE tenant_id = $1 AND id = $2"
            ))
            .bind(tenant)
            .bind(id)
            .fetch_optional(&mut *connection)
            .await?;
            Ok(row.as_ref().map(stored).transpose()?)
        })
    }

    /// `account`'s requests of `tenant` still open at `now`, newest first, at most 50: what the
    /// person is asked (`input::asks`).
    pub async fn open_inputs(
        &self,
        tenant: &str,
        account: &str,
        now: u64,
    ) -> BridgeResult<Vec<StoredRequest>> {
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            let rows = sqlx::query(concat!(
                "SELECT ",
                columns!(),
                " FROM input_requests WHERE tenant_id = $1 AND account = $2 AND state = 'open'
                  AND expires_at > $3 ORDER BY created_at DESC LIMIT 50"
            ))
            .bind(tenant)
            .bind(account)
            .bind(secs(now))
            .fetch_all(&mut *connection)
            .await?;
            Ok(rows.iter().map(stored).collect::<Result<Vec<_>, _>>()?)
        })
    }

    /// Mark the open request `id` answered by `by` at `now`, if it still is open (its time
    /// was checked when the answer arrived); it stays readable until `keep_until`. Whether it
    /// was. On the tenant's chain as `input.answered`.
    pub async fn answer_input(
        &self,
        tenant: &str,
        id: &str,
        by: &str,
        answer: &Answer,
        now: u64,
        keep_until: u64,
    ) -> BridgeResult<bool> {
        let text = json(answer)?;
        transaction!(&self.store, |connection| {
            self.store.scope(connection, tenant).await?;
            let answered = sqlx::query(
                "UPDATE input_requests
                 SET state = 'answered', answer = $3, answered_at = $4, expires_at = $5
                 WHERE tenant_id = $1 AND id = $2 AND state = 'open'",
            )
            .bind(tenant)
            .bind(id)
            .bind(&text)
            .bind(secs(now))
            .bind(secs(keep_until))
            .execute(&mut *connection)
            .await?
            .rows_affected()
                > 0;
            if answered {
                tenants::record_in(connection, tenant, by, "input.answered", id, now).await?;
            }
            Ok(answered)
        })
    }
}
