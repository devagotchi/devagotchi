//! Making a person's account with what its kind of account says (ADR 0020; POA&M 87, 325): the
//! master account the claim leads to ([`Accounts::make_master`]), a stranger's sign-up on a hosted
//! hub, with an invite or by the sign-up rule ([`Accounts::sign_up_person`]), and the profile gate
//! an older account passes at its next sign-in ([`Accounts::missing`], [`Accounts::complete`]). The
//! rules are `model.rs`'s: a username and an email, both signing in with the password; a first and a
//! last name; a customer's age attestation, never a date of birth (the owner is asked none). Which
//! of them each kind of account is asked, required or optional, is the operator's
//! (`identity::profile::fields`): every path here reads that one rule.

pub mod model;
#[cfg(test)]
mod tests;

use self::model::{
    ADULT_AGE, AgeBand, Attestation, FREE_AGE, Missing, Person, asked_age, asked_part, display_name,
};
use super::{identities::Proven, *};
use crate::commercial::tenancy::invites::address::model::SpaceAddress;
use crate::identity::profile::fields::model::{AccountKind, FieldAsks};
use crate::ops::analytics::funnel;

/// A person's fields, checked, and their password hashed.
struct Checked {
    username: String,
    email: String,
    /// Their names, when asked and given.
    first_name: Option<String>,
    last_name: Option<String>,
    name: String,
    hash: String,
    /// A customer's age attestation, when asked and given; none for the hub's owner.
    attestation: Option<Attestation>,
}

fn taken_email() -> BridgeError {
    BridgeError::new(
        "email_taken",
        "that email already has an account; sign in instead",
    )
}

fn taken_username() -> BridgeError {
    BridgeError::new("username_taken", "that username is taken; choose another")
}

/// Whether `error` is Postgres' unique violation: a name or address taken a moment ago.
fn unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(e) if e.code().as_deref() == Some("23505"))
}

impl Accounts {
    /// A new password as the claim, sign-up and master-account pages take it: [`Self::checked`]'s
    /// floor, then [`super::passwords::model::strength`]'s refusals (`password_weak`), with what the hub knows of
    /// the person (`known`: their username, their email) kept out of it.
    pub(super) fn strong(&self, password: &str, known: &[&str]) -> BridgeResult<()> {
        self.checked(password)?;
        let min = self.password_min_length() as usize;
        match super::passwords::model::strength(password, min, known).refused {
            None => Ok(()),
            Some(why) => Err(BridgeError::new("password_weak", why)),
        }
    }

    /// `person` held to every rule and to what `asks` asks of their kind of account, the age to
    /// `threshold`, for account `id`: nothing is written, and the first rule it breaks says why. A
    /// field not asked is dropped; one asked as optional may be empty. With no name given, the
    /// account is shown by its username.
    async fn checked_person(
        &self,
        id: &str,
        person: &Person,
        asks: &FieldAsks,
        threshold: u8,
    ) -> BridgeResult<Checked> {
        let username = super::profile::check_username(&person.username)?;
        let email = super::email::normalize_email(&person.email)
            .ok_or_else(|| BridgeError::new("invalid_email", "that is not an email address"))?;
        let first_name = asked_part("first", &person.first_name, asks.first_name)?;
        let last_name = asked_part("last", &person.last_name, asks.last_name)?;
        let name = display_name(first_name.as_deref(), last_name.as_deref())
            .unwrap_or_else(|| username.clone());
        let name = self
            .check_name(id, &name)
            .map_err(|error| BridgeError::new("invalid_name", error.message))?
            .to_string();
        let attestation = asked_age(person.age, threshold, asks.age)?;
        self.strong(&person.password, &[&username, &email])?;
        let hash = super::passwords::hash_of(&person.password).await?;
        Ok(Checked {
            username,
            email,
            first_name,
            last_name,
            name,
            hash,
            attestation,
        })
    }

    /// Write `checked` onto account `id` of `tenant`: its username, address, names and attestation,
    /// its password login under that address, inside the caller's transaction scoped to `tenant`.
    async fn fill_in(
        &self,
        connection: &mut AnyConnection,
        account: &Account,
        checked: &Checked,
        now: u64,
    ) -> Result<(), Failed> {
        let updated = sqlx::query(
            "UPDATE auth_accounts SET username = $1, name = $2, email = $3, email_verified_at = NULL,
               first_name = $4, last_name = $5, age_attested = $6, age_threshold = $7,
               age_attested_at = $8
             WHERE id = $9",
        )
        .bind(&checked.username)
        .bind(&checked.name)
        .bind(&checked.email)
        .bind(&checked.first_name)
        .bind(&checked.last_name)
        .bind(checked.attestation.as_ref().map(|kept| kept.attested))
        .bind(checked.attestation.as_ref().map(|kept| i16::from(kept.threshold)))
        .bind(checked.attestation.as_ref().map(|_| secs(now)))
        .bind(&account.id)
        .execute(&mut *connection)
        .await;
        match updated {
            Err(error) if unique_violation(&error) => return Err(taken_username().into()),
            other => other?,
        };
        let login = Proven {
            provider: "email".into(),
            subject: checked.email.clone(),
            verified_email: None,
            name: None,
        };
        super::identities::insert_identity(connection, account, &login, self.counting, now).await?;
        sqlx::query(
            "INSERT INTO auth_passwords (account_id, tenant_id, email, hash, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $5)",
        )
        .bind(&account.id)
        .bind(&account.tenant)
        .bind(&checked.email)
        .bind(&checked.hash)
        .bind(secs(now))
        .execute(&mut *connection)
        .await?;
        Ok(())
    }

    /// Refuse `checked` when its address or username already reaches another account, inside the
    /// caller's transaction (which this leaves unscoped).
    async fn free_in(
        &self,
        connection: &mut AnyConnection,
        checked: &Checked,
    ) -> Result<(), Failed> {
        if self
            .enter(connection, Lookup::Identity("email", &checked.email))
            .await?
            .is_some()
            || self
                .enter(connection, Lookup::Email(&checked.email))
                .await?
                .is_some()
        {
            return Err(taken_email().into());
        }
        if self
            .enter(connection, Lookup::Username(&checked.username))
            .await?
            .is_some()
        {
            return Err(taken_username().into());
        }
        Ok(())
    }

    /// The person's own master account, made on the claim page while the browser is signed in as
    /// the built-in account: the hub's owner, in its home tenant, staff and not a customer, so it is
    /// asked what staff are (never an age) and given no customer address (ADR 0020, amended 2026-12-25: a space of their
    /// own as a customer comes from an invite they send themselves). An owner the server made with
    /// no sign-in yet (`devagotchi hub owner`, its link unused) is filled in; `owner_exists` when
    /// the hub has its master account already.
    pub async fn make_master(&self, person: &Person) -> BridgeResult<Account> {
        let now = now_secs();
        let id = new_account_id(random::<16>());
        let asks = self.fields_for(AccountKind::Staff, None).await?;
        let checked = self.checked_person(&id, person, &asks, ADULT_AGE).await?;
        let made = transaction!(&self.store, |connection| {
            self.free_in(connection, &checked).await?;
            let home = super::tenants::home_in(connection).await?;
            let found = self.owner_in(connection).await?;
            // `owner_in` scopes to the owner's tenant, or to none when there is no owner yet.
            self.store.scope(connection, &home).await?;
            let owner = match found {
                Some(owner) => {
                    let signs_in = sqlx::query(
                        "SELECT 1 FROM auth_identities WHERE account = $1
                         UNION ALL SELECT 1 FROM auth_passkeys WHERE account = $1 LIMIT 1",
                    )
                    .bind(&owner.id)
                    .fetch_optional(&mut *connection)
                    .await?
                    .is_some();
                    if signs_in {
                        return Err(BridgeError::new(
                            "owner_exists",
                            "this hub has its master account already: sign in with it",
                        )
                        .into());
                    }
                    owner
                }
                None => {
                    create_in(
                        &self.store,
                        connection,
                        &id,
                        &checked.name,
                        true,
                        &home,
                        now,
                    )
                    .await?;
                    account_in(connection, &id)
                        .await?
                        .ok_or_else(|| BridgeError::new("account_store", "the owner vanished"))?
                }
            };
            self.fill_in(connection, &owner, &checked, now).await?;
            super::tenants::record_in(
                connection,
                &home,
                &owner.id,
                "account.master_made",
                &checked.username,
                now,
            )
            .await?;
            Ok(Account {
                name: checked.name.clone(),
                ..owner
            })
        })?;
        Ok(made)
    }

    /// The age a sign-up to `plan` asks for (`None`: the site's default plan): 16 on a free plan,
    /// 18 on any other.
    pub fn age_for_plan(&self, plan: Option<&str>) -> u8 {
        let site = self.site();
        let plan = match plan {
            Some(id) => site.info.plans.iter().find(|plan| plan.id == id),
            None => site.default_plan(),
        };
        if plan.is_some_and(|plan| plan.free) {
            FREE_AGE
        } else {
            ADULT_AGE
        }
    }

    /// A stranger's account on a hosted hub, with a tenant of its own, signed in by its username
    /// or its email and its password. With `invite` (a code, typed or from its link), in at once
    /// on what the invite gives, whatever the sign-up rule; without one, as the rule is now
    /// (`sign_up_closed` while it is closed). The age is held to the plan the person gets. The
    /// account, and what became of the friendly address its invite proposed (POA&M 322), given to
    /// its space in the same transaction where it may hold it.
    pub async fn sign_up_person(
        &self,
        person: &Person,
        invite: Option<&str>,
    ) -> BridgeResult<(Account, Option<SpaceAddress>)> {
        if !self.admission().takes_sign_ups() {
            return Err(BridgeError::new(
                "sign_up_closed",
                "this hub has one owner: ask them to add you",
            ));
        }
        let now = now_secs();
        let invite = match invite.map(str::trim).filter(|code| !code.is_empty()) {
            Some(code) => Some(
                crate::commercial::tenancy::invites::service::kept(code).ok_or_else(|| {
                    BridgeError::new("invite_invalid", "that is not an invite code")
                })?,
            ),
            None => None,
        };
        // The plan the person gets decides the age they attest to.
        let plan = match &invite {
            Some(hash) => crate::commercial::tenancy::invites::store::find(&self.store, hash)
                .await?
                .and_then(|invite| invite.plan),
            None => None,
        };
        let id = new_account_id(random::<16>());
        let asks = self.customer_fields(plan.as_deref()).await?;
        let threshold = self.age_for_plan(plan.as_deref());
        let checked = self.checked_person(&id, person, &asks, threshold).await?;
        let login = Proven {
            provider: "email".into(),
            subject: checked.email.clone(),
            verified_email: None,
            name: None,
        };
        if self.is_operator_identity(&login) {
            return Err(taken_email());
        }
        let tenant = tenants::new_tenant_id(random::<16>());
        let made = transaction!(&self.store, |connection| {
            self.free_in(connection, &checked).await?;
            let invited = match &invite {
                Some(hash) => Some(
                    crate::commercial::tenancy::invites::store::redeem_in(connection, hash, now)
                        .await?,
                ),
                None => None,
            };
            // An invite sent to one person is theirs alone (POA&M 316).
            if let Some(email) = invited.as_ref().and_then(|invited| invited.email.as_ref())
                && *email != checked.email
            {
                return Err(crate::commercial::tenancy::invites::model::for_another().into());
            }
            self.make_tenant_in(connection, &tenant, "sign-up", invited.as_ref(), now)
                .await?;
            let mut address = None;
            if let Some(invited) = &invited {
                crate::commercial::tenancy::access::store::keep_offers_in(
                    connection, &tenant, invited,
                )
                .await?;
                address = self
                    .invited_address_in(connection, &tenant, invited, now)
                    .await?;
            }
            create_in(
                &self.store,
                connection,
                &id,
                &checked.name,
                false,
                &tenant,
                now,
            )
            .await?;
            let account = account_in(connection, &id)
                .await?
                .ok_or_else(|| BridgeError::new("account_store", "the account vanished"))?;
            self.fill_in(connection, &account, &checked, now).await?;
            if self.counting {
                funnel::note_in(connection, &tenant, funnel::MADE, "sign-up", now).await?;
                funnel::note_in(connection, &tenant, funnel::SECURED, "email", now).await?;
            }
            if let Some(invited) = &invited {
                crate::commercial::tenancy::invites::store::note_use_in(
                    &self.store,
                    connection,
                    &invited.id,
                    &id,
                    &tenant,
                    &checked.username,
                    now,
                )
                .await?;
            }
            let account = Account {
                name: checked.name.clone(),
                ..account
            };
            Ok((account, address))
        })?;
        self.extensions.tenant_created(&tenant, "sign-up");
        Ok(made)
    }

    /// The age `account` attests to at its profile gate: 18 for the hub's owner, its staff and the
    /// home tenant's people; on a customer's tenant, its plan's.
    pub async fn age_for_account(&self, account: &Account) -> BridgeResult<u8> {
        Ok(self.profile_kind(account).await?.age)
    }

    /// What `account` still lacks of what its kind of account is required to say
    /// ([`Self::fields_of_account`]): nothing for the built-in account or one nobody has secured
    /// yet (an AI's guest), nothing a field asked as optional or not asked, so no age for the
    /// hub's owner and staff; `None` for no such account.
    pub async fn missing(&self, account: &str) -> BridgeResult<Option<Missing>> {
        let found = transaction!(&self.store, |connection| {
            if self
                .enter(connection, Lookup::Account(account))
                .await?
                .is_none()
            {
                return Ok(None);
            }
            let Some(row) = sqlx::query(
                "SELECT builtin, provisional, username IS NULL,
                   email IS NULL AND NOT EXISTS (SELECT 1 FROM auth_passwords WHERE account_id = $1),
                   first_name IS NULL, last_name IS NULL, age_attested IS NULL
                 FROM auth_accounts WHERE id = $1",
            )
            .bind(account)
            .fetch_optional(&mut *connection)
            .await?
            else {
                return Ok(None);
            };
            if row.try_get::<bool, _>(0)? || row.try_get::<i64, _>(1)? == 1 {
                return Ok(Some(None));
            }
            let lacks: [bool; 5] = [
                row.try_get(2)?,
                row.try_get(3)?,
                row.try_get(4)?,
                row.try_get(5)?,
                row.try_get(6)?,
            ];
            Ok(Some(Some(lacks)))
        })?;
        let lacks = match found {
            None => return Ok(None),
            Some(None) | Some(Some([false, false, false, false, false])) => {
                return Ok(Some(Missing::default()));
            }
            Some(Some(lacks)) => lacks,
        };
        let [username, email, first, last, age] = lacks;
        let Some(holder) = self.get(account).await? else {
            return Ok(None);
        };
        let asks = self.fields_of_account(&holder).await?;
        Ok(Some(Missing {
            username: username && asks.username.required(),
            email: email && asks.email.required(),
            names: first && asks.first_name.required() || last && asks.last_name.required(),
            age: age && asks.age.required(),
        }))
    }

    /// The profile gate's second half: `account`'s first and last name and its age attestation, as
    /// its kind of account asks them ([`Self::fields_of_account`]): a required one must be given, an
    /// optional one may be empty (and is then kept as none), one not asked is left as it is. The age
    /// is held to [`Self::age_for_account`] (`too_young` otherwise, and nothing is saved). The name
    /// it is shown by, from the names given; `None` when none was. Its username and email are
    /// `profile::set_profile`'s.
    pub async fn complete(
        &self,
        account: &Account,
        first_name: &str,
        last_name: &str,
        age: impl Into<Option<AgeBand>>,
    ) -> BridgeResult<Option<String>> {
        let kind = self.profile_kind(account).await?;
        let asks = self.fields_for(kind.kind, kind.plan.as_deref()).await?;
        let first = asked_part("first", first_name, asks.first_name)?;
        let last = asked_part("last", last_name, asks.last_name)?;
        let name = match display_name(first.as_deref(), last.as_deref()) {
            Some(name) => Some(
                self.check_name(&account.id, &name)
                    .map_err(|error| BridgeError::new("invalid_name", error.message))?
                    .to_string(),
            ),
            None => None,
        };
        let attestation = asked_age(age.into(), kind.age, asks.age)?;
        let now = now_secs();
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(&account.id)).await?;
            // Each field the form asked is kept as given; one it did not ask is left as it is.
            sqlx::query(
                "UPDATE auth_accounts SET
                   first_name = CASE WHEN $1 THEN $2 ELSE first_name END,
                   last_name = CASE WHEN $3 THEN $4 ELSE last_name END,
                   name = COALESCE($5, name),
                   age_attested = COALESCE($6, age_attested),
                   age_threshold = COALESCE($7, age_threshold),
                   age_attested_at = COALESCE($8, age_attested_at)
                 WHERE id = $9",
            )
            .bind(asks.first_name.asked())
            .bind(&first)
            .bind(asks.last_name.asked())
            .bind(&last)
            .bind(&name)
            .bind(attestation.as_ref().map(|kept| kept.attested))
            .bind(attestation.as_ref().map(|kept| i16::from(kept.threshold)))
            .bind(attestation.as_ref().map(|_| secs(now)))
            .bind(&account.id)
            .execute(&mut *connection)
            .await?;
            Ok(())
        })?;
        Ok(name)
    }
}
