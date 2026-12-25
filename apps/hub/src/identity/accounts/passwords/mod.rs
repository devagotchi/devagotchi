//! Email and password sign-in on a hosted hub (spec first-connect, A1). Sign-up makes the
//! account and tenant as any sign-in does (`identities.rs`), as the sign-in (`email`,
//! <address>) that also leads a sign-in to its tenant, with the argon2id hash beside it in
//! the same transaction (`passwords`, migration 0013). A wrong password and an unknown
//! address answer the same after the same work; ten failures per address in 15 minutes
//! and it waits. Neither the password nor its hash is ever logged.

pub mod model;
#[cfg(test)]
mod tests;

use super::sessions::{Ending, FRESH_SECS, session_hash};
use super::{email::normalize_email, identities::Proven, *};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

const FAILURES_MAX: usize = 10; // per address in FAILURES_SECS
const FAILURES_SECS: u64 = 15 * 60;

fn wrong() -> BridgeError {
    BridgeError::new("password_wrong", "email or password is wrong")
}
fn taken() -> BridgeError {
    BridgeError::new("email_taken", "that email already has an account")
}

fn hash_with(password: &[u8], salt: &[u8]) -> Option<String> {
    Argon2::default()
        .hash_password_with_salt(password, salt)
        .ok()
        .map(|h| h.to_string())
}

/// The argon2id PHC string of `password`, under a fresh salt, off the async threads.
pub(super) async fn hash_of(password: &str) -> BridgeResult<String> {
    let (password, salt) = (password.to_string(), crate::engine::system::random::<16>());
    tokio::task::spawn_blocking(move || hash_with(password.as_bytes(), &salt))
        .await
        .ok()
        .flatten()
        .ok_or_else(|| BridgeError::new("password_hash", "could not hash the password"))
}

/// Whether `password` is the one `hash` holds; with no hash, the same work against a dummy.
pub(super) async fn matches(hash: Option<String>, password: &str) -> bool {
    static DUMMY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let password = password.to_string();
    tokio::task::spawn_blocking(move || {
        let dummy =
            DUMMY.get_or_init(|| hash_with(b"not anyone's password", &[7; 16]).unwrap_or_default());
        let parsed = PasswordHash::new(hash.as_deref().unwrap_or(dummy));
        let ok = parsed.is_ok_and(|p| {
            Argon2::default()
                .verify_password(password.as_bytes(), &p)
                .is_ok()
        });
        ok && hash.is_some()
    })
    .await
    .unwrap_or(false)
}

impl Accounts {
    /// A password at least as long as `/admin` → Passwords says (`passwords.min_length`, 8 by
    /// default, never under 8), counted in characters.
    pub(super) fn checked(&self, password: &str) -> BridgeResult<()> {
        let min = self.password_min_length() as usize;
        if password.chars().count() >= min {
            Ok(())
        } else {
            Err(BridgeError::new(
                "password_short",
                format!("use at least {min} characters"),
            ))
        }
    }

    pub(super) fn too_many_failures(&self, email: &str, now: u64) -> bool {
        let mut failures = self
            .password_failures
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        failures.retain(|_, times| {
            times.retain(|at| now.saturating_sub(*at) < FAILURES_SECS);
            !times.is_empty()
        });
        failures
            .get(email)
            .is_some_and(|times| times.len() >= FAILURES_MAX)
    }

    /// A new account and tenant for `email`, signed in by `password` from now on.
    pub async fn sign_up_password(&self, email: &str, password: &str) -> BridgeResult<Account> {
        let email = normalize_email(email)
            .ok_or_else(|| BridgeError::new("invalid_email", "not an email address"))?;
        self.checked(password)?;
        let proven = Proven {
            provider: "email".into(),
            subject: email.clone(),
            verified_email: None,
            name: None,
        };
        self.is_operator_identity(&proven)
            .then(|| Err(taken()))
            .unwrap_or(Ok(()))?;
        let (hash, now) = (hash_of(password).await?, now_secs());
        let (tenant_random, account_random) = (
            crate::engine::system::random::<16>(),
            crate::engine::system::random::<16>(),
        );
        let account = transaction!(&self.store, |connection| {
            // Any account this address already reaches, by password or email link, is taken.
            if self
                .enter(connection, Lookup::Identity("email", &email))
                .await?
                .is_some()
            {
                return Err(taken().into());
            }
            let account = self
                .sign_in_identity_in(
                    connection,
                    &proven,
                    super::identities::Landing::From(None),
                    tenant_random,
                    account_random,
                    now,
                )
                .await?;
            sqlx::query(
                "INSERT INTO auth_passwords (account_id, tenant_id, email, hash, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $5)",
            )
            .bind(&account.id)
            .bind(&account.tenant)
            .bind(&email)
            .bind(&hash)
            .bind(secs(now))
            .execute(&mut *connection)
            .await?;
            Ok(account)
        })?;
        if account.tenant == super::tenants::new_tenant_id(tenant_random) {
            self.extensions.tenant_created(&account.tenant, "sign-up");
        }
        Ok(account)
    }

    /// The account `email` (or a username, launch L12) and `password` reach; `password_wrong`
    /// for an unknown address or username or a wrong password alike, `slow_down` after too many
    /// failures.
    pub async fn sign_in_password(&self, email: &str, password: &str) -> BridgeResult<Account> {
        let email = if email.contains('@') {
            normalize_email(email).unwrap_or_default()
        } else {
            self.email_of_username(email).await?.unwrap_or_default()
        };
        let now = now_secs();
        if self.too_many_failures(&email, now) {
            return Err(BridgeError::new(
                "slow_down",
                "too many tries; wait a few minutes",
            ));
        }
        let found: Option<(Account, String)> = transaction!(&self.store, |connection| {
            let known = !email.is_empty()
                && self
                    .enter(connection, Lookup::Identity("email", &email))
                    .await?
                    .is_some();
            if !known {
                return Ok(None);
            }
            let row = sqlx::query("SELECT account_id, hash FROM auth_passwords WHERE email = $1")
                .bind(&email);
            let Some(row) = row.fetch_optional(&mut *connection).await? else {
                return Ok(None);
            };
            let (id, hash): (String, String) = (row.try_get(0)?, row.try_get(1)?);
            Ok(account_in(connection, &id)
                .await?
                .map(|account| (account, hash)))
        })?;
        let (account, hash) = found.map_or((None, None), |(a, h)| (Some(a), Some(h)));
        if !matches(hash, password).await {
            let mut failures = self
                .password_failures
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            failures.entry(email).or_default().push(now);
            return Err(wrong());
        }
        let account = account.ok_or_else(wrong)?;
        account
            .disabled_at
            .map_or(Ok(account.clone()), |_| Err(account_disabled(&account.id)))
    }

    /// The account whose password login is `email`, if any (`devagotchi hub test-accounts`).
    pub(crate) async fn password_account_of(&self, email: &str) -> BridgeResult<Option<String>> {
        let Some(email) = normalize_email(email) else {
            return Ok(None);
        };
        transaction!(&self.store, |connection| {
            if self
                .enter(connection, Lookup::Identity("email", &email))
                .await?
                .is_none()
            {
                return Ok(None);
            }
            let found =
                sqlx::query_scalar("SELECT account_id FROM auth_passwords WHERE email = $1")
                    .bind(&email);
            Ok(found.fetch_optional(&mut *connection).await?)
        })
    }

    /// The account a password sign-up made for `proven`'s verified address, when `proven`
    /// itself reaches no account yet: the page that offers to link them (`identity/web/providers.rs`).
    pub async fn password_account_for(&self, proven: &Proven) -> BridgeResult<Option<String>> {
        let Some(email) = proven.verified_email.as_deref().and_then(normalize_email) else {
            return Ok(None);
        };
        transaction!(&self.store, |connection| {
            let known = self
                .enter(
                    connection,
                    Lookup::Identity(&proven.provider, &proven.subject),
                )
                .await?;
            if known.is_some()
                || self
                    .enter(connection, Lookup::Identity("email", &email))
                    .await?
                    .is_none()
            {
                return Ok(None);
            }
            let found =
                sqlx::query_scalar("SELECT account_id FROM auth_passwords WHERE email = $1")
                    .bind(&email);
            Ok(found.fetch_optional(&mut *connection).await?)
        })
    }

    /// Set `account`'s password or change it, for the address its email sign-in proves,
    /// else the first address a provider verified for it.
    #[cfg(test)]
    pub async fn set_password(&self, account: &str, password: &str) -> BridgeResult<()> {
        let email = transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let first = |sql| sqlx::query_scalar::<_, String>(sql).bind(account);
            let local = first("SELECT subject FROM auth_identities WHERE account = $1 AND provider = 'email' ORDER BY created_at LIMIT 1")
                .fetch_optional(&mut *connection).await?;
            match local {
                Some(email) => Ok(Some(email)),
                None => Ok(first("SELECT email FROM auth_identities WHERE account = $1 AND email IS NOT NULL ORDER BY created_at LIMIT 1")
                    .fetch_optional(&mut *connection).await?),
            }
        })?
        .ok_or_else(|| {
            BridgeError::new(
                "no_email",
                "choose a login email address for this account",
            )
        })?;
        self.set_password_for_email(account, &email, password).await
    }

    /// Set a local email/password credential. The address is a login name, not a claim that
    /// the mailbox is verified; email recovery separately proves mailbox access when enabled.
    pub async fn set_password_for_email(
        &self,
        account: &str,
        email: &str,
        password: &str,
    ) -> BridgeResult<()> {
        self.write_password(account, email, password, Ending::None)
            .await
    }

    /// The person's own change of their password, from the browser holding `session`: the
    /// current password must match, unless the account has none yet or the session signed in
    /// within [`FRESH_SECS`] (`reauth_required` otherwise). Every other session of the account
    /// ends in the same transaction, so a thief signed in elsewhere is signed out
    /// (sign-in-and-sessions S1).
    pub async fn change_password(
        &self,
        account: &str,
        email: &str,
        password: &str,
        current: Option<&str>,
        session: &str,
    ) -> BridgeResult<()> {
        let (held, opened) = transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let held: Option<String> =
                sqlx::query_scalar("SELECT hash FROM auth_passwords WHERE account_id = $1")
                    .bind(account)
                    .fetch_optional(&mut *connection)
                    .await?;
            let opened: Option<i64> = sqlx::query_scalar(
                "SELECT created_at FROM auth_sessions WHERE account = $1 AND hash = $2",
            )
            .bind(account)
            .bind(session_hash(session))
            .fetch_optional(&mut *connection)
            .await?;
            Ok((held, opened.map(unsecs)))
        })?;
        let opened = opened.ok_or_else(|| {
            BridgeError::new("sign_in_required", "sign in again to change your password")
        })?;
        match (
            held,
            current.map(str::trim).filter(|typed| !typed.is_empty()),
        ) {
            (Some(held), Some(typed)) => {
                if !matches(Some(held), typed).await {
                    return Err(wrong());
                }
            }
            (Some(_), None) if now_secs().saturating_sub(opened) > FRESH_SECS => {
                return Err(BridgeError::new(
                    "reauth_required",
                    "enter your current password to change it",
                ));
            }
            _ => {}
        }
        let keep = session_hash(session);
        self.write_password(account, email, password, Ending::AllBut(&keep))
            .await
    }

    /// The hub operator's recovery of an existing account (`devagotchi hub set-password`): the
    /// same credential, and the account's browser sessions end in the same transaction.
    pub async fn reset_password_for_email(
        &self,
        account: &str,
        email: &str,
        password: &str,
    ) -> BridgeResult<()> {
        self.write_password(account, email, password, Ending::All)
            .await
    }

    async fn write_password(
        &self,
        account: &str,
        email: &str,
        password: &str,
        ending: Ending<'_>,
    ) -> BridgeResult<()> {
        let email = normalize_email(email)
            .ok_or_else(|| BridgeError::new("invalid_email", "not an email address"))?;
        self.checked(password)?;
        let (hash, now) = (hash_of(password).await?, now_secs());
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let holder = account_in(connection, account)
                .await?
                .ok_or_else(|| BridgeError::new("no_account", account))?;
            if self
                .store
                .tenant_of(connection, Lookup::Identity("email", &email))
                .await?
                .is_none()
            {
                let local_identity = Proven {
                    provider: "email".into(),
                    subject: email.clone(),
                    verified_email: None,
                    name: None,
                };
                super::identities::insert_identity(
                    connection,
                    &holder,
                    &local_identity,
                    self.counting,
                    now,
                )
                .await?;
            } else {
                let belongs_to_account = sqlx::query_scalar::<_, i64>(
                    "SELECT 1 FROM auth_identities WHERE provider = 'email' AND subject = $1 AND account = $2",
                )
                .bind(&email)
                .bind(&holder.id)
                .fetch_optional(&mut *connection)
                .await?
                .is_some();
                if !belongs_to_account {
                    return Err(taken().into());
                }
            }
            sqlx::query("INSERT INTO auth_passwords (account_id, tenant_id, email, hash, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $5)
                 ON CONFLICT (account_id) DO UPDATE SET email = excluded.email, hash = excluded.hash, updated_at = excluded.updated_at")
            .bind(&holder.id).bind(&holder.tenant).bind(&email).bind(&hash).bind(secs(now))
            .execute(&mut *connection).await?;
            super::sessions::end_sessions_in(connection, &holder.id, ending).await?;
            Ok(())
        })
    }

    /// Redeem the owner's one-time setup link to establish local email/password access
    /// without requiring a passkey, OAuth provider, or email server.
    pub async fn set_password_from_owner_link(
        &self,
        token: &str,
        email: &str,
        password: &str,
    ) -> BridgeResult<Account> {
        let email = normalize_email(email)
            .ok_or_else(|| BridgeError::new("invalid_email", "not an email address"))?;
        self.checked(password)?;
        let hash = hash_of(password).await?;
        let now = now_secs();
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Link(&super::hash(token)))
                .await?;
            let link = super::live_link(connection, LinkPurpose::Owner, token, now).await?;
            self.enter(connection, Lookup::Account(&link.account))
                .await?;
            let holder = account_in(connection, &link.account)
                .await?
                .ok_or_else(|| BridgeError::new("invalid_link", "owner link is no longer valid"))?;
            if !holder.owner {
                return Err(
                    BridgeError::new("invalid_link", "owner link is no longer valid").into(),
                );
            }
            if link.replaces {
                sqlx::query("DELETE FROM auth_passkeys WHERE account = $1")
                    .bind(&holder.id)
                    .execute(&mut *connection)
                    .await?;
            }
            if self
                .store
                .tenant_of(connection, Lookup::Identity("email", &email))
                .await?
                .is_some()
            {
                let belongs_to_account = sqlx::query_scalar::<_, i64>(
                    "SELECT 1 FROM auth_identities WHERE provider = 'email' AND subject = $1 AND account = $2",
                )
                .bind(&email)
                .bind(&holder.id)
                .fetch_optional(&mut *connection)
                .await?
                .is_some();
                if !belongs_to_account {
                    return Err(taken().into());
                }
            } else {
                let local_identity = Proven {
                    provider: "email".into(),
                    subject: email.clone(),
                    verified_email: None,
                    name: None,
                };
                super::identities::insert_identity(
                    connection,
                    &holder,
                    &local_identity,
                    self.counting,
                    now,
                )
                .await?;
            }
            sqlx::query("INSERT INTO auth_passwords (account_id, tenant_id, email, hash, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $5)
                 ON CONFLICT (account_id) DO UPDATE SET email = excluded.email, hash = excluded.hash, updated_at = excluded.updated_at")
            .bind(&holder.id).bind(&holder.tenant).bind(&email).bind(&hash).bind(secs(now))
            .execute(&mut *connection).await?;
            let spent = sqlx::query(
                "UPDATE auth_links SET used_at = $1 WHERE hash = $2 AND used_at IS NULL",
            )
            .bind(secs(now))
            .bind(super::hash(token))
            .execute(&mut *connection)
            .await?
            .rows_affected();
            if spent != 1 {
                return Err(
                    BridgeError::new("invalid_link", "owner link is no longer valid").into(),
                );
            }
            sqlx::query("DELETE FROM auth_claim_codes")
                .execute(&mut *connection)
                .await?;
            sqlx::query("DELETE FROM auth_sessions WHERE account = $1")
                .bind(&holder.id)
                .execute(&mut *connection)
                .await?;
            Ok(holder)
        })
    }
}
