//! An account's profile (launch L12): its username, name and email, as the person sets them
//! after the claim or a sign-up (`/welcome`, `identity::profile`), or as a linked sign-in fills
//! them (`identities::link_identity`). The username is one namespace across the hub
//! (`devagotchi.username_tenant`, migration 0058) and signs in in place of the email
//! (`passwords::sign_in_password`). The address a password signs in with is changed only by its
//! own, verified flow, never here.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::Row;

use super::*;

/// The fewest and most characters a username has (migration 0058 checks the same).
pub const USERNAME_MIN: usize = 3;
pub const USERNAME_MAX: usize = 32;

/// Names nobody holds: the ones a person could take for the hub's own voice.
const RESERVED: &[&str] = &[
    "admin",
    "administrator",
    "root",
    "system",
    "support",
    "help",
    "staff",
    "operator",
    "owner",
    "devagotchi",
    "cloud",
    "api",
    "www",
    "mail",
    "email",
    "security",
    "billing",
    "status",
    "docs",
    "app",
    "hub",
    "null",
    "undefined",
    "me",
    "you",
    "account",
    "accounts",
    "login",
    "signin",
    "signup",
    "auth",
    "oauth",
    "welcome",
    "home",
    "settings",
    "abuse",
    "postmaster",
    "noreply",
];

/// `name` as a username: trimmed and lowercased, or why it is not one (`invalid_username`,
/// `username_reserved`).
pub fn check_username(name: &str) -> BridgeResult<String> {
    let Some(name) = shaped_username(name) else {
        return Err(BridgeError::new(
            "invalid_username",
            format!(
                "a username is {USERNAME_MIN} to {USERNAME_MAX} lowercase letters, digits and single dashes, starting and ending with a letter or digit"
            ),
        ));
    };
    if RESERVED.contains(&name.as_str()) {
        return Err(BridgeError::new(
            "username_reserved",
            "that name is kept for the hub itself; choose another",
        ));
    }
    Ok(name)
}

/// `name` trimmed and lowercased when it has a username's shape, reserved or not: what a sign-in
/// by username looks up (the built-in account signs in as `admin`, which nobody may take).
pub fn shaped_username(name: &str) -> Option<String> {
    let name = name.trim().to_ascii_lowercase();
    let shaped = (USERNAME_MIN..=USERNAME_MAX).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--");
    shaped.then_some(name)
}

/// An account's profile as it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub username: Option<String>,
    pub name: String,
    pub email: Option<String>,
    pub email_verified: bool,
    /// The address its password signs in with, when it has one: shown, not changed here.
    pub sign_in_email: Option<String>,
    /// Whether a Google sign-in is linked to it.
    pub google: bool,
    /// Its first and last name, and what its person attested about their age (`18_or_older`,
    /// `16_or_older`), once given (`signup`).
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub age_attested: Option<String>,
    /// How many passkeys sign it in: Home offers one while it has none (ADR 0020).
    pub passkeys: u32,
}

/// Whether a username may be taken by an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsernameState {
    Free,
    /// The account asking holds it already.
    Yours,
    Taken,
}

impl Accounts {
    /// The profile of `account`; `None` for no such account.
    pub async fn profile(&self, account: &str) -> BridgeResult<Option<Profile>> {
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let Some(row) = sqlx::query(
                "SELECT username, name, email, email_verified_at,
                        (SELECT email FROM auth_passwords WHERE account_id = $1),
                        EXISTS (SELECT 1 FROM auth_identities WHERE account = $1 AND provider = 'google'),
                        first_name, last_name, age_attested,
                        (SELECT COUNT(*) FROM auth_passkeys WHERE account = $1)
                 FROM auth_accounts WHERE id = $1",
            )
            .bind(account)
            .fetch_optional(&mut *connection)
            .await?
            else {
                return Ok(None);
            };
            Ok(Some(Profile {
                username: row.try_get(0)?,
                name: row.try_get(1)?,
                email: row.try_get(2)?,
                email_verified: row.try_get::<Option<i64>, _>(3)?.is_some(),
                sign_in_email: row.try_get(4)?,
                google: row.try_get(5)?,
                first_name: row.try_get(6)?,
                last_name: row.try_get(7)?,
                age_attested: row.try_get(8)?,
                passkeys: row.try_get::<i64, _>(9)?.clamp(0, i64::from(u32::MAX)) as u32,
            }))
        })
    }

    /// Whether `name` (already a username, [`check_username`]) may be taken by `account`.
    pub async fn username_state(&self, account: &str, name: &str) -> BridgeResult<UsernameState> {
        let holder: Option<String> = transaction!(&self.store, |connection| {
            if self
                .enter(connection, Lookup::Username(name))
                .await?
                .is_none()
            {
                return Ok(None);
            }
            Ok(
                sqlx::query_scalar("SELECT id FROM auth_accounts WHERE username = $1")
                    .bind(name)
                    .fetch_optional(&mut *connection)
                    .await?,
            )
        })?;
        Ok(match holder {
            None => UsernameState::Free,
            Some(holder) if holder == account => UsernameState::Yours,
            Some(_) => UsernameState::Taken,
        })
    }

    /// Set `account`'s username, name and, when its password does not sign in with one, its
    /// address (unverified until it is proven). `username_taken` when another account holds the
    /// name, even one that took it a moment ago.
    pub async fn set_profile(
        &self,
        account: &str,
        username: &str,
        name: &str,
        email: Option<&str>,
    ) -> BridgeResult<Profile> {
        let username = check_username(username)?;
        let name = self.check_name(account, name.trim())?.to_string();
        let email = email
            .map(str::trim)
            .filter(|email| !email.is_empty())
            .map(|email| {
                super::email::normalize_email(email)
                    .ok_or_else(|| BridgeError::new("invalid_email", "not an email address"))
            })
            .transpose()?;
        if self.username_state(account, &username).await? == UsernameState::Taken {
            return Err(taken());
        }
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let updated =
                sqlx::query("UPDATE auth_accounts SET username = $1, name = $2 WHERE id = $3")
                    .bind(&username)
                    .bind(&name)
                    .bind(account)
                    .execute(&mut *connection)
                    .await;
            match updated {
                Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
                    return Err(taken().into());
                }
                other => {
                    other?;
                }
            }
            let password: Option<String> =
                sqlx::query_scalar("SELECT email FROM auth_passwords WHERE account_id = $1")
                    .bind(account)
                    .fetch_optional(&mut *connection)
                    .await?;
            if let (None, Some(email)) = (password, email.as_deref()) {
                sqlx::query(
                    "UPDATE auth_accounts SET email = $1, email_verified_at = NULL
                     WHERE id = $2 AND (email IS NULL OR email <> $1)",
                )
                .bind(email)
                .bind(account)
                .execute(&mut *connection)
                .await?;
            }
            Ok(())
        })?;
        self.profile(account)
            .await?
            .ok_or_else(|| BridgeError::new("no_account", format!("no account {account}")))
    }

    /// The address the password of the account holding `name` signs in with, if any: a
    /// sign-in by username (`passwords::sign_in_password`).
    pub(crate) async fn email_of_username(&self, name: &str) -> BridgeResult<Option<String>> {
        let Some(name) = shaped_username(name) else {
            return Ok(None);
        };
        transaction!(&self.store, |connection| {
            if self
                .enter(connection, Lookup::Username(&name))
                .await?
                .is_none()
            {
                return Ok(None);
            }
            Ok(sqlx::query_scalar(
                "SELECT p.email FROM auth_passwords p JOIN auth_accounts a ON a.id = p.account_id
                 WHERE a.username = $1",
            )
            .bind(&name)
            .fetch_optional(&mut *connection)
            .await?)
        })
    }
}

fn taken() -> BridgeError {
    BridgeError::new("username_taken", "that username is taken; choose another")
}

#[cfg(test)]
mod tests;
