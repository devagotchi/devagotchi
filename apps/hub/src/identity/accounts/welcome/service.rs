//! The decisions of a customer staff add and of their welcome link (`mod.rs`): what the person is
//! held to, the one transaction that makes them, what a live link gives, and the first password it
//! sets. The rows are `store.rs`'s; the invite's are `tenancy::invites::store`'s.

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::super::identities::{Proven, UNNAMED, insert_identity};
use super::super::links::issue_in;
use super::super::signup::model::{asked_part, display_name};
use super::super::{
    Account, Accounts, LinkPurpose, account_in, create_in, email::normalize_email, hash,
    link_token, live_link, new_account_id, tenants,
};
use super::store;
use crate::commercial::tenancy::invites::address::model::SpaceAddress;
use crate::commercial::tenancy::invites::model::InviteMake;
use crate::commercial::tenancy::invites::store::{self as invites, Stored};
use crate::engine::store::{Lookup, transaction};
use crate::engine::system::{now_secs, random};
use crate::ops::analytics::funnel;

/// What adding a customer made: their account (in their own space), the invite made and taken for
/// them, the welcome link's token (shown once) and when it ends, and what became of the friendly
/// address the invite proposed.
#[derive(Debug, Clone)]
pub struct Provisioned {
    pub account: Account,
    pub invite: Stored,
    pub token: String,
    pub expires_at: u64,
    pub address: Option<SpaceAddress>,
}

/// What a live welcome link gives: the account, the address it signs in with, its person's first
/// name, and the invite made for them (its plan, note and offers), if the account took one.
#[derive(Debug, Clone)]
pub struct Welcome {
    pub account: Account,
    pub email: String,
    pub first_name: String,
    pub invite: Option<Stored>,
}

/// A welcome sent again (Cloud Admin › a customer's page): the fresh link's token (shown once) and
/// when it ends, and the invite the account was made by, whose welcome it says again.
#[derive(Debug, Clone)]
pub struct Rewelcomed {
    pub token: String,
    pub expires_at: u64,
    pub invite: Stored,
}

fn invalid_link() -> BridgeError {
    BridgeError::new("invalid_link", "this link is used, expired or unknown")
}

fn taken_email() -> BridgeError {
    BridgeError::new(
        "email_taken",
        "that email already has an account: find it in Customers › Accounts",
    )
}

/// The address an email login is, as a sign-in proves it.
fn login(email: &str) -> Proven {
    Proven {
        provider: "email".into(),
        subject: email.to_string(),
        verified_email: None,
        name: None,
    }
}

impl Accounts {
    /// Add a customer, by staff member `by`: invite `make` (to one address, used once, its plan,
    /// grant, note, offers and friendly address, its days the welcome link's too) made and taken
    /// on behalf of the person it names, whose first and last name are these as its plan's customers
    /// are asked them (empty when not asked or optional), in one transaction
    /// (`mod.rs`). `invalid_email`, `invalid_name`, the invite's own refusals, `email_taken` when
    /// the address reaches an account already, and `sign_up_closed` while the hub takes nobody;
    /// nothing is made then.
    pub async fn provision(
        &self,
        make: &InviteMake,
        first_name: &str,
        last_name: &str,
        by: &str,
    ) -> BridgeResult<Provisioned> {
        let email = (make.email.as_deref())
            .and_then(normalize_email)
            .ok_or_else(|| BridgeError::new("invalid_email", "that is not an email address"))?;
        // Their names as the plan's customers are asked them (the one rule, POA&M 325).
        let asks = self.customer_fields(make.plan.as_deref()).await?;
        let first_name = asked_part("first", first_name, asks.first_name)?;
        let last_name = asked_part("last", last_name, asks.last_name)?;
        let id = new_account_id(random::<16>());
        let name = display_name(first_name.as_deref(), last_name.as_deref())
            .unwrap_or_else(|| UNNAMED.to_string());
        let name = self
            .check_name(&id, &name)
            .map_err(|error| BridgeError::new("invalid_name", error.message))?
            .to_string();
        if self.is_operator_identity(&login(&email)) {
            return Err(taken_email());
        }
        let now = now_secs();
        let (invite, _, kept) =
            crate::commercial::tenancy::invites::service::drawn(self, make, by, now).await?;
        let token = link_token(random::<32>());
        let tenant = tenants::new_tenant_id(random::<16>());
        let (account, address) = transaction!(&self.store, |connection| {
            let reached = self
                .enter(connection, Lookup::Identity("email", &email))
                .await?
                .is_some()
                || self
                    .enter(connection, Lookup::Email(&email))
                    .await?
                    .is_some();
            if reached {
                return Err(taken_email().into());
            }
            invites::insert_in(&self.store, connection, &invite, &kept).await?;
            let invited = invites::redeem_in(connection, &kept, now).await?;
            self.make_tenant_in(connection, &tenant, "provisioned", Some(&invited), now)
                .await?;
            crate::commercial::tenancy::access::store::keep_offers_in(
                connection, &tenant, &invited,
            )
            .await?;
            let address = self
                .invited_address_in(connection, &tenant, &invited, now)
                .await?;
            create_in(&self.store, connection, &id, &name, false, &tenant, now).await?;
            let names = (first_name.as_deref(), last_name.as_deref());
            store::named_in(connection, &id, &email, names).await?;
            let account = account_in(connection, &id)
                .await?
                .ok_or_else(|| BridgeError::new("account_store", "the account vanished"))?;
            insert_identity(connection, &account, &login(&email), self.counting, now).await?;
            let ends = invite.expires_at;
            issue_in(
                connection,
                LinkPurpose::Welcome,
                &id,
                &token,
                now,
                ends,
                false,
            )
            .await?;
            if self.counting {
                funnel::note_in(connection, &tenant, funnel::MADE, "provisioned", now).await?;
            }
            invites::note_use_in(
                &self.store,
                connection,
                &invited.id,
                &id,
                &tenant,
                &name,
                now,
            )
            .await?;
            let home = tenants::home_in(connection).await?;
            self.store.scope(connection, &home).await?;
            let detail = format!("{id}: {tenant}");
            tenants::record_in(connection, &home, by, "account.provisioned", &detail, now).await?;
            Ok((account, address))
        })?;
        self.extensions.tenant_created(&tenant, "provisioned");
        Ok(Provisioned {
            account: Account { name, ..account },
            expires_at: invite.expires_at,
            invite,
            token,
            address,
        })
    }

    /// A fresh welcome link for `account`, a customer staff added who has not chosen a password
    /// yet, live `days` days, by staff member `by`: it supersedes the unused one, so only the newest
    /// works. On the space's chain and the hub's (`tenant.welcome_sent`). Refused, nothing made:
    /// `not_added_directly` for an account staff did not add (no welcome link was ever made for
    /// it, or no invite made it), `welcome_not_needed` once it signs in with a password,
    /// `account_disabled` while it (or its space) is switched off, `unknown_account` for none.
    pub async fn welcome_again(
        &self,
        account: &str,
        days: u16,
        by: &str,
    ) -> BridgeResult<Rewelcomed> {
        let not_added = || {
            BridgeError::new(
                "not_added_directly",
                "only a customer staff added directly is sent a welcome link; anyone else signs in as they signed up",
            )
        };
        let invite = invites::taken_by(&self.store, account)
            .await?
            .ok_or_else(not_added)?;
        let token = link_token(random::<32>());
        let now = now_secs();
        let expires_at = now + u64::from(days) * 86_400;
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(account)).await?;
            let holder = account_in(connection, account).await?.ok_or_else(|| {
                BridgeError::new("unknown_account", format!("no account {account} here"))
            })?;
            if holder.disabled_at.is_some() {
                return Err(super::super::account_disabled(account).into());
            }
            if !store::welcomed_in(connection, account).await?
                || store::person_in(connection, account).await?.is_none()
            {
                return Err(not_added().into());
            }
            if store::has_password_in(connection, account).await? {
                return Err(BridgeError::new(
                    "welcome_not_needed",
                    "they chose their password already: they sign in with it, or reset it from the sign-in page",
                )
                .into());
            }
            issue_in(
                connection,
                LinkPurpose::Welcome,
                account,
                &token,
                now,
                expires_at,
                false,
            )
            .await?;
            let tenant = holder.tenant.clone();
            tenants::record_in(connection, &tenant, by, "tenant.welcome_sent", "", now).await?;
            let home = tenants::home_in(connection).await?;
            self.store.scope(connection, &home).await?;
            let detail = format!("{tenant}: {account}");
            tenants::record_in(connection, &home, by, "tenant.welcome_sent", &detail, now).await
        })?;
        Ok(Rewelcomed {
            token,
            expires_at,
            invite,
        })
    }

    /// What welcome link `token` gives while it is live: `invalid_link` when it is used, expired,
    /// superseded or unknown, its account is switched off, or it signs in with a password already.
    /// Checking does not spend it.
    pub async fn welcome(&self, token: &str) -> BridgeResult<Welcome> {
        let account = self.check_link(LinkPurpose::Welcome, token).await?;
        let (holder, person, signs_in) = transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Account(&account)).await?;
            let holder = account_in(connection, &account)
                .await?
                .ok_or_else(invalid_link)?;
            let person = store::person_in(connection, &account).await?;
            let signs_in = store::has_password_in(connection, &account).await?;
            Ok((holder, person, signs_in))
        })?;
        let Some((email, first_name)) =
            person.filter(|_| !signs_in && holder.disabled_at.is_none())
        else {
            return Err(invalid_link());
        };
        let invite = invites::taken_by(&self.store, &account).await?;
        Ok(Welcome {
            account: holder,
            email,
            first_name,
            invite,
        })
    }

    /// Spend welcome link `token`: `password` becomes the account's first password, signing in with
    /// its address, held to the rules every new password is (`password_short`, `password_weak`);
    /// on its space's chain (`account.welcomed`). `invalid_link` as [`Self::welcome`] says. The
    /// account, for the browser to be signed in as.
    pub async fn welcome_set(&self, token: &str, password: &str) -> BridgeResult<Account> {
        let welcome = self.welcome(token).await?;
        self.strong(password, &[&welcome.email])?;
        let kept = super::super::passwords::hash_of(password).await?;
        let now = now_secs();
        transaction!(&self.store, |connection| {
            self.enter(connection, Lookup::Link(&hash(token))).await?;
            let live = live_link(connection, LinkPurpose::Welcome, token, now).await?;
            if live.account != welcome.account.id {
                return Err(invalid_link().into());
            }
            let holder = account_in(connection, &live.account)
                .await?
                .ok_or_else(invalid_link)?;
            if store::has_password_in(connection, &holder.id).await? {
                return Err(invalid_link().into());
            }
            let email_login = Lookup::Identity("email", &welcome.email);
            if self
                .store
                .tenant_of(connection, email_login)
                .await?
                .is_none()
            {
                let proven = login(&welcome.email);
                insert_identity(connection, &holder, &proven, self.counting, now).await?;
            }
            store::password_in(connection, &holder, &welcome.email, &kept, now).await?;
            if store::spend_in(connection, &hash(token), now).await? != 1 {
                return Err(invalid_link().into());
            }
            let tenant = holder.tenant.clone();
            tenants::record_in(connection, &tenant, &holder.id, "account.welcomed", "", now)
                .await?;
            if self.counting {
                funnel::note_in(connection, &tenant, funnel::SECURED, "email", now).await?;
            }
            Ok(holder)
        })
    }
}
