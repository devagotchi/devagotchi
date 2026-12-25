//! The offer's seam (ADR 0006, 0020): the issuer is the one the hub already trusts for sign-in
//! (Nomen, an OpenID Connect issuer: `auth.nomen`); with none configured there is no offer. What a
//! yes would send is the account's username, email and names, never its password; the yes is
//! recorded (`store.rs`), and making the login at the issuer is the issuer's provisioning, which
//! this does not call: Nomen's activation (ADR 0006, point 3) is where it lands once Nomen offers
//! it.

use devagotchi_contracts::BridgeResult;

use super::super::model::{IssuerView, PropagationAnswer, SentField};
use crate::identity::accounts::Accounts;

/// The issuer the same login would be made at: the hub's configured Nomen, if any.
pub fn issuer(config: &crate::engine::config::HubConfig) -> Option<IssuerView> {
    config.auth.nomen().map(|nomen| IssuerView {
        url: nomen.issuer.trim_end_matches('/').to_string(),
    })
}

/// The fields a yes would send, by name.
pub const FIELDS: [&str; 4] = ["username", "email", "first_name", "last_name"];

/// The offer as `account` sees it on its Home: shown once its account is complete, while it has
/// not answered, and only when `issuer` is configured.
pub async fn propagation(
    accounts: &Accounts,
    account: &str,
    issuer: Option<IssuerView>,
) -> BridgeResult<PropagationAnswer> {
    let Some(issuer) = issuer else {
        return Ok(PropagationAnswer {
            offered: false,
            issuer: None,
            sends: Vec::new(),
            answer: None,
        });
    };
    let complete = accounts
        .missing(account)
        .await?
        .is_some_and(|missing| !missing.any());
    let builtin = accounts.is_builtin(account).await?;
    let profile = accounts.profile(account).await?;
    let answer = super::store::answer_of(accounts, account, &issuer.url).await?;
    let sends = match &profile {
        Some(profile) => [
            ("username", profile.username.clone()),
            (
                "email",
                profile.email.clone().or(profile.sign_in_email.clone()),
            ),
            ("first_name", profile.first_name.clone()),
            ("last_name", profile.last_name.clone()),
        ]
        .into_iter()
        .filter_map(|(field, value)| {
            value.map(|value| SentField {
                field: field.to_string(),
                value,
            })
        })
        .collect(),
        None => Vec::new(),
    };
    Ok(PropagationAnswer {
        offered: complete && !builtin && answer.is_none(),
        issuer: Some(issuer),
        sends,
        answer,
    })
}
