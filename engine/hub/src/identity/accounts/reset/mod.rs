//! Password reset by email (ADR 0020; the operator, 2026-12-22: "email/smtp for password reset").
//! Any account with an email asks for a link on the reset page; the link is a one-time link
//! (`auth_links`, purpose `password_reset`): 256 random bits kept as their SHA-256, good for 30
//! minutes, superseding the account's earlier one, spent once. Spending it sets the new password
//! (held to the same strength every new password is) and ends every session of the account, in
//! one transaction. The built-in account is never reset this way: only the server resets it
//! (`devagotchi hub builtin-password`). Whether an address has an account is never said: the page
//! answers the same either way (`identity::onboarding::reset`).

#[cfg(test)]
mod tests;

use super::{
    LinkPurpose, account_in, email::normalize_email, hash, identities::Proven, links::live_link, *,
};

/// How long a reset link is good.
pub const RESET_TTL_SECS: u64 = 30 * 60;

/// Who a reset reaches: the account and the address the link is mailed to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResetTarget {
    pub account: String,
    pub email: String,
}

impl Accounts {
    /// Who a reset for `login` (an email or a username) reaches: the account whose password signs
    /// in with that address or username, else the account the address signs in to with no password
    /// yet (a customer staff added, their welcome link unused: `welcome`), else the account a
    /// verified address of its reaches; `None` for nobody, a disabled account, and the built-in
    /// account.
    pub async fn reset_target(&self, login: &str) -> BridgeResult<Option<ResetTarget>> {
        let login = login.trim();
        let email = if login.contains('@') {
            normalize_email(login)
        } else {
            self.email_of_username(login).await?
        };
        let Some(email) = email else {
            return Ok(None);
        };
        let found: Option<String> = transaction!(&self.store, |connection| {
            if self
                .enter(connection, Lookup::Identity("email", &email))
                .await?
                .is_some()
            {
                let by_password: Option<String> =
                    sqlx::query_scalar("SELECT account_id FROM auth_passwords WHERE email = $1")
                        .bind(&email)
                        .fetch_optional(&mut *connection)
                        .await?;
                if by_password.is_some() {
                    return Ok(by_password);
                }
                let by_login: Option<String> = sqlx::query_scalar(
                    "SELECT account FROM auth_identities WHERE provider = 'email' AND subject = $1",
                )
                .bind(&email)
                .fetch_optional(&mut *connection)
                .await?;
                if by_login.is_some() {
                    return Ok(by_login);
                }
            }
            if self
                .enter(connection, Lookup::Email(&email))
                .await?
                .is_none()
            {
                return Ok(None);
            }
            Ok(sqlx::query_scalar(
                "SELECT account FROM auth_identities WHERE email = $1
                 ORDER BY created_at, provider, subject LIMIT 1",
            )
            .bind(&email)
            .fetch_optional(&mut *connection)
            .await?)
        })?;
        let Some(account) = found else {
            return Ok(None);
        };
        if self.is_builtin(&account).await? {
            return Ok(None);
        }
        match self.get(&account).await? {
            Some(holder) if holder.disabled_at.is_none() => {
                Ok(Some(ResetTarget { account, email }))
            }
            _ => Ok(None),
        }
    }

    /// How many reset links `account` was sent in the last hour: what holds a mailbox to a few.
    pub async fn resets_in_the_last_hour(&self, account: &str) -> BridgeResult<usize> {
        let since = now_secs().saturating_sub(3600) + RESET_TTL_SECS;
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let n: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM auth_links
                 WHERE account = $1 AND purpose = 'password_reset' AND expires_at > $2",
            )
            .bind(account)
            .bind(secs(since))
            .fetch_one(&mut *connection)
            .await?;
            Ok(n.max(0) as usize)
        })
    }

    /// A reset link for `target`, superseding its earlier one; the token is returned once.
    pub async fn issue_reset(&self, target: &ResetTarget) -> BridgeResult<String> {
        self.issue_link(LinkPurpose::PasswordReset, &target.account)
            .await
    }

    /// Spend reset link `token`: `password` becomes the password of its account, signing in with
    /// the address its password signs in with, else the address the reset was for (`email`), else
    /// the address it signs in to with no password yet, and every session of the account ends.
    /// `invalid_link` for a link used, expired, superseded or unknown; `builtin_reset` for the
    /// built-in account.
    pub async fn reset_password(
        &self,
        token: &str,
        email: Option<&str>,
        password: &str,
    ) -> BridgeResult<Account> {
        let now = now_secs();
        let account = self.check_link(LinkPurpose::PasswordReset, token).await?;
        if self.is_builtin(&account).await? {
            return Err(BridgeError::new(
                "builtin_reset",
                "the built-in account's password is reset only on the server: devagotchi hub builtin-password",
            ));
        }
        let held = transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(&account)).await?;
            let password_email: Option<String> =
                sqlx::query_scalar("SELECT email FROM auth_passwords WHERE account_id = $1")
                    .bind(&account)
                    .fetch_optional(&mut *connection)
                    .await?;
            let username: Option<String> =
                sqlx::query_scalar("SELECT username FROM auth_accounts WHERE id = $1")
                    .bind(&account)
                    .fetch_optional(&mut *connection)
                    .await?
                    .flatten();
            // The address it signs in to with no password yet: a customer staff added (`welcome`).
            let email_login: Option<String> = sqlx::query_scalar(
                "SELECT subject FROM auth_identities WHERE account = $1 AND provider = 'email'
                 ORDER BY created_at LIMIT 1",
            )
            .bind(&account)
            .fetch_optional(&mut *connection)
            .await?;
            Ok((password_email, username, email_login))
        })?;
        let (password_email, username, email_login) = held;
        let login = password_email
            .or_else(|| email.and_then(normalize_email))
            .or(email_login)
            .ok_or_else(|| {
                BridgeError::new("invalid_link", "this link is used, expired or unknown")
            })?;
        let known: Vec<&str> = [Some(login.as_str()), username.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        self.strong(password, &known)?;
        let hash_of = super::passwords::hash_of(password).await?;
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Link(&hash(token))).await?;
            let live = live_link(connection, LinkPurpose::PasswordReset, token, now).await?;
            if live.account != account {
                return Err(BridgeError::new(
                    "invalid_link",
                    "this link is used, expired or unknown",
                )
                .into());
            }
            let holder = account_in(connection, &account).await?.ok_or_else(|| {
                BridgeError::new("invalid_link", "this link is used, expired or unknown")
            })?;
            if self
                .store
                .tenant_of(connection, Lookup::Identity("email", &login))
                .await?
                .is_none()
            {
                let identity = Proven {
                    provider: "email".into(),
                    subject: login.clone(),
                    verified_email: None,
                    name: None,
                };
                super::identities::insert_identity(
                    connection,
                    &holder,
                    &identity,
                    self.counting,
                    now,
                )
                .await?;
            }
            sqlx::query(
                "INSERT INTO auth_passwords (account_id, tenant_id, email, hash, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $5)
                 ON CONFLICT (account_id) DO UPDATE SET hash = excluded.hash,
                   updated_at = excluded.updated_at",
            )
            .bind(&holder.id)
            .bind(&holder.tenant)
            .bind(&login)
            .bind(&hash_of)
            .bind(secs(now))
            .execute(&mut *connection)
            .await?;
            let spent = sqlx::query(
                "UPDATE auth_links SET used_at = $1 WHERE hash = $2 AND used_at IS NULL",
            )
            .bind(secs(now))
            .bind(hash(token))
            .execute(&mut *connection)
            .await?
            .rows_affected();
            if spent != 1 {
                return Err(BridgeError::new(
                    "invalid_link",
                    "this link is used, expired or unknown",
                )
                .into());
            }
            super::sessions::end_sessions_in(connection, &holder.id, super::sessions::Ending::All)
                .await?;
            super::tenants::record_in(
                connection,
                &holder.tenant,
                &holder.id,
                "account.password_reset",
                "by email",
                now,
            )
            .await?;
            Ok(holder)
        })
    }
}
