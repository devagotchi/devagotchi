//! `tenancy_hosts` (migration 0053): a host's tenant, a tenant's hosts, the random name a new
//! tenant gets, the username a tenant takes, and the friendly address an invite gives its space.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sqlx::{AnyConnection, Row};

use super::model::{HostKind, kept_labels, resource_host};
use crate::identity::names::{NamesFile, valid_label};
use crate::store::{Failed, Lookup, Store, secs, transaction};

/// How many random names a new tenant tries before its creation fails: with 368,640 names, a
/// clash eight times running means the namespace is nearly full.
const PICKS: usize = 8;

/// The tenant that holds `host`, if any.
pub async fn tenant_of(store: &Store, host: &str) -> BridgeResult<Option<String>> {
    transaction!(store, |c| {
        Ok(store.tenant_of(c, Lookup::Host(host)).await?)
    })
}

/// Whether `host` is a live tenant's address: a space holds it and is not disabled. What the
/// edge's certificate check asks for a name under one of the suffixes, where wildcard DNS sends
/// every name (`crate::tenancy::address::web::tls::tls_ask`). Across tenants, through
/// `devagotchi.host_tenant`; `tenancy_tenants` is outside row-level security.
pub async fn live_address(store: &Store, host: &str) -> BridgeResult<bool> {
    transaction!(store, |c| {
        Ok(sqlx::query_scalar::<_, i32>(
            "SELECT 1 FROM tenancy_tenants
             WHERE id = devagotchi.host_tenant($1) AND disabled_at IS NULL",
        )
        .bind(host)
        .fetch_optional(&mut *c)
        .await?
        .is_some())
    })
}

/// The hosts `tenant` holds, oldest first.
pub async fn hosts_of(store: &Store, tenant: &str) -> BridgeResult<Vec<(String, HostKind)>> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        Ok(hosts_in(c, tenant).await?)
    })
}

/// `hosts_of`, inside a transaction scoped to `tenant`.
pub async fn hosts_in(
    c: &mut AnyConnection,
    tenant: &str,
) -> Result<Vec<(String, HostKind)>, sqlx::Error> {
    sqlx::query(
        "SELECT host, kind FROM tenancy_hosts WHERE tenant_id = $1 ORDER BY created_at, host",
    )
    .bind(tenant)
    .fetch_all(&mut *c)
    .await?
    .iter()
    .map(|row| {
        let kind: String = row.try_get(1)?;
        Ok((row.try_get(0)?, HostKind::parse(&kind)))
    })
    .collect()
}

/// Give `tenant`, being made in this transaction (its scope set), a friendly random name on one
/// of `domains`: a label nobody holds on any suffix, holding no word the site blocks. `None`
/// when the hub lists no suffix.
pub async fn assign_random_in(
    c: &mut AnyConnection,
    tenant: &str,
    domains: &[String],
    names: &NamesFile,
    now: u64,
) -> Result<Option<String>, Failed> {
    if domains.is_empty() {
        return Ok(None);
    }
    for _ in 0..PICKS {
        let random = crate::machines::random::<4>();
        let label = crate::identity::names::random_name([random[0], random[1], random[2]]);
        if !names.clean(&label) {
            continue;
        }
        let suffix = &domains[usize::from(random[3]) % domains.len()];
        let host = format!("{label}.{suffix}");
        // A label held on any suffix, or the host itself, is a clash: pick again.
        let made = sqlx::query(
            "INSERT INTO tenancy_hosts (host, tenant_id, kind, label, suffix, created_at)
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT DO NOTHING",
        )
        .bind(&host)
        .bind(tenant)
        .bind(HostKind::Random.as_str())
        .bind(&label)
        .bind(suffix)
        .bind(secs(now))
        .execute(&mut *c)
        .await?
        .rows_affected();
        if made == 1 {
            return Ok(Some(host));
        }
    }
    Err(BridgeError::new(
        "names_exhausted",
        "no free random name was found for a new tenant; try again",
    )
    .into())
}

/// Give every tenant without an address a random name: tenants made before the hub listed
/// suffixes, and its home tenant. Runs when the store opens; returns how many were named.
pub async fn assign_missing(
    store: &Store,
    domains: &[String],
    names: &NamesFile,
    now: u64,
) -> BridgeResult<usize> {
    if domains.is_empty() {
        return Ok(0);
    }
    // `tenancy_tenants` is the hub's list of tenants, outside row-level security.
    let tenants: Vec<String> = transaction!(store, |c| {
        Ok(sqlx::query_scalar(
            "SELECT id FROM tenancy_tenants WHERE disabled_at IS NULL ORDER BY created_at, id",
        )
        .fetch_all(&mut *c)
        .await?)
    })?;
    let mut named = 0;
    for tenant in tenants {
        let made = transaction!(store, |c| {
            store.scope(c, &tenant).await?;
            let held: i64 =
                sqlx::query_scalar("SELECT count(*) FROM tenancy_hosts WHERE tenant_id = $1")
                    .bind(&tenant)
                    .fetch_one(&mut *c)
                    .await?;
            if held > 0 {
                return Ok(false);
            }
            Ok(assign_random_in(c, &tenant, domains, names, now)
                .await?
                .is_some())
        })?;
        named += usize::from(made);
    }
    Ok(named)
}

/// The owner's own space (`home`) takes the owner's `username` as its address, when it holds no
/// username yet ([`owner_address_in`]): at the store's opening, for a hub whose master account
/// was made before it listed suffixes.
pub async fn assign_owner(
    store: &Store,
    home: &str,
    username: &str,
    domains: &[String],
    names: &NamesFile,
    now: u64,
) -> BridgeResult<Option<String>> {
    if domains.is_empty() {
        return Ok(None);
    }
    transaction!(store, |c| {
        store.scope(c, home).await?;
        owner_address_in(c, home, username, domains, names, now).await
    })
}

/// `tenant` takes `label` as its username on `suffix` (one of `domains`), and its address
/// `<label>.<suffix>` routes to it beside its random name. A label is one namespace across
/// every suffix, so a name taken on one is taken on all (`name_taken`). A tenant holds one
/// username; giving one up (and its forwarding) is later work. Whether the tenant's plan
/// allows one is the caller's (`Hub::take_username`).
pub async fn take_username(
    store: &Store,
    tenant: &str,
    label: &str,
    suffix: &str,
    domains: &[String],
    names: &NamesFile,
    now: u64,
) -> BridgeResult<String> {
    transaction!(store, |c| {
        store.scope(c, tenant).await?;
        Ok(take_username_in(c, tenant, label, suffix, domains, names, now).await?)
    })
}

/// [`take_username`], inside a transaction scoped to `tenant`: refused before anything is written
/// when the label is no username here (its shape, a suffix this hub does not give, a name the site
/// or the hub keeps, a blocked word), the tenant holds one already, or another holds the label.
pub async fn take_username_in(
    c: &mut AnyConnection,
    tenant: &str,
    label: &str,
    suffix: &str,
    domains: &[String],
    names: &NamesFile,
    now: u64,
) -> Result<String, Failed> {
    let label = label.trim().to_ascii_lowercase();
    if !valid_label(&label) {
        return Err(BridgeError::new(
            "invalid_name",
            "a username is 3 to 63 lowercase letters, digits and hyphens, starting and ending with a letter or digit",
        )
        .into());
    }
    if !domains.iter().any(|domain| domain == suffix) {
        return Err(BridgeError::new(
            "invalid_name",
            format!("{suffix:?} is not an address this hub gives names on"),
        )
        .into());
    }
    names
        .reserving(kept_labels(domains))
        .check_username(&label)?;
    let host = format!("{label}.{suffix}");
    username_free_in(c, tenant).await?;
    let made = sqlx::query(
        "INSERT INTO tenancy_hosts (host, tenant_id, kind, label, suffix, created_at)
         VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT DO NOTHING",
    )
    .bind(&host)
    .bind(tenant)
    .bind(HostKind::Username.as_str())
    .bind(&label)
    .bind(suffix)
    .bind(secs(now))
    .execute(&mut *c)
    .await?
    .rows_affected();
    if made == 0 {
        // One username a tenant (migration 0054): a second taken at the same moment
        // conflicts too, and is said as what it is.
        username_free_in(c, tenant).await?;
        return Err(
            BridgeError::new("name_taken", format!("{label:?} is taken; choose another")).into(),
        );
    }
    Ok(host)
}

/// The hub's owner's own space (its home tenant, scope set) takes the owner's username as its
/// address on the first suffix, beside its random name, when it holds none yet: what the owner
/// has by right (ADR 0027 point 3, `address.kinds`). `None` when the hub lists no suffix or the
/// space holds a username already; a username that may not be an address here (a name the hub
/// keeps, taken by another space) is said in the hub's log and leaves the random name alone.
pub async fn owner_address_in(
    c: &mut AnyConnection,
    home: &str,
    username: &str,
    domains: &[String],
    names: &NamesFile,
    now: u64,
) -> Result<Option<String>, Failed> {
    let Some(suffix) = domains.first() else {
        return Ok(None);
    };
    let held: Option<String> = sqlx::query_scalar(
        "SELECT host FROM tenancy_hosts WHERE tenant_id = $1 AND kind = 'username'",
    )
    .bind(home)
    .fetch_optional(&mut *c)
    .await?;
    if held.is_some() {
        return Ok(None);
    }
    match given_username_in(c, home, username, domains, names, now).await? {
        Ok(host) => Ok(Some(host)),
        Err(refused) => {
            tracing::warn!(target: "hub",
                "the owner's space keeps its random address: {username:?} is not an address on {suffix} ({})",
                refused.message
            );
            Ok(None)
        }
    }
}

/// [`take_username_in`] on the first of `domains`, a refusal answered rather than failed: what a
/// space is given without asking for it (the owner's own username, an invite's friendly address,
/// POA&M 322), which keeps its random address when the label may not be its. The transaction
/// stays whole: nothing is written before a refusal, and a label taken a moment ago conflicts
/// without an error (`name_taken`), as one the space holds already does (`username_held`).
pub async fn given_username_in(
    c: &mut AnyConnection,
    tenant: &str,
    label: &str,
    domains: &[String],
    names: &NamesFile,
    now: u64,
) -> Result<Result<String, BridgeError>, Failed> {
    let Some(suffix) = domains.first() else {
        return Ok(Err(BridgeError::new(
            "no_addresses",
            "this hub gives no addresses",
        )));
    };
    match take_username_in(c, tenant, label, suffix, domains, names, now).await {
        Ok(host) => Ok(Ok(host)),
        Err(Failed::Refused(refused)) => Ok(Err(refused)),
        Err(failed) => Err(failed),
    }
}

/// Whether no space holds `label` as an address on any of `domains` now (a label is one namespace
/// across them), across tenants through `devagotchi.host_tenant`: what an invite's friendly
/// address is checked against while staff make it (`tenancy::invites::address`). A space that
/// takes the label first still wins; accepting the invite then keeps its random address.
pub async fn label_free(store: &Store, label: &str, domains: &[String]) -> BridgeResult<bool> {
    transaction!(store, |c| {
        for suffix in domains {
            let holder: Option<String> = sqlx::query_scalar("SELECT devagotchi.host_tenant($1)")
                .bind(format!("{label}.{suffix}"))
                .fetch_one(&mut *c)
                .await?;
            if holder.is_some() {
                return Ok(false);
            }
        }
        Ok(true)
    })
}

/// Refused with `username_held` when `tenant` (scope set) holds a username already.
async fn username_free_in(c: &mut AnyConnection, tenant: &str) -> Result<(), Failed> {
    let held: Option<String> = sqlx::query_scalar(
        "SELECT host FROM tenancy_hosts WHERE tenant_id = $1 AND kind = 'username'",
    )
    .bind(tenant)
    .fetch_optional(&mut *c)
    .await?;
    match held {
        Some(held) => Err(BridgeError::new(
            "username_held",
            format!("this hub's username is already {held}"),
        )
        .into()),
        None => Ok(()),
    }
}

/// A token minted for `tenant` never names an address another tenant holds (`invalid_target`).
/// Which addresses a token may name at all is `resource_for`'s: the hub's own, and its
/// tenants' hosts.
pub async fn resource_is_tenants_in(
    c: &mut AnyConnection,
    resource: &str,
    tenant: &str,
) -> Result<(), Failed> {
    let Some(host) = resource_host(resource) else {
        return Ok(());
    };
    let holder: Option<String> = sqlx::query_scalar("SELECT devagotchi.host_tenant($1)")
        .bind(&host)
        .fetch_one(&mut *c)
        .await?;
    match holder {
        Some(holder) if holder != tenant => Err(BridgeError::new(
            "invalid_target",
            "this connection is for an address another account's hub holds",
        )
        .into()),
        _ => Ok(()),
    }
}
