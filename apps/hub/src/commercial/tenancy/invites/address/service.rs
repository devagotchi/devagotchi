//! The one owner of the friendly address's decisions (POA&M 322): what the invite form is told as
//! staff type, the rules a label is held to when an invite is made, and the address given when it
//! is accepted. Its rows are `tenancy::hosts::store`'s and the invites' store's; its endpoint is
//! `http.rs`'s.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::AnyConnection;

use super::model::{AddressState, InviteAddress, InviteAddressIn, SpaceAddress, proposals};
use crate::commercial::extensions::Limit;
use crate::commercial::tenancy::hosts::HostKind;
use crate::commercial::tenancy::hosts::model::{kept_labels, username_included};
use crate::commercial::tenancy::hosts::store as hosts;
use crate::commercial::tenancy::invites::model::{InviteMake, Invited, name_of_plan};
use crate::commercial::tenancy::invites::store::Stored;
use crate::engine::store::Failed;
use crate::identity::accounts::Accounts;
use crate::identity::names::valid_label;
use crate::site::{Cap, Site};

/// Refused when an invite's friendly address cannot be given.
fn refused(why: impl Into<String>) -> BridgeError {
    BridgeError::new("invalid_address", why)
}

/// Whether a space on plan `plan` (`None`: the site's default) may hold a friendly address: ADR
/// 0027's `address.kinds` holding `username` ([`username_included`]). A site with no plans gives
/// one.
pub fn plan_includes(site: &Site, plan: Option<&str>) -> bool {
    let (plan, _) = site.plan_for(plan);
    plan.is_none_or(|plan| username_included(plan.cap("usernames")))
}

/// What `plan` gives each space when it gives no friendly address, in words.
fn random_only(site: &Site, plan: Option<&str>) -> String {
    format!(
        "The {} plan gives each space a random address only: a friendly address comes with a plan \
that includes one.",
        name_of_plan(site, plan)
    )
}

impl Accounts {
    /// The name a friendly address goes on: the first of the hub's names for spaces; `None` when
    /// this hub gives spaces no addresses of their own (one owner, or no name listed).
    pub fn address_suffix(&self) -> Option<&str> {
        self.tenancy
            .domains
            .first()
            .filter(|_| self.tenancy.multi())
            .map(String::as_str)
    }

    /// The whole address `label` makes, as the customer will use it
    /// (`https://grace-hopper.hub.example.com`, with the hub's own scheme and port); `None` when
    /// this hub gives spaces no addresses.
    pub fn invite_address_url(&self, label: &str) -> Option<String> {
        let suffix = self.address_suffix()?;
        Some(crate::commercial::tenancy::hosts::http::base_url(
            &format!("{label}.{suffix}"),
            &self.public_url,
        ))
    }

    /// Where `label` stands as a space's address now, and why, in words: its shape, a name this
    /// hub or its site keeps (or a word it does not allow), held by a space already, or free.
    async fn label_state(&self, label: &str) -> BridgeResult<(AddressState, String)> {
        if !valid_label(label) {
            return Ok((
                AddressState::Invalid,
                "An address is 3 to 63 lowercase letters, digits and hyphens, starting and ending \
with a letter or digit."
                    .into(),
            ));
        }
        let names = self
            .site()
            .names
            .reserving(kept_labels(&self.tenancy.domains));
        if let Err(kept) = names.check_username(label) {
            return Ok((AddressState::Reserved, kept.message));
        }
        let url = self.invite_address_url(label).unwrap_or_default();
        if !hosts::label_free(&self.store, label, &self.tenancy.domains).await? {
            return Ok((
                AddressState::Taken,
                format!("{url} is taken: choose another."),
            ));
        }
        Ok((
            AddressState::Free,
            format!(
                "{url} is free: their space gets it when they accept, unless it is taken first."
            ),
        ))
    }

    /// What Cloud Admin's invite form shows for `asked` as staff type (`tenancy_invite_address`):
    /// the label typed, or with none, the first label proposed from who the invite is for that is
    /// free now (else the first, said taken or kept). A plan with a random address only, or a hub
    /// that gives none, is said so, and nothing is proposed.
    pub async fn invite_address(&self, asked: &InviteAddressIn) -> BridgeResult<InviteAddress> {
        let answer = |label: String, state, message: String, proposed| InviteAddress {
            address: (!label.is_empty())
                .then(|| self.invite_address_url(&label))
                .flatten(),
            label,
            state,
            message,
            proposed,
        };
        if self.address_suffix().is_none() {
            let none = "This hub gives spaces no addresses of their own.".to_string();
            return Ok(answer(String::new(), AddressState::NotOffered, none, false));
        }
        let site = self.site();
        let plan = asked
            .plan
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty());
        if !plan_includes(&site, plan) {
            let only = random_only(&site, plan);
            return Ok(answer(String::new(), AddressState::NotInPlan, only, false));
        }
        let typed = asked.label.trim().to_ascii_lowercase();
        if !typed.is_empty() {
            let (state, message) = self.label_state(&typed).await?;
            return Ok(answer(typed, state, message, false));
        }
        let mut first = None;
        for label in proposals(&asked.name, &asked.email) {
            let (state, message) = self.label_state(&label).await?;
            if state == AddressState::Free {
                return Ok(answer(label, state, message, true));
            }
            first.get_or_insert((label, state, message));
        }
        Ok(match first {
            Some((label, state, message)) => answer(label, state, message, true),
            None => answer(
                String::new(),
                AddressState::Empty,
                "Say who it is for, or their email, and an address is proposed from it.".into(),
                true,
            ),
        })
    }

    /// The friendly address invite `make` gives its space, held to every rule now: `None` when it
    /// gives none (the space's random address alone, as before); refused `invalid_address` when
    /// this hub gives no addresses, the invite may be used more than once, its plan gives a random
    /// address only, or the label is not one, is kept, or is taken.
    pub async fn invite_address_checked(&self, make: &InviteMake) -> BridgeResult<Option<String>> {
        let Some(label) = make
            .address
            .as_deref()
            .map(|label| label.trim().to_ascii_lowercase())
            .filter(|label| !label.is_empty())
        else {
            return Ok(None);
        };
        if self.address_suffix().is_none() {
            return Err(refused("this hub gives spaces no addresses of their own"));
        }
        if make.uses != Some(1) {
            return Err(refused(
                "a friendly address is one space's: only an invite used once carries one",
            ));
        }
        let site = self.site();
        let plan = make
            .plan
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty());
        if !plan_includes(&site, plan) {
            return Err(refused(random_only(&site, plan)));
        }
        match self.label_state(&label).await? {
            (AddressState::Free, _) => Ok(Some(label)),
            (_, why) => Err(refused(why)),
        }
    }

    /// The whole address `invite` proposes and whether its space gets it if it is accepted now
    /// (its plan includes one and nobody holds it), for the accept page: `None` when it proposes
    /// none or this hub gives no addresses.
    pub async fn invite_address_now(
        &self,
        invite: &Stored,
    ) -> BridgeResult<Option<(String, bool)>> {
        let Some(label) = invite.address.as_deref() else {
            return Ok(None);
        };
        let Some(url) = self.invite_address_url(label) else {
            return Ok(None);
        };
        let site = self.site();
        let open = plan_includes(&site, invite.plan.as_deref())
            && hosts::label_free(&self.store, label, &self.tenancy.domains).await?;
        Ok(Some((url, open)))
    }

    /// Give `tenant` (its scope set, in the transaction that makes it for `invited`, or takes
    /// `invited` into an account) the friendly address the invite proposes, beside its random
    /// one: where its plan still includes one (an edition's plans first) and nobody took it
    /// meanwhile. Else the space keeps the address it has, and why is said. On the space's chain
    /// either way (`tenant.address_given`, `tenant.address_kept`). `None` when the invite proposes
    /// none or this hub gives no addresses.
    pub(crate) async fn invited_address_in(
        &self,
        c: &mut AnyConnection,
        tenant: &str,
        invited: &Invited,
        now: u64,
    ) -> Result<Option<SpaceAddress>, Failed> {
        let Some(label) = invited.address.as_deref() else {
            return Ok(None);
        };
        let Some(proposed) = self.invite_address_url(label) else {
            return Ok(None);
        };
        let site = self.site();
        let cap = match self.edition_limit(tenant, "usernames") {
            Some(Limit::Unset) => Cap::Unset,
            Some(Limit::Unlimited) => Cap::Unlimited,
            Some(Limit::AtMost(n)) => Cap::AtMost(n),
            None => site
                .plan_for(invited.plan.as_deref())
                .0
                .map_or(Cap::Unset, |plan| plan.cap("usernames")),
        };
        let given = if username_included(cap) {
            hosts::given_username_in(c, tenant, label, &self.tenancy.domains, &site.names, now)
                .await?
        } else {
            Err(BridgeError::new("not_in_plan", "a random address only"))
        };
        let chain = crate::identity::accounts::tenants::record_in;
        let address = match given {
            Ok(host) => {
                chain(c, tenant, "hub", "tenant.address_given", &host, now).await?;
                SpaceAddress {
                    message: format!("Your space answers at {proposed}."),
                    answers: Some(proposed.clone()),
                    proposed,
                    given: true,
                }
            }
            Err(refusal) => {
                let detail = format!("{label}: {}", refusal.code);
                chain(c, tenant, "hub", "tenant.address_kept", &detail, now).await?;
                // The address it keeps: its username one when it holds one, else its random one.
                let held = hosts::hosts_in(c, tenant).await?;
                let keeps = (held.iter())
                    .find(|(_, kind)| *kind == HostKind::Username)
                    .or_else(|| held.first())
                    .map(|(host, _)| {
                        crate::commercial::tenancy::hosts::http::base_url(host, &self.public_url)
                    });
                let at = keeps.clone().unwrap_or_default();
                let message = match refusal.code.as_str() {
                    "name_taken" => format!(
                        "{proposed} was taken before you accepted: your space answers at {at}."
                    ),
                    "username_held" => format!("Your space keeps its address {at}."),
                    "not_in_plan" => format!(
                        "Your plan gives your space a random address only: it answers at {at}."
                    ),
                    _ => format!(
                        "{proposed} cannot be given ({}): your space answers at {at}.",
                        refusal.message
                    ),
                };
                SpaceAddress {
                    proposed,
                    given: false,
                    answers: keeps,
                    message,
                }
            }
        };
        Ok(Some(address))
    }
}
