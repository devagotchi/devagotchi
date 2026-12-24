//! Identity: who someone is on this hub and how they prove it: accounts, sign-in (email and
//! password, email links, Google, GitHub, OpenID Connect, Sign in with Shippin through Nomen,
//! passkeys), browser sessions, the OAuth server AI apps sign in with, API keys, and what
//! every request is checked against (structure-cleanup S4, `.ai/engine/patterns/layout.md`).
//!
//! # Owns
//!
//! In the hub's Postgres, every `auth_` and `oauth_` table: `auth_accounts`,
//! `auth_account_starts`, `auth_identities`, `auth_passwords`, `auth_passkeys`,
//! `auth_sessions`, `auth_web_sessions`, `auth_links`, `auth_email_links`, `auth_email_sends`,
//! `auth_claim_codes`, `auth_api_keys`, `auth_preferences`, `auth_sign_in_settings` and
//! `auth_nomen_sign_ins` (`accounts`, `nomen`, `preferences`); `oauth_clients`,
//! `oauth_codes`, `oauth_devices`, `oauth_tokens` (`accounts::oauth`). The settings key that
//! seals secrets at rest is in the state directory (`sealed`).
//!
//! # Serves
//!
//! - Every request's subject: bearer tokens, API keys and sessions checked (`auth`); a
//!   provider's ID token and an issuer's keys checked as OpenID Connect asks (`id_token`).
//! - Sign-in and the account: `/auth/login`, `/account`, `/signed-out`, `/owner`, `/passkey/*`,
//!   `/device` (the device grant), the providers' callbacks (`crate::identity::web::sign_in`,
//!   `crate::identity::web::passkeys`, `crate::identity::web::device`); the claim and sign-up's
//!   typed API, whose pages are the UI's (`/claim`, `/signup`; `crate::identity::onboarding`).
//! - The OAuth 2.1 server for AI apps: `/oauth/*`, `/.well-known/oauth-*` (`accounts::oauth`).
//! - What a connected AI app may do: the five checkable scopes, the one row each hub tool has
//!   in them, and their words (`model`); asking, narrowing and checking them (`service`),
//!   held by `crate::mcp` on `tools/list` and every call.
//! - Moving a guest account (made when an AI connected) into its person's real account:
//!   what it holds, the decisions and the one transaction (`accounts::merge`, through
//!   `service::move_guest`), offered when a guest's browser proves a sign-in of another
//!   account (`web::move_guest`).
//! - The typed API (`http`, `.ai/engine/patterns/api.md`): `GET /api/v1/identity/consent` (the
//!   approval screen's, `consent`), `GET` and `POST /api/v1/identity/move-guest`, and the
//!   connected apps (`apps`): `GET /api/v1/identity/apps`, `POST .../apps/scopes` and
//!   `POST .../apps/end`.
//! - `devagotchi hub owner` and `devagotchi hub connect-nomen` (`crate::lib`).
//!
//! # Settings
//!
//! - Sign-in providers: `/admin` → Sign-in (`accounts::sign_in_settings`); `auth.*` in the
//!   hub's config (mode, email, Nomen, tokens).
//! - `settings.key` (sealed secrets): the state directory, deploy-time.
//!
//! # Depends on
//!
//! `crate::store`, `crate::tenancy` (admission and plans on a hosted hub), `crate::site` (the
//! words), `crate::notify::mail` (sign-in links), `crate::ops` (milestones), `crate::config`.

pub mod accounts;
pub mod answer;
pub mod apps;
pub mod auth;
pub(crate) mod bearer;
pub(crate) mod cli;
pub mod connect;
pub mod consent;
pub(crate) mod http;
pub(crate) mod id_token;
pub mod model;
pub mod names;
pub mod nomen;
pub mod onboarding;
pub mod preferences;
pub mod profile;
pub mod sealed;
pub mod security;
pub(crate) mod service;
pub(crate) mod web;

/// What the rest of the hub names most: who is calling, the sealer of secrets at rest, and
/// each person's preferences.
pub use auth::Subject;
pub use preferences::PreferenceStore;
pub use sealed::Sealer;

/// The accounts of a hub whose state is in `state_dir`: in the Postgres `storage` names (see
/// `store/mod.rs`: the environment's URL, else the config's).
pub(crate) async fn accounts_at(
    state_dir: &std::path::Path,
    config: &crate::config::HubConfig,
) -> devagotchi_contracts::BridgeResult<accounts::Accounts> {
    crate::config::prepare_state_dir(state_dir)?;
    let url = crate::store::postgres_url(config.storage_url())?;
    let schema = crate::store::schema_for(config.storage_schema());
    let store = crate::store::open_in(&url, schema.as_deref()).await?;
    configured_accounts(store, config).await
}

pub(crate) async fn configured_accounts(
    store: crate::store::Store,
    config: &crate::config::HubConfig,
) -> devagotchi_contracts::BridgeResult<accounts::Accounts> {
    // A hosted hub on Postgres keeps its tenants apart in the database as well: its queries
    // run as a role row-level security holds, or it does not start.
    if config.hosting().requires_row_security() && !store.enforced() {
        return Err(devagotchi_contracts::BridgeError::new(
            "account_store",
            "a hosted hub (tenancy.mode multi) on Postgres runs its queries as the role devagotchi_hub, held to row-level security, and its login role cannot switch to that role; see engine/hub/README.md, \"The store\"",
        ));
    }
    let accounts = accounts::Accounts::open(store)
        .await?
        .with_tokens(config.token_config())
        .with_tenancy(config.tenancy.clone(), config.operators.clone())
        .with_live(config.live_handle())
        .with_flags(config.flags().clone())
        .with_site(config.site_cell(), &config.public_url)
        .with_analytics(config.hosting().counts_for_operator())
        .with_extensions(config.extensions.clone());
    // A hosted hub that lists suffixes gives every tenant without an address a random name:
    // those made before it listed them, and its home tenant (tenant addresses, C12).
    if config.hosting().is_hosted() {
        let domains = &config.tenancy.domains;
        let named = crate::tenancy::hosts::store::assign_missing(
            &accounts.store,
            domains,
            &config.site().names,
            crate::machines::now_secs(),
        )
        .await?;
        if named > 0 {
            tracing::info!(target: "hub", announce = true, "devagotchi hub: gave {named} tenants an address on {domains:?}");
        }
        // The owner's own space at their username's address, for a master account made before
        // the hub listed suffixes (`make_master` gives it at once since).
        if let Some(owner) = accounts.owner().await?
            && owner.tenant == accounts.home_tenant().await?
            && let Some(username) = accounts
                .profile(&owner.id)
                .await?
                .and_then(|profile| profile.username)
            && let Some(host) = crate::tenancy::hosts::store::assign_owner(
                &accounts.store,
                &owner.tenant,
                &username,
                domains,
                &config.site().names,
                crate::machines::now_secs(),
            )
            .await?
        {
            tracing::info!(target: "hub", announce = true, "devagotchi hub: the owner's own space answers at {host}");
        }
    }
    Ok(accounts)
}

#[cfg(test)]
mod tests;
