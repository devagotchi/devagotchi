//! The SQL of a move (`super`): what a guest holds, read in one transaction, and the move
//! itself, which reads it again in its own and asks the caller's decision before it writes.

use super::super::*;
use super::{Fate, HeldBoard, HeldMachine, Holdings, Moved, Plan, boards};
use crate::identity::model::{ChainRecord, MoveCounts};

fn no_account(id: &str) -> BridgeError {
    BridgeError::new("no_account", format!("no account {id}"))
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// `stored` without `tag-` in front, when it has it.
fn shown(stored: &str, tenant: &str) -> String {
    let tag = format!("{}-", tenants::tag(tenant));
    stored.strip_prefix(&tag).unwrap_or(stored).to_string()
}

/// The machines `owner` holds and has not revoked, by stored name (hub-wide rows).
async fn machines_of(connection: &mut AnyConnection, owner: &str) -> Result<Vec<String>, Failed> {
    Ok(sqlx::query_scalar(
        "SELECT name FROM machine_devices WHERE owner = $1 AND revoked_at IS NULL ORDER BY name",
    )
    .bind(owner)
    .fetch_all(&mut *connection)
    .await?)
}

/// The names of the boards `owner` holds in `tenant` (scoped to it).
async fn board_names(
    connection: &mut AnyConnection,
    tenant: &str,
    owner: &str,
) -> Result<Vec<HeldBoard>, Failed> {
    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT id, project_name FROM board_projects
         WHERE tenant_id = $1 AND owner_id = $2 AND retired_at IS NULL ORDER BY project_name, id",
    )
    .bind(tenant)
    .bind(owner)
    .fetch_all(&mut *connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name)| HeldBoard {
            name: name.unwrap_or_else(|| id.clone()),
            id,
        })
        .collect())
}

async fn has_offers(connection: &mut AnyConnection, tenant: &str) -> Result<bool, Failed> {
    Ok(
        sqlx::query("SELECT 1 FROM tenancy_offers WHERE tenant_id = $1")
            .bind(tenant)
            .fetch_optional(&mut *connection)
            .await?
            .is_some(),
    )
}

/// The latest record on `tenant`'s chain (scoped to it): the one just written.
async fn head_in(connection: &mut AnyConnection, tenant: &str) -> Result<ChainRecord, Failed> {
    let row = sqlx::query(
        "SELECT seq, event, detail, hash FROM tenancy_events
         WHERE tenant_id = $1 ORDER BY seq DESC LIMIT 1",
    )
    .bind(tenant)
    .fetch_one(&mut *connection)
    .await?;
    Ok(ChainRecord {
        tenant: tenant.to_string(),
        seq: u32::try_from(row.try_get::<i64, _>(0)?).unwrap_or(u32::MAX),
        event: row.try_get(1)?,
        detail: row.try_get(2)?,
        hash: row.try_get(3)?,
    })
}

/// What `guest` holds and what `into` has, inside the caller's transaction, which is scoped
/// to the guest's tenant afterwards.
async fn holdings_in(
    accounts: &Accounts,
    connection: &mut AnyConnection,
    guest: &str,
    into: &str,
    now: u64,
) -> Result<Holdings, Failed> {
    // The account, in its tenant.
    if accounts
        .enter(connection, Lookup::Account(into))
        .await?
        .is_none()
    {
        return Err(no_account(into).into());
    }
    let into_account = account_in(connection, into)
        .await?
        .ok_or_else(|| no_account(into))?;
    // By the name each is reached by: its own, or the one it had in a guest moved in before.
    let into_machines = machines_of(connection, into)
        .await?
        .iter()
        .map(|stored| {
            crate::commercial::tenancy::machines::untagged(stored)
                .map_or_else(|| stored.clone(), str::to_string)
        })
        .collect();
    let into_boards = board_names(connection, &into_account.tenant, into)
        .await?
        .into_iter()
        .map(|board| board.name)
        .collect();
    let into_offers = has_offers(connection, &into_account.tenant).await?;
    // Then the guest, in its own.
    if accounts
        .enter(connection, Lookup::Account(guest))
        .await?
        .is_none()
    {
        return Err(no_account(guest).into());
    }
    let guest_account = account_in(connection, guest)
        .await?
        .ok_or_else(|| no_account(guest))?;
    let tenant = guest_account.tenant.clone();
    let others: i64 =
        sqlx::query_scalar("SELECT count(*) FROM auth_accounts WHERE tenant_id = $1 AND id <> $2")
            .bind(&tenant)
            .bind(guest)
            .fetch_one(&mut *connection)
            .await?;
    let kind: Option<String> = sqlx::query_scalar("SELECT kind FROM tenancy_tenants WHERE id = $1")
        .bind(&tenant)
        .fetch_optional(&mut *connection)
        .await?;
    let orgs: Vec<String> = sqlx::query_scalar("SELECT tenant_id FROM devagotchi.orgs_of($1)")
        .bind(guest)
        .fetch_all(&mut *connection)
        .await?;
    let shared = others > 0
        || kind.as_deref() != Some("account")
        || orgs.iter().any(|org| *org != into_account.tenant);
    let machines = machines_of(connection, guest)
        .await?
        .into_iter()
        .map(|stored| HeldMachine {
            shown: shown(&stored, &tenant),
            stored,
        })
        .collect();
    let apps: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT t.family, min(c.name) FROM oauth_tokens t
         LEFT JOIN oauth_clients c ON c.id = t.client
         WHERE t.tenant_id = $1 AND t.account = $2 AND t.kind = 'refresh'
           AND t.used_at IS NULL AND t.expires_at > $3
         GROUP BY t.family ORDER BY t.family",
    )
    .bind(&tenant)
    .bind(guest)
    .bind(secs(now))
    .fetch_all(&mut *connection)
    .await?;
    let boards = board_names(connection, &tenant, guest).await?;
    let offers = has_offers(connection, &tenant).await?;
    Ok(Holdings {
        lapsed: accounts.lapsed(&guest_account, now),
        guest: guest_account,
        into: into_account,
        shared,
        machines,
        into_machines,
        apps: apps
            .into_iter()
            .map(|(family, name)| name.unwrap_or(family))
            .collect(),
        boards,
        into_boards,
        offers,
        into_offers,
    })
}

impl Accounts {
    /// What `guest` holds and what `into` has. It writes nothing.
    pub async fn guest_holdings(&self, guest: &str, into: &str) -> BridgeResult<Holdings> {
        let now = now_secs();
        transaction!(&self.store, |connection| {
            holdings_in(self, connection, guest, into, now).await
        })
    }

    /// Move `guest` into `into`, in one transaction: what the guest holds is read again and
    /// `decide` says what becomes of each part (a refusal writes nothing), then everything
    /// moves as it said.
    pub async fn move_guest(
        &self,
        guest: &str,
        into: &str,
        decide: impl Fn(&Holdings) -> BridgeResult<Plan>,
    ) -> BridgeResult<Moved> {
        let now = now_secs();
        let fresh: Vec<String> = (0..64)
            .map(|_| format!("b-{}", hex::encode(random::<32>())))
            .collect();
        transaction!(&self.store, |connection| {
            let holdings = holdings_in(self, connection, guest, into, now).await?;
            let plan = decide(&holdings)?;
            move_in(self, connection, &holdings, &plan, &fresh, now).await
        })
    }
}

/// The move itself, inside the caller's transaction (scoped to the guest's tenant).
async fn move_in(
    accounts: &Accounts,
    connection: &mut AnyConnection,
    holdings: &Holdings,
    plan: &Plan,
    fresh: &[String],
    now: u64,
) -> Result<Moved, Failed> {
    let (guest, into) = (&holdings.guest, &holdings.into);
    let (from, to) = (guest.tenant.as_str(), into.tenant.as_str());
    let store = &accounts.store;
    store.scope(connection, from).await?;
    // What leaves the guest's tenant, read before it goes.
    let mut tokens =
        boards::rows_in(connection, "oauth_tokens", "account", from, &guest.id).await?;
    for (table, column) in [("oauth_tokens", "account"), ("oauth_codes", "account")] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE tenant_id = $1 AND {column} = $2"
        )))
        .bind(from)
        .bind(&guest.id)
        .execute(&mut *connection)
        .await?;
    }
    let sessions_ended =
        sqlx::query("DELETE FROM auth_sessions WHERE tenant_id = $1 AND account = $2")
            .bind(from)
            .bind(&guest.id)
            .execute(&mut *connection)
            .await?
            .rows_affected();
    let mut clients =
        boards::rows_in(connection, "tenancy_clients", "tenant_id", from, from).await?;
    let mut offers = Vec::new();
    if plan.offers {
        offers = boards::rows_in(connection, "tenancy_offers", "tenant_id", from, from).await?;
        sqlx::query("DELETE FROM tenancy_offers WHERE tenant_id = $1")
            .bind(from)
            .execute(&mut *connection)
            .await?;
    }
    let moving: Vec<(&str, &str)> = plan
        .boards
        .iter()
        .filter_map(|(id, fate)| match fate {
            Fate::Move(name) => Some((id.as_str(), name.as_str())),
            Fate::Stay => None,
        })
        .collect();
    let copied = boards::read_in(connection, from, &moving).await?;
    let disabled = sqlx::query(
        "UPDATE auth_accounts SET merged_into = $3, disabled_at = $4
         WHERE tenant_id = $1 AND id = $2 AND provisional = 1 AND disabled_at IS NULL",
    )
    .bind(from)
    .bind(&guest.id)
    .bind(&into.id)
    .bind(secs(now))
    .execute(&mut *connection)
    .await?
    .rows_affected();
    if disabled != 1 {
        return Err(BridgeError::new("not_a_guest", "that account is no longer a guest").into());
    }
    let stayed = |items: &[(String, Fate)]| items.iter().filter(|(_, f)| *f == Fate::Stay).count();
    let moved = MoveCounts {
        machines: count(plan.machines.len() - stayed(&plan.machines)),
        apps: count(holdings.apps.len()),
        boards: count(moving.len()),
        offers: u32::from(plan.offers),
    };
    let left = MoveCounts {
        machines: count(stayed(&plan.machines)),
        boards: count(stayed(&plan.boards)),
        ..MoveCounts::default()
    };
    let detail = |way: &str, other: &str| {
        format!(
            "{way} {other}: machines {}, apps {}, boards {}, offers {}; left machines {}, boards {}; sessions ended {sessions_ended}",
            moved.machines, moved.apps, moved.boards, moved.offers, left.machines, left.boards
        )
    };
    tenants::record_in(
        connection,
        from,
        &guest.id,
        "account.merged",
        &detail("into", &into.id),
        now,
    )
    .await?;
    let mut records = vec![head_in(connection, from).await?];
    // Into the account's tenant.
    store.scope(connection, to).await?;
    for row in tokens.iter_mut() {
        boards::set(row, "tenant_id", to);
        boards::set(row, "account", &into.id);
    }
    boards::insert_rows(connection, "oauth_tokens", &tokens).await?;
    for row in clients.iter_mut() {
        boards::set(row, "tenant_id", to);
    }
    // The families that called join the account's: the earlier first call, the later last.
    if !clients.is_empty() {
        let json = serde_json::to_string(&clients)
            .map_err(|error| BridgeError::new("account_store", error.to_string()))?;
        sqlx::query(
            "INSERT INTO tenancy_clients
             SELECT * FROM json_populate_recordset(NULL::tenancy_clients, $1::json)
             ON CONFLICT (tenant_id, family) DO UPDATE SET
               first_call_at = LEAST(tenancy_clients.first_call_at, excluded.first_call_at),
               last_call_at = GREATEST(tenancy_clients.last_call_at, excluded.last_call_at)",
        )
        .bind(json)
        .execute(&mut *connection)
        .await?;
    }
    for row in offers.iter_mut() {
        boards::set(row, "tenant_id", to);
        boards::set(row, "account", &into.id);
    }
    boards::insert_rows(connection, "tenancy_offers", &offers).await?;
    boards::write_in(connection, to, &into.id, copied, fresh).await?;
    tenants::record_in(
        connection,
        to,
        &into.id,
        "account.merged",
        &detail("from", &guest.id),
        now,
    )
    .await?;
    records.push(head_in(connection, to).await?);
    // Hub-wide: the machines, their codes, the browser's phones.
    for (stored, fate) in &plan.machines {
        match fate {
            Fate::Move(_) => {
                sqlx::query("UPDATE machine_devices SET owner = $1 WHERE name = $2 AND owner = $3")
                    .bind(&into.id)
                    .bind(stored)
                    .bind(&guest.id)
                    .execute(&mut *connection)
                    .await?;
            }
            Fate::Stay => {
                crate::machines::devices::revoke_in(connection, stored, now).await?;
            }
        }
    }
    for sql in [
        "UPDATE machine_enroll_codes SET owner = $1 WHERE owner = $2 AND used_at IS NULL",
        "UPDATE push_subscriptions SET subject = $1 WHERE subject = $2",
    ] {
        sqlx::query(sql)
            .bind(&into.id)
            .bind(&guest.id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(Moved {
        into: into.name.clone(),
        moved,
        left,
        sessions_ended: u32::try_from(sessions_ended).unwrap_or(u32::MAX),
        records,
    })
}
