//! Making and reading one account: a new one (and the owner, one per hub), finding one (by
//! id, by the sign-in linked to it, by a verified address it has), and the checks on its id
//! and name.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::{AnyConnection, Row};

use super::{
    Account, Accounts, account_in, identities::Proven, new_account_id, owner_in, tenants,
    valid_account_id,
};
use crate::{
    engine::store::{Failed, Lookup, Store, secs, transaction},
    engine::system::now_secs,
};

impl Accounts {
    /// Make an account. There is at most one owner, and an id is never reused.
    pub async fn create(&self, id: &str, name: &str, owner: bool) -> BridgeResult<Account> {
        let name = self.check_name(id, name)?;
        let now = now_secs();
        let tenant = transaction!(&self.store, |connection| {
            let tenant = tenants::home_in(connection).await?;
            self.store.scope(connection, &tenant).await?;
            create_in(&self.store, connection, id, name, owner, &tenant, now).await?;
            Ok(tenant)
        })?;
        Ok(Account {
            id: id.to_string(),
            name: name.to_string(),
            owner,
            tenant,
            ..Account::default()
        })
    }

    /// The hub's owner, made if there is none yet. `configured` is the config's `owner`, a
    /// subject from an earlier identity provider: the owner keeps it as the account id, so
    /// every board, machine and audit row keyed by it stays theirs. Without one, a new id.
    pub async fn ensure_owner(
        &self,
        configured: Option<&str>,
        name: &str,
        random: [u8; 16],
    ) -> BridgeResult<Account> {
        if let Some(owner) = self.owner().await? {
            return match configured {
                Some(id) if id != owner.id => Err(BridgeError::new(
                    "owner_mismatch",
                    format!(
                        "this hub's owner account is {}, not the config's owner {id}",
                        owner.id
                    ),
                )),
                _ => Ok(owner),
            };
        }
        let id = configured
            .map(str::to_string)
            .unwrap_or_else(|| new_account_id(random));
        self.create(&id, name, true).await
    }

    pub async fn get(&self, id: &str) -> BridgeResult<Option<Account>> {
        transaction!(&self.store, |connection| {
            if self.enter(connection, Lookup::Account(id)).await?.is_none() {
                return Ok(None);
            }
            Ok(account_in(connection, id).await?)
        })
    }

    pub async fn owner(&self) -> BridgeResult<Option<Account>> {
        transaction!(&self.store, |connection| {
            Ok(self.owner_in(connection).await?)
        })
    }

    /// The hub's owner, inside the caller's transaction, which is scoped to the owner's
    /// tenant from here on (to nothing when there is no owner).
    pub(crate) async fn owner_in(
        &self,
        connection: &mut AnyConnection,
    ) -> Result<Option<Account>, sqlx::Error> {
        if self.enter(connection, Lookup::Owner).await?.is_none() {
            return Ok(None);
        }
        owner_in(connection).await
    }
}

pub(crate) fn account_disabled(account: &str) -> BridgeError {
    BridgeError::new("account_disabled", format!("{account} is disabled"))
}

impl Accounts {
    /// An account id and name the hub accepts; the name trimmed. The name is shown to others,
    /// so it is held to the site's word list and is never an email (`identity::names`).
    pub(super) fn check_name<'a>(&self, id: &str, name: &'a str) -> BridgeResult<&'a str> {
        if !valid_account_id(id) {
            return Err(BridgeError::new(
                "invalid_account",
                format!("{id:?} is not an account id"),
            ));
        }
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
            return Err(BridgeError::new(
                "invalid_account",
                "a name is 1 to 64 printable characters",
            ));
        }
        self.site().names.check_display(name)?;
        Ok(name)
    }
}

/// `create`, inside a transaction the caller holds, scoped to `tenant`; `name` already
/// checked. Ids and the owner are one per hub, so those checks look across tenants.
pub(super) async fn create_in(
    store: &Store,
    connection: &mut AnyConnection,
    id: &str,
    name: &str,
    owner: bool,
    tenant: &str,
    now: u64,
) -> Result<(), Failed> {
    if store
        .tenant_of(connection, Lookup::Account(id))
        .await?
        .is_some()
    {
        return Err(BridgeError::new("account_exists", format!("{id} already exists")).into());
    }
    if owner {
        let has_owner = store.tenant_of(connection, Lookup::Owner).await?.is_some();
        if has_owner {
            return Err(BridgeError::new("owner_exists", "this hub already has an owner").into());
        }
    }
    sqlx::query(
        "INSERT INTO auth_accounts (id, name, owner, created_at, tenant_id) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(name)
    .bind(i64::from(owner))
    .bind(secs(now))
    .bind(tenant)
    .execute(&mut *connection)
    .await?;
    let event = if owner {
        "account.owner_created"
    } else {
        "account.created"
    };
    tenants::record_in(connection, tenant, id, event, "", now).await?;
    Ok(())
}

/// The account a sign-in is linked to, inside the caller's transaction, which is scoped to
/// that account's tenant (to none when the sign-in is linked to nothing).
pub(super) async fn linked_account(
    accounts: &Accounts,
    connection: &mut AnyConnection,
    proven: &Proven,
) -> Result<Option<Account>, Failed> {
    if accounts
        .enter(
            connection,
            Lookup::Identity(&proven.provider, &proven.subject),
        )
        .await?
        .is_none()
    {
        return Ok(None);
    }
    let found: Option<String> =
        sqlx::query("SELECT account FROM auth_identities WHERE provider = $1 AND subject = $2")
            .bind(&proven.provider)
            .bind(&proven.subject)
            .fetch_optional(&mut *connection)
            .await?
            .map(|row| row.try_get(0))
            .transpose()?;
    match found {
        Some(id) => Ok(account_in(connection, &id).await?),
        None => Ok(None),
    }
}

/// The account a verified address already reaches, unless it is disabled: the first sign-in
/// linked with that address, else the address's own password or email link (`email:<it>`).
pub(super) async fn reached_by(
    accounts: &Accounts,
    connection: &mut AnyConnection,
    email: &str,
) -> Result<Option<Account>, Failed> {
    let mut reached = None;
    if accounts
        .enter(connection, Lookup::Email(email))
        .await?
        .is_some()
    {
        let first: Option<String> = sqlx::query(
            "SELECT account FROM auth_identities WHERE email = $1
             ORDER BY created_at, provider, subject LIMIT 1",
        )
        .bind(email)
        .fetch_optional(&mut *connection)
        .await?
        .map(|row| row.try_get(0))
        .transpose()?;
        if let Some(id) = first {
            reached = account_in(connection, &id).await?;
        }
    }
    if reached.is_none() {
        let own = Proven {
            provider: "email".into(),
            subject: email.to_string(),
            verified_email: None,
            name: None,
        };
        reached = linked_account(accounts, connection, &own).await?;
    }
    Ok(reached.filter(|account| account.disabled_at.is_none()))
}
