//! `machine_root_steps` (migration 0052), each tenant's own under row-level security, and the
//! hub's root-step key in `hub_secrets`. Every change to a step is recorded on the tenant's
//! chain in the same transaction: `root_step.requested`, `.approved`, `.denied`, `.expired`,
//! `.ran`.

use devagotchi_contracts::{BridgeError, BridgeResult, RootStepState};
use ed25519_dalek::SigningKey;
use sqlx::{AnyConnection, Row, any::AnyRow};

use super::model::{Ask, Status, Step, WAITING_FOR_MS};
use crate::engine::store::{Failed, Store, transaction};
use crate::identity::accounts::tenants;

/// Its columns, in the order `row` reads them.
macro_rules! columns {
    () => {
        "tenant_id, id, account, client, machine, generation, command, shell, argv::text, cwd, \
         timeout_ms, digest, status, asked_at, decided_at, passkey, statement, signature, \
         ended_at, outcome, exit_code"
    };
}

fn row(row: &AnyRow) -> Result<Step, Failed> {
    let ms = |at: Option<i64>| at.map(|at| at.max(0) as u64);
    let status: String = row.try_get(12)?;
    let argv: String = row.try_get(8)?;
    let argv: Vec<String> = serde_json::from_str(&argv)
        .map_err(|e| BridgeError::new("account_store", format!("a root step's argv: {e}")))?;
    let ask = Ask {
        account: row.try_get(2)?,
        client: row.try_get(3)?,
        machine: row.try_get(4)?,
        generation: row.try_get(5)?,
        command: row.try_get(6)?,
        shell: row.try_get(7)?,
        cwd: row.try_get(9)?,
        timeout_ms: row.try_get::<i64, _>(10)?.max(1) as u64,
    };
    if ask.argv() != argv {
        return Err(
            BridgeError::new("account_store", "a root step's argv is not its command").into(),
        );
    }
    Ok(Step {
        tenant: row.try_get(0)?,
        id: row.try_get(1)?,
        digest: row.try_get(11)?,
        status: Status::parse(&status)
            .ok_or_else(|| BridgeError::new("account_store", "a root step's status is unknown"))?,
        asked_at: row.try_get::<i64, _>(13)?.max(0) as u64,
        decided_at: ms(row.try_get(14)?),
        passkey: row.try_get(15)?,
        statement: row.try_get(16)?,
        signature: row.try_get(17)?,
        ended_at: ms(row.try_get(18)?),
        outcome: row.try_get(19)?,
        exit_code: row.try_get(20)?,
        ask,
    })
}

async fn load_in(c: &mut AnyConnection, tenant: &str, id: &str) -> Result<Option<Step>, Failed> {
    let found = sqlx::query(concat!(
        "SELECT ",
        columns!(),
        " FROM machine_root_steps WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    ))
    .bind(tenant)
    .bind(id)
    .fetch_optional(&mut *c)
    .await?;
    found.as_ref().map(row).transpose()
}

async fn record(
    c: &mut AnyConnection,
    step: &Step,
    actor: &str,
    event: &str,
    now_ms: u64,
) -> Result<(), Failed> {
    let detail = serde_json::json!({
        "step": step.id,
        "machine": step.ask.machine,
        "client": step.ask.client,
        "passkey": step.passkey,
        "outcome": step.outcome,
        "exit_code": step.exit_code,
    });
    tenants::record_in(
        c,
        &step.tenant,
        actor,
        event,
        &detail.to_string(),
        now_ms / 1000,
    )
    .await
}

async fn set_status(c: &mut AnyConnection, step: &Step) -> Result<(), Failed> {
    sqlx::query(
        "UPDATE machine_root_steps SET status = $3, decided_at = $4, passkey = $5, \
         statement = $6, signature = $7, ended_at = $8, outcome = $9, exit_code = $10 \
         WHERE tenant_id = $1 AND id = $2",
    )
    .bind(&step.tenant)
    .bind(&step.id)
    .bind(step.status.as_str())
    .bind(step.decided_at.map(|at| at as i64))
    .bind(step.passkey.as_deref())
    .bind(step.statement.as_deref())
    .bind(step.signature.as_deref())
    .bind(step.ended_at.map(|at| at as i64))
    .bind(step.outcome.as_deref())
    .bind(step.exit_code)
    .execute(&mut *c)
    .await?;
    Ok(())
}

/// The hub's root-step key, made on first use. Every hub instance on one store shares it.
pub async fn key(store: &Store) -> BridgeResult<SigningKey> {
    let seed = crate::engine::system::random::<32>();
    let stored: Vec<u8> = transaction!(store, |c| {
        sqlx::query(
            "INSERT INTO hub_secrets (name, value) VALUES ('root_step_key', $1) \
             ON CONFLICT (name) DO NOTHING",
        )
        .bind(seed.to_vec())
        .execute(&mut *c)
        .await?;
        Ok(
            sqlx::query("SELECT value FROM hub_secrets WHERE name = 'root_step_key'")
                .fetch_one(&mut *c)
                .await?
                .try_get::<Vec<u8>, _>(0)?,
        )
    })?;
    let seed: [u8; 32] = stored.try_into().map_err(|_| {
        BridgeError::new(
            "account_store",
            "the root-step key in the store is not 32 bytes; restore the store from a backup",
        )
    })?;
    Ok(SigningKey::from_bytes(&seed))
}

/// The open step for `ask` (waiting or approved, the same digest), or a new one named `id`.
/// Waiting steps past their time expire first. Returns the step and whether it is new.
pub async fn ask(
    store: &Store,
    tenant: &str,
    id: &str,
    ask: &Ask,
    now_ms: u64,
) -> BridgeResult<(Step, bool)> {
    let digest = ask.digest();
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        let stale = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            " FROM machine_root_steps WHERE tenant_id = $1 AND account = $2 \
             AND status = 'waiting' AND asked_at <= $3 FOR UPDATE"
        ))
        .bind(tenant)
        .bind(&ask.account)
        .bind(now_ms.saturating_sub(WAITING_FOR_MS) as i64)
        .fetch_all(&mut *c)
        .await?;
        for stale in &stale {
            let mut step = row(stale)?;
            step.status = Status::Expired;
            set_status(c, &step).await?;
            record(
                c,
                &step,
                &step.ask.account.clone(),
                "root_step.expired",
                now_ms,
            )
            .await?;
        }
        let open = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            " FROM machine_root_steps WHERE tenant_id = $1 AND account = $2 \
             AND digest = $3 AND status IN ('waiting', 'approved') ORDER BY asked_at DESC LIMIT 1"
        ))
        .bind(tenant)
        .bind(&ask.account)
        .bind(&digest)
        .fetch_optional(&mut *c)
        .await?;
        if let Some(open) = open {
            return Ok((row(&open)?, false));
        }
        let argv = serde_json::to_string(&ask.argv())
            .map_err(|e| BridgeError::new("internal_error", e.to_string()))?;
        sqlx::query(
            "INSERT INTO machine_root_steps (tenant_id, id, account, client, machine, generation, \
             command, shell, argv, cwd, timeout_ms, digest, status, asked_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10, $11, $12, 'waiting', $13)",
        )
        .bind(tenant)
        .bind(id)
        .bind(&ask.account)
        .bind(&ask.client)
        .bind(&ask.machine)
        .bind(&ask.generation)
        .bind(&ask.command)
        .bind(&ask.shell)
        .bind(argv)
        .bind(&ask.cwd)
        .bind(ask.timeout_ms as i64)
        .bind(&digest)
        .bind(now_ms as i64)
        .execute(&mut *c)
        .await?;
        let step = load_in(c, tenant, id)
            .await?
            .ok_or_else(|| BridgeError::new("account_store", "a new root step was not kept"))?;
        record(c, &step, &ask.account, "root_step.requested", now_ms).await?;
        Ok((step, true))
    })
}

/// `account`'s steps of `tenant` still waiting for it at `now_ms`, newest first, at most 50:
/// what the person is asked (`input::asks`).
pub async fn waiting_of(
    store: &Store,
    tenant: &str,
    account: &str,
    now_ms: u64,
) -> BridgeResult<Vec<Step>> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        let rows = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            " FROM machine_root_steps WHERE tenant_id = $1 AND account = $2 AND status = 'waiting'
              AND asked_at > $3 ORDER BY asked_at DESC LIMIT 50"
        ))
        .bind(tenant)
        .bind(account)
        .bind(now_ms.saturating_sub(WAITING_FOR_MS) as i64)
        .fetch_all(&mut *c)
        .await?;
        rows.iter().map(row).collect::<Result<Vec<_>, Failed>>()
    })
}

/// The step `id` of `tenant`.
pub async fn load(store: &Store, tenant: &str, id: &str) -> BridgeResult<Option<Step>> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        load_in(c, tenant, id).await
    })
}

/// What a person's decision does to a step.
#[derive(Clone)]
pub enum Decision {
    /// Approved with this passkey (hex), signed as this statement.
    Approve {
        passkey: String,
        statement: String,
        signature: String,
    },
    Deny,
}

/// `account`'s decision on its own step `id`, while it waits. Returns the step as decided, or
/// `None` when it is not this account's or not waiting any more.
pub async fn decide(
    store: &Store,
    tenant: &str,
    id: &str,
    account: &str,
    decision: Decision,
    now_ms: u64,
) -> BridgeResult<Option<Step>> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        let Some(mut step) = load_in(c, tenant, id).await? else {
            return Ok(None);
        };
        if step.ask.account != account || !step.waiting(now_ms) {
            return Ok(None);
        }
        step.decided_at = Some(now_ms);
        let event = match decision.clone() {
            Decision::Approve {
                passkey,
                statement,
                signature,
            } => {
                step.status = Status::Approved;
                step.passkey = Some(passkey);
                step.statement = Some(statement);
                step.signature = Some(signature);
                "root_step.approved"
            }
            Decision::Deny => {
                step.status = Status::Denied;
                "root_step.denied"
            }
        };
        set_status(c, &step).await?;
        record(c, &step, account, event, now_ms).await?;
        Ok(Some(step))
    })
}

/// The machine answered for an approved step: it ran (`state`), or it never will (`expired`).
pub async fn settle(
    store: &Store,
    tenant: &str,
    id: &str,
    ended: Result<&RootStepState, ()>,
    now_ms: u64,
) -> BridgeResult<()> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        let Some(mut step) = load_in(c, tenant, id).await? else {
            return Ok(());
        };
        if step.status != Status::Approved {
            return Ok(());
        }
        step.ended_at = Some(now_ms);
        let event = match ended {
            Ok(state) => {
                step.status = Status::Ran;
                step.outcome = serde_json::to_value(&state.state)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned));
                step.exit_code = state.exit_code;
                "root_step.ran"
            }
            Err(()) => {
                // The statement and passkey stay: what was approved is on the record.
                step.status = Status::Expired;
                "root_step.expired"
            }
        };
        set_status(c, &step).await?;
        record(c, &step, &step.ask.account.clone(), event, now_ms).await?;
        Ok(())
    })
}
