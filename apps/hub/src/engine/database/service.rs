//! The database's operations: what Cloud Admin › Settings › Database reads. The database's facts
//! come from the server's catalog (`store`) and from what the store found when it opened (its
//! extensions, its migration histories); the vault's inventory from each domain that keeps a
//! sealed secret, through that domain's own read, each secret named and never opened. The
//! mapping is pure (`answer`, `wanted`, `histories`, `sealed_*`): the tests feed it rows.

use std::time::Instant;

use devagotchi_contracts::BridgeResult;

use super::model::{
    Connections, DatabaseAnswer, Health, History, Installed, NEEDS_VECTOR, Sealed, Server,
    VaultAnswer, Wanted,
};
use super::store::{self, Facts};
use crate::engine::store::Store;
use crate::engine::store::extensions::{Applied, Extension, Missing, VECTOR};
use crate::identity::accounts::Accounts;

/// `missing` for an extension the server carries now and the database does not have yet,
/// because the server did not carry it when the hub started: the hub adds it at its next start.
pub const NEXT_START: &str = "next_start";

/// [`DATABASE_GET`](super::http::DATABASE_GET): the database as the operator reads it.
pub(crate) async fn database(store: &Store) -> BridgeResult<DatabaseAnswer> {
    let began = Instant::now();
    let facts = store::facts(store).await?;
    let answered_ms = u32::try_from(began.elapsed().as_millis()).unwrap_or(u32::MAX);
    let installed = store::installed(store).await?;
    let mut offered = Vec::with_capacity(store.extensions().len());
    for found in store.extensions() {
        offered.push(store::offered(store, found.name).await?);
    }
    Ok(answer(
        facts,
        answered_ms,
        store,
        installed,
        &offered,
        store.extensions(),
        store.histories(),
    ))
}

/// The answer from what was read: the server's `facts`, the extensions `installed` now, whether
/// the server carries each of `found` (what the store found when it opened), and the histories.
pub(crate) fn answer(
    facts: Facts,
    answered_ms: u32,
    store: &Store,
    installed: Vec<(String, String, String)>,
    offered: &[bool],
    found: &[Extension],
    applied: &[Applied],
) -> DatabaseAnswer {
    let extensions: Vec<Installed> = installed
        .into_iter()
        .map(|(name, version, schema)| Installed {
            name,
            version,
            schema,
        })
        .collect();
    let wanted = found
        .iter()
        .zip(offered)
        .map(|(found, &offered)| wanted(found, &extensions, offered))
        .collect();
    DatabaseAnswer {
        server: Server {
            version: facts.version,
            major: u32::try_from(facts.version_num / 10_000).unwrap_or(0),
            place: store.place().to_string(),
            size_bytes: u64::try_from(facts.size).unwrap_or(0),
            started_at: u64::try_from(facts.started).unwrap_or(0),
        },
        connections: Connections {
            in_use: count(facts.in_use),
            here: count(facts.here),
            limit: count(facts.most.into()),
            reserved: count(facts.reserved.into()),
        },
        health: Health {
            answered_ms,
            read_only: facts.recovery,
            tenant_rls: store.enforced(),
        },
        extensions,
        wanted,
        histories: histories(applied),
    }
}

fn count(n: i64) -> u32 {
    u32::try_from(n.max(0)).unwrap_or(u32::MAX)
}

/// A wanted extension as the database holds it now: the version it has, or why it is missing.
/// The live catalog wins over what the store found when it opened, which says only why it could
/// not be added then (`not_permitted`, `refused`, with the server's words).
pub(crate) fn wanted(found: &Extension, installed: &[Installed], offered: bool) -> Wanted {
    let now = installed
        .iter()
        .find(|extension| extension.name == found.name);
    let (version, missing, message) = match (now, offered) {
        (Some(now), true) => (Some(now.version.clone()), None, None),
        (Some(_), false) => (None, Some(Missing::NotLoadable.code()), None),
        (None, false) => (None, Some(Missing::NotOffered.code()), None),
        (None, true) => match found.missing {
            Some(why @ (Missing::NotPermitted | Missing::Refused)) => {
                (None, Some(why.code()), found.message.clone())
            }
            // Not carried when the hub started, or there then and dropped since.
            Some(Missing::NotOffered | Missing::NotLoadable) | None => {
                (None, Some(NEXT_START), None)
            }
        },
    };
    Wanted {
        name: found.name.to_string(),
        version,
        missing: missing.map(str::to_string),
        message,
        needed_by: if found.name == VECTOR {
            NEEDS_VECTOR.iter().map(|key| key.to_string()).collect()
        } else {
            Vec::new()
        },
    }
}

/// Each history, named for whose changes it records.
pub(crate) fn histories(applied: &[Applied]) -> Vec<History> {
    let hub = crate::engine::store::MIGRATIONS.table_name.as_ref();
    let boards = devagotchi_agenticff::migrations::MIGRATIONS
        .table_name
        .as_ref();
    applied
        .iter()
        .map(|history| {
            let kind = match history.history.as_str() {
                table if table == hub => "hub",
                table if table == boards => "boards",
                crate::engine::store::receipts::HISTORY => "store",
                _ => "edition",
            };
            let version = |v: i64| u32::try_from(v).unwrap_or(0);
            History {
                kind: kind.to_string(),
                table: history.history.clone(),
                applied: count(history.applied),
                newest: history.newest.map(version),
                description: history.description.clone(),
                known: history.known.map(version),
            }
        })
        .collect()
}

/// [`DATABASE_VAULT_GET`](super::http::DATABASE_VAULT_GET): every secret the service keeps
/// sealed, read through the domain that keeps it. Customers' own connection keys are kept the
/// same way in their own spaces, which staff enter only by the customer's grant (ADR 0003): only
/// the service's own space's are listed.
pub(crate) async fn vault(
    accounts: &Accounts,
    providers: Option<&crate::ops::providers::service::Providers>,
) -> BridgeResult<VaultAnswer> {
    let mut secrets = Vec::new();
    for setting in accounts.sign_in_settings().await? {
        secrets.extend(sealed_sign_in(&setting));
    }
    if let Some(clickhouse) = accounts.clickhouse_setting().await? {
        secrets.extend(sealed_clickhouse(&clickhouse));
    }
    for sink in accounts.stored_sinks().await? {
        secrets.extend(sealed_sink(&sink));
    }
    if let Some(vaultix) = accounts.stored_vaultix().await? {
        secrets.extend(sealed_vaultix(&vaultix));
    }
    let home = accounts.home_tenant().await?;
    for connection in accounts.connections(&home).await? {
        secrets.extend(sealed_connection(&home, &connection));
    }
    if let Some(providers) = providers {
        for account in providers.list().await? {
            secrets.extend(sealed_provider(&account));
        }
    }
    secrets.sort_by(|a, b| (&a.domain, &a.of, &a.what).cmp(&(&b.domain, &b.of, &b.what)));
    Ok(VaultAnswer { secrets })
}

fn sealed(domain: &str, what: &str, of: &str, table: &str, name: String) -> Sealed {
    Sealed {
        name,
        domain: domain.to_string(),
        what: what.to_string(),
        of: of.to_string(),
        table: table.to_string(),
        sealed_at: None,
        hint: None,
    }
}

/// A sign-in provider's client secret, sealed under the provider's name.
pub(crate) fn sealed_sign_in(
    setting: &crate::identity::accounts::sign_in_settings::StoredSignIn,
) -> Option<Sealed> {
    (!setting.sealed_secret.is_empty()).then(|| Sealed {
        sealed_at: Some(setting.updated_at),
        ..sealed(
            "identity",
            "sign_in_secret",
            &setting.name,
            "auth_sign_in_settings",
            setting.name.clone(),
        )
    })
}

/// The ClickHouse export's password.
pub(crate) fn sealed_clickhouse(
    clickhouse: &crate::ops::analytics_settings::StoredClickHouse,
) -> Option<Sealed> {
    (!clickhouse.sealed_password.is_empty()).then(|| Sealed {
        sealed_at: Some(clickhouse.updated_at),
        ..sealed(
            "ops",
            "clickhouse_password",
            &clickhouse.url,
            "analytics_settings",
            crate::ops::warehouse::SEALED_AS.to_string(),
        )
    })
}

/// A signal sink's token and signing secret, each where it has one; the sink keeps no time.
pub(crate) fn sealed_sink(sink: &crate::clients::notify::signal_sinks::StoredSink) -> Vec<Sealed> {
    [
        ("token", "signal_token", &sink.sealed_token),
        ("secret", "signal_secret", &sink.sealed_secret),
    ]
    .into_iter()
    .filter(|(_, _, value)| !value.is_empty())
    .map(|(part, what, _)| {
        sealed(
            "notify",
            what,
            &sink.name,
            "signal_sinks",
            crate::clients::notify::signal_sinks::sealed_as(&sink.name, part),
        )
    })
    .collect()
}

/// The hub's machine identity at Vaultix: its client secret, kept with the hub's settings.
pub(crate) fn sealed_vaultix(
    vaultix: &crate::ops::settings::store::StoredVaultix,
) -> Option<Sealed> {
    (!vaultix.sealed_secret.is_empty()).then(|| {
        sealed(
            "connections",
            "vaultix_secret",
            &vaultix.url,
            "hub_settings",
            crate::connections::vaultix::model::SEALED_AS.to_string(),
        )
    })
}

/// A key the service's own space keeps for an outside service; none when Vaultix holds it.
pub(crate) fn sealed_connection(
    tenant: &str,
    connection: &crate::connections::store::StoredConnection,
) -> Option<Sealed> {
    (!connection.sealed_key.is_empty()).then(|| Sealed {
        sealed_at: Some(connection.updated_at),
        hint: (!connection.hint.is_empty()).then(|| connection.hint.clone()),
        ..sealed(
            "connections",
            "connection_key",
            &connection.name,
            "connector_keys",
            crate::connections::Connections::sealed_as(tenant, &connection.name),
        )
    })
}

/// Each secret credential of a provider's account, with the hint it is shown by.
pub(crate) fn sealed_provider(
    account: &crate::ops::providers::model::ProviderAccountView,
) -> Vec<Sealed> {
    let of = if account.label.is_empty() {
        &account.provider_name
    } else {
        &account.label
    };
    account
        .secrets
        .iter()
        .map(|secret| Sealed {
            sealed_at: Some(account.created_at),
            hint: (!secret.hint.is_empty()).then(|| secret.hint.clone()),
            ..sealed(
                "providers",
                "provider_credential",
                &format!("{of} ({})", secret.credential),
                "providers_accounts",
                crate::ops::providers::model::seal_name(&account.id, &secret.credential),
            )
        })
        .collect()
}
