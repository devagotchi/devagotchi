//! Browser sessions on the hub's own accounts (32a-2): the browser holds a random id in a
//! `__Host-` cookie; the hub keeps only its SHA-256, the account, and the passkey that
//! opened it. A session ends after [`SESSION_IDLE_SECS`] unused, at [`SESSION_MAX_SECS`]
//! however much it is used, when its passkey is removed, when the account is disabled,
//! when a one-time link for the account is spent, or when its person signs out, ends it from
//! the Security page, or changes their password elsewhere.
//!
//! Each session keeps where it was opened: the browser's user agent and the address it came
//! from ([`Origin`], set around every request by `identity::security::http::origin`), so the
//! person sees where they are signed in (sign-in-and-sessions S1).

use super::*;

/// A session nobody has used for this long ends.
pub const SESSION_IDLE_SECS: u64 = 30 * 24 * 3600;
/// No session lasts longer than this, however often it is used.
pub const SESSION_MAX_SECS: u64 = 90 * 24 * 3600;
/// No session as staff (the panel's own, ADR 0011) lasts longer than this: a staff member signs
/// in again for the panel at least twice a day.
pub const STAFF_MAX_SECS: u64 = 12 * 3600;
/// Sessions one account keeps at once; past it the least recently used one ends.
pub const MAX_SESSIONS_PER_ACCOUNT: usize = 50;
/// A session opened this recently counts as a fresh sign-in: changing the password from it
/// needs no current password.
pub const FRESH_SECS: u64 = 10 * 60;

/// Where the request being served came from: what a session opened during it keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origin {
    /// The browser's `User-Agent`, at most 400 characters.
    pub user_agent: Option<String>,
    /// The client's address, through `tenancy.trusted_proxies`.
    pub address: Option<String>,
    /// The name the request came on (ADR 0011): a session opened while serving it is good there
    /// alone.
    pub name: Option<String>,
}

tokio::task_local! {
    static ORIGIN: Origin;
}

/// Serve `request` from `origin`: a session it opens keeps where it came from.
pub async fn from_origin<F: std::future::Future>(origin: Origin, request: F) -> F::Output {
    ORIGIN.scope(origin, request).await
}

/// Where the request being served came from; nothing outside one.
pub fn origin() -> Origin {
    ORIGIN.try_with(Clone::clone).unwrap_or_default()
}

/// `future`, run in a task of its own, still knowing where the request came from: a session it
/// opens is bound to the name the request came on, and what it logs keeps the request's id.
pub fn carried<F: std::future::Future>(future: F) -> impl std::future::Future<Output = F::Output> {
    from_origin(origin(), devagotchi_diagnostics::trace::carried(future))
}

/// One of an account's live sessions, as its Security page lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSeen {
    /// The first 16 hex digits of the session's hash: names it to end it, admits nothing.
    pub id: String,
    pub user_agent: Option<String>,
    pub address: Option<String>,
    pub created_at: u64,
    pub last_seen: u64,
    /// The session of the browser asking.
    pub current: bool,
}

/// Which of an account's sessions a password change ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending<'a> {
    /// None (setting a first password, or the hub's own setup).
    None,
    /// Every one (the operator's reset).
    All,
    /// Every one but the session with this hash (the person changing it).
    AllBut(&'a str),
}

#[derive(Debug, Clone)]
pub struct Session {
    pub account: Account,
    #[allow(dead_code)] // shown on the account page (32a-3)
    pub created_at: u64,
    pub last_seen: u64,
    /// The name it was opened on (ADR 0011, migration 0068), or the tenant's own domain it was
    /// handed off to (migration 0067); `None`: opened outside a request, good on the hub's own
    /// names. A session is good only at the address it was opened for.
    pub host: Option<String>,
    /// A session as staff: the panel's own, in its own cookie, never a customer's session.
    pub staff: bool,
}

impl Accounts {
    /// Open a session on `account`, opened with `passkey` (none for a session a one-time
    /// link opened). Returns the token for the browser's cookie; only its hash is kept.
    pub async fn open_session(
        &self,
        account: &str,
        passkey: Option<&[u8]>,
    ) -> BridgeResult<String> {
        self.open_session_at(
            account,
            passkey,
            crate::engine::system::random::<32>(),
            now_secs(),
        )
        .await
    }

    pub(crate) async fn open_session_at(
        &self,
        account: &str,
        passkey: Option<&[u8]>,
        random: [u8; 32],
        now: u64,
    ) -> BridgeResult<String> {
        transaction!(&self.store, |connection| {
            self.enter(connection, crate::engine::store::Lookup::Account(account))
                .await?;
            let holder = account_in(connection, account)
                .await?
                .ok_or_else(|| BridgeError::new("no_account", format!("no account {account}")))?;
            if holder.disabled_at.is_some() {
                return Err(account_disabled(account).into());
            }
            insert_session(connection, &holder.tenant, account, passkey, random, now).await
        })
    }

    /// The live session `token` names, if any: not idle too long, not past its limit, on
    /// an account that is not disabled. Seeing it counts as using it.
    pub async fn session(&self, token: &str) -> BridgeResult<Option<Session>> {
        self.session_at(token, now_secs()).await
    }

    pub(crate) async fn session_at(&self, token: &str, now: u64) -> BridgeResult<Option<Session>> {
        if !token.starts_with("dgs_") || token.len() > 128 {
            return Ok(None);
        }
        let key = hash(token);
        let found = transaction!(&self.store, |connection| {
            if self
                .enter(connection, crate::engine::store::Lookup::Session(&key))
                .await?
                .is_none()
            {
                return Ok(None);
            }
            let found = sqlx::query(concat!(
                "SELECT ",
                account_columns_a!(),
                ", s.created_at, s.last_seen, s.expires_at, s.host, s.staff
                 FROM auth_sessions s JOIN auth_accounts a ON a.id = s.account
                 WHERE s.hash = $1"
            ))
            .bind(&key)
            .fetch_optional(&mut *connection)
            .await?
            .map(|row| -> Result<(Session, u64), sqlx::Error> {
                Ok((
                    Session {
                        account: account_row(&row)?,
                        created_at: unsecs(row.try_get(7)?),
                        last_seen: unsecs(row.try_get(8)?),
                        host: row.try_get(10)?,
                        staff: row.try_get(11)?,
                    },
                    unsecs(row.try_get(9)?),
                ))
            })
            .transpose()?;
            let Some((mut session, expires_at)) = found else {
                return Ok(None);
            };
            // Past its limit, idle too long, on a disabled account, or on an account nobody
            // secured that went unused too long: it has ended, for good.
            if now >= expires_at
                || now >= session.last_seen.saturating_add(SESSION_IDLE_SECS)
                || session.account.disabled_at.is_some()
                || self.lapsed(&session.account, now)
            {
                sqlx::query("DELETE FROM auth_sessions WHERE hash = $1")
                    .bind(&key)
                    .execute(&mut *connection)
                    .await?;
                return Ok(None);
            }
            // Written at most once a minute per session, not on every page.
            if now >= session.last_seen + 60 {
                sqlx::query("UPDATE auth_sessions SET last_seen = $1 WHERE hash = $2")
                    .bind(secs(now))
                    .bind(&key)
                    .execute(&mut *connection)
                    .await?;
                session.last_seen = now;
                tenants::touch(connection, &mut session.account, now).await?;
            }
            // Its tenant's access, settled now: let in, if sign-up opened while it waited.
            let admitted = self
                .settle_in(connection, &mut session.account, now)
                .await?;
            Ok(Some((session, admitted)))
        })?;
        Ok(found.map(|(session, admitted)| {
            self.announce(admitted);
            session
        }))
    }

    /// Add a passkey on a link's authority and open the session it signs in to, in one
    /// transaction: if the session cannot be stored, the link stays live and no passkey is
    /// added. Returns the session's token.
    pub async fn register_with_link(
        &self,
        account: &str,
        credential: &NewCredential,
        label: &str,
        purpose: LinkPurpose,
        token: &str,
    ) -> BridgeResult<String> {
        self.put_passkey(
            account,
            credential,
            label,
            Some((purpose, token)),
            None,
            now_secs(),
            Some(crate::engine::system::random::<32>()),
        )
        .await?
        .ok_or_else(|| BridgeError::new("account_store", "no session was opened"))
    }

    /// End one session (signing out); false when there was none.
    pub async fn end_session(&self, token: &str) -> BridgeResult<bool> {
        let key = hash(token);
        transaction!(&self.store, |connection| {
            self.enter(connection, crate::engine::store::Lookup::Session(&key))
                .await?;
            let removed = sqlx::query("DELETE FROM auth_sessions WHERE hash = $1")
                .bind(&key)
                .execute(&mut *connection)
                .await?
                .rows_affected();
            Ok(removed == 1)
        })
    }

    /// `account`'s live sessions, the one `current` names first, then the most recently used.
    pub async fn sessions_of(
        &self,
        account: &str,
        current: Option<&str>,
    ) -> BridgeResult<Vec<SessionSeen>> {
        let (now, current) = (now_secs(), current.map(hash));
        let mut seen = transaction!(&self.store, |connection| {
            self.enter(connection, crate::engine::store::Lookup::Account(account))
                .await?;
            let rows = sqlx::query(
                "SELECT hash, user_agent, address, created_at, last_seen FROM auth_sessions
                 WHERE account = $1 AND expires_at > $2 AND last_seen + $3 > $2
                 ORDER BY last_seen DESC, created_at DESC",
            )
            .bind(account)
            .bind(secs(now))
            .bind(secs(SESSION_IDLE_SECS))
            .fetch_all(&mut *connection)
            .await?;
            rows.iter()
                .map(|row| -> Result<SessionSeen, sqlx::Error> {
                    let key: String = row.try_get(0)?;
                    Ok(SessionSeen {
                        id: key.chars().take(16).collect(),
                        current: current.as_deref() == Some(key.as_str()),
                        user_agent: row.try_get(1)?,
                        address: row.try_get(2)?,
                        created_at: unsecs(row.try_get(3)?),
                        last_seen: unsecs(row.try_get(4)?),
                    })
                })
                .collect::<Result<Vec<_>, _>>()
                .map_err(Into::into)
        })?;
        seen.sort_by_key(|session| !session.current);
        Ok(seen)
    }

    /// End `account`'s session that `id` names ([`SessionSeen::id`]); false when it has none.
    pub async fn end_session_of(&self, account: &str, id: &str) -> BridgeResult<bool> {
        if id.len() != 16 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(false);
        }
        transaction!(&self.store, |connection| {
            self.enter(connection, crate::engine::store::Lookup::Account(account))
                .await?;
            let removed = sqlx::query(
                "DELETE FROM auth_sessions WHERE account = $1 AND substr(hash, 1, 16) = $2",
            )
            .bind(account)
            .bind(id.to_ascii_lowercase())
            .execute(&mut *connection)
            .await?
            .rows_affected();
            Ok(removed > 0)
        })
    }

    /// End every session of `account` but the one `keep` names (none: every one); how many.
    pub async fn end_sessions_but(&self, account: &str, keep: Option<&str>) -> BridgeResult<u64> {
        let keep = keep.map(hash).unwrap_or_default();
        transaction!(&self.store, |connection| {
            self.enter(connection, crate::engine::store::Lookup::Account(account))
                .await?;
            Ok(end_sessions_in(connection, account, Ending::AllBut(&keep)).await?)
        })
    }
}

/// End `account`'s sessions as `ending` says, in the caller's transaction; how many.
pub(crate) async fn end_sessions_in(
    connection: &mut AnyConnection,
    account: &str,
    ending: Ending<'_>,
) -> Result<u64, sqlx::Error> {
    let keep = match ending {
        Ending::None => return Ok(0),
        Ending::All => "",
        Ending::AllBut(keep) => keep,
    };
    Ok(
        sqlx::query("DELETE FROM auth_sessions WHERE account = $1 AND hash <> $2")
            .bind(account)
            .bind(keep)
            .execute(&mut *connection)
            .await?
            .rows_affected(),
    )
}

/// The hash a session token is kept by: what [`Ending::AllBut`] names.
pub fn session_hash(token: &str) -> String {
    hash(token)
}

/// Store a new session of `account` (of `tenant`, which the caller's transaction is scoped
/// to): expired sessions are cleared, and past the cap the account's least recently used
/// ones make room. Returns its token.
pub(crate) async fn insert_session(
    connection: &mut AnyConnection,
    tenant: &str,
    account: &str,
    passkey: Option<&[u8]>,
    random: [u8; 32],
    now: u64,
) -> Result<String, Failed> {
    insert_in(connection, tenant, account, passkey, random, now, false).await
}

/// [`insert_session`] for a session as staff (`staff`, the panel's own, [`STAFF_MAX_SECS`]) or
/// as a customer. Either is bound to the name the request came on ([`Origin::name`]).
async fn insert_in(
    connection: &mut AnyConnection,
    tenant: &str,
    account: &str,
    passkey: Option<&[u8]>,
    random: [u8; 32],
    now: u64,
    staff: bool,
) -> Result<String, Failed> {
    let token = format!("dgs_{}", URL_SAFE_NO_PAD.encode(random));
    sqlx::query("DELETE FROM auth_sessions WHERE expires_at <= $1 OR last_seen + $2 <= $1")
        .bind(secs(now))
        .bind(secs(SESSION_IDLE_SECS))
        .execute(&mut *connection)
        .await?;
    sqlx::query(
        "DELETE FROM auth_sessions WHERE account = $1 AND hash NOT IN (
           SELECT hash FROM auth_sessions WHERE account = $1
           ORDER BY last_seen DESC, created_at DESC LIMIT $2)",
    )
    .bind(account)
    .bind(secs(MAX_SESSIONS_PER_ACCOUNT as u64 - 1))
    .execute(&mut *connection)
    .await?;
    let origin = origin();
    let lasts = if staff {
        STAFF_MAX_SECS
    } else {
        SESSION_MAX_SECS
    };
    sqlx::query(
        "INSERT INTO auth_sessions
           (hash, account, passkey, created_at, last_seen, expires_at, tenant_id, user_agent,
            address, host, staff)
         VALUES ($1, $2, $3, $4, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(hash(&token))
    .bind(account)
    .bind(passkey)
    .bind(secs(now))
    .bind(secs(now + lasts))
    .bind(tenant)
    .bind(
        origin
            .user_agent
            .map(|agent| agent.chars().take(400).collect::<String>()),
    )
    .bind(
        origin
            .address
            .map(|address| address.chars().take(64).collect::<String>()),
    )
    .bind(origin.name)
    .bind(staff)
    .execute(&mut *connection)
    .await?;
    // Its line in the log once the transaction commits (POA&M 194): a sign-in, or a session a
    // link, a sign-up or the claim opened. Never its token, its address or its browser.
    let (tenant, account) = (tenant.to_string(), account.to_string());
    let passkey = passkey.is_some();
    devagotchi_store::after_commit(move || {
        tracing::info!(target: "hub", kind = "session.opened", tenant = tenant.as_str(),
            actor = account.as_str(), staff, passkey, "act");
    });
    Ok(token)
}

impl Accounts {
    /// Open the panel's own session for `account` (ADR 0011): a staff session, apart from its
    /// session as a customer, for [`STAFF_MAX_SECS`] at most. Whether it is on the staff is the
    /// caller's to say. Returns its token.
    pub async fn open_staff_session(&self, account: &str) -> BridgeResult<String> {
        let (random, now) = (crate::engine::system::random::<32>(), now_secs());
        transaction!(&self.store, |connection| {
            self.enter(connection, crate::engine::store::Lookup::Account(account))
                .await?;
            let holder = account_in(connection, account)
                .await?
                .ok_or_else(|| BridgeError::new("no_account", format!("no account {account}")))?;
            if holder.disabled_at.is_some() {
                return Err(account_disabled(account).into());
            }
            insert_in(connection, &holder.tenant, account, None, random, now, true).await
        })
    }
}

/// The session `token` names (opened in this transaction) is good only on `host`, a tenant's
/// own domain it was handed off to (`tenancy::address`).
pub(crate) async fn bind_to_host_in(
    connection: &mut AnyConnection,
    token: &str,
    host: &str,
) -> Result<(), Failed> {
    sqlx::query("UPDATE auth_sessions SET host = $1 WHERE hash = $2")
        .bind(host)
        .bind(hash(token))
        .execute(&mut *connection)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests;
